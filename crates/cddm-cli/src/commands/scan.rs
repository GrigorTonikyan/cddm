#![forbid(unsafe_code)]

use crate::formatters::{
    emit_report_output, format_compact_console_report_with_top_k, format_console_report,
    format_markdown_report, format_sarif_report, format_structured_json_output,
};
use crate::types::OutputFormat;
use cddm_core::{PolicySeverity, ScanConfig, run_scan, validate_percentage};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, atomic::AtomicBool};
use tokio::sync::mpsc;

#[allow(clippy::too_many_arguments)]
pub async fn run_scan_command(
    directory: PathBuf,
    min_tokens: usize,
    format: OutputFormat,
    output: Option<PathBuf>,
    summary: bool,
    fail_threshold: Option<f64>,
    min_dry_score: Option<f64>,
    languages: Vec<String>,
    ignore: Vec<String>,
    git_blame: bool,
    cache_dir: Option<PathBuf>,
    in_tree_cache: bool,
    no_cache: bool,
    clear_cache: bool,
    cddmignore: Option<PathBuf>,
    ignore_tests: bool,
    ignore_mocks: bool,
    ignore_generated: bool,
    ignore_signatures: bool,
    rules: Option<PathBuf>,
    enforce_policies: bool,
    cross_language: bool,
    detect_type3: bool,
    detect_type4: bool,
    include_ignored: bool,
    threads: Option<usize>,
    projection: crate::types::CliProjectionArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(min_score) = min_dry_score {
        validate_percentage("min-dry-score", min_score)?;
    }

    let cache_path = cache_dir.as_ref().map(|p| p.to_string_lossy().to_string());

    if clear_cache {
        let path_to_clear = cache_dir
            .clone()
            .unwrap_or_else(|| cddm_core::resolve_cache_path(&directory, in_tree_cache));
        if path_to_clear.exists() {
            let _ = fs::remove_file(&path_to_clear);
            eprintln!("Cleared cache database at '{}'", path_to_clear.display());
        }
    }

    let mut config = build_cli_scan_config(
        &directory,
        min_tokens,
        languages,
        ignore,
        git_blame,
        cache_path,
        !no_cache,
        cddmignore,
        ignore_tests,
        ignore_mocks,
        ignore_generated,
        ignore_signatures,
        rules,
        enforce_policies,
        cross_language,
        detect_type3,
        detect_type4,
        include_ignored,
        threads,
    );
    config.in_tree_cache = in_tree_cache;

    let (tx, rx) = mpsc::channel::<cddm_core::ScanProgress>(100);
    let cancel_flag = Arc::new(AtomicBool::new(false));

    if format == OutputFormat::Console {
        spawn_console_progress_printer(rx);
    }

    let result = run_scan(config, tx, cancel_flag).await?;

    let default_detail = if matches!(
        format,
        OutputFormat::Console | OutputFormat::Json | OutputFormat::Ndjson
    ) {
        cddm_core::DetailLevel::Compact
    } else {
        cddm_core::DetailLevel::Standard
    };
    let proj_opts = projection
        .to_projection_options(summary, default_detail)
        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;

    let rendered = match format {
        OutputFormat::Console => {
            if proj_opts.detail == cddm_core::DetailLevel::Compact {
                format_compact_console_report_with_top_k(&result, proj_opts.effective_top_k())
            } else {
                format_console_report(&result)
            }
        }
        OutputFormat::Json | OutputFormat::Ndjson => {
            let projected = cddm_core::project_scan_result(&result, &proj_opts)
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            format_structured_json_output(&projected, format == OutputFormat::Ndjson)?
        }
        OutputFormat::Markdown => format_markdown_report(&result),
        OutputFormat::Sarif => {
            if projection.detail.is_some()
                || projection.top.is_some()
                || projection.max_bytes.is_some()
                || projection.file_glob.is_some()
                || projection.rule_id.is_some()
            {
                let sarif = cddm_core::generate_sarif_json(&result);
                let projected = cddm_core::project_sarif_report(&sarif, &result, &proj_opts)
                    .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                format_structured_json_output(&projected, false)?
            } else {
                format_sarif_report(&result)?
            }
        }
    };
    emit_report_output(&rendered, output.as_deref(), "Scan report")?;

    if let Some(threshold) = fail_threshold
        && result.duplication_percentage > threshold
    {
        eprintln!(
            "Error: Duplication percentage {:.2}% exceeds failure threshold {:.2}%",
            result.duplication_percentage, threshold
        );
        std::process::exit(1);
    }

    if let Some(min_score) = min_dry_score
        && result.dry_health_score < min_score
    {
        eprintln!(
            "Error: DRY Health Score {:.2} is below minimum {:.2}",
            result.dry_health_score, min_score
        );
        std::process::exit(1);
    }

    if enforce_policies
        && result
            .policy_violations
            .iter()
            .any(|v| v.severity == PolicySeverity::Error)
    {
        eprintln!(
            "Error: Architectural policy violations detected ({} violation(s)).",
            result.policy_violations.len()
        );
        std::process::exit(1);
    }

    Ok(())
}

/// Constructs a standardized ScanConfig from CLI flag inputs.
#[allow(clippy::too_many_arguments)]
pub fn build_cli_scan_config(
    directory: &std::path::Path,
    min_tokens: usize,
    languages: Vec<String>,
    ignore: Vec<String>,
    git_blame: bool,
    cache_path: Option<String>,
    enable_cache: bool,
    cddmignore: Option<PathBuf>,
    ignore_tests: bool,
    ignore_mocks: bool,
    ignore_generated: bool,
    ignore_signatures: bool,
    rules: Option<PathBuf>,
    enforce_policies: bool,
    cross_language: bool,
    detect_type3: bool,
    detect_type4: bool,
    include_ignored: bool,
    threads: Option<usize>,
) -> ScanConfig {
    ScanConfig {
        directory: directory.to_string_lossy().to_string(),
        min_tokens,
        languages,
        ignore_patterns: if ignore.is_empty() {
            ScanConfig::default().ignore_patterns
        } else {
            ignore
        },
        detect_type2: true,
        detect_type3,
        detect_type4,
        scan_self: true,
        enable_git_blame: git_blame,
        cache_dir: cache_path,
        in_tree_cache: false,
        enable_cache,
        cddmignore_path: cddmignore.map(|p| p.to_string_lossy().to_string()),
        ignore_tests,
        ignore_mocks,
        ignore_generated,
        ignore_signatures,
        ignore_signature_patterns: Vec::new(),
        rules_path: rules.map(|p| p.to_string_lossy().to_string()),
        enforce_policies,
        cross_language,
        include_ignored,
        threads,
    }
}

/// Spawns a background task to print real-time scan progress to stderr in console mode.
pub fn spawn_console_progress_printer(mut rx: mpsc::Receiver<cddm_core::ScanProgress>) {
    tokio::spawn(async move {
        let mut last_pct = u32::MAX;
        let mut last_phase = cddm_core::ScanPhase::Discovery;

        while let Some(progress) = rx.recv().await {
            let pct = (progress.progress * 100.0) as u32;
            if pct != last_pct || progress.phase != last_phase {
                last_pct = pct;
                last_phase = progress.phase;
                eprintln!("[{}] {}% - {}", progress.phase, pct, progress.message);
            }
        }
    });
}
