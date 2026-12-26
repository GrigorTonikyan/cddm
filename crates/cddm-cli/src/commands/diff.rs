#![forbid(unsafe_code)]

use crate::formatters::{
    emit_report_output, format_branch_matrix_console_report, format_diff_console_report,
    format_diff_markdown_report, format_structured_json_output,
};
use crate::types::OutputFormat;
use cddm_core::{calculate_branch_matrix, run_diff_scan};
use std::path::PathBuf;
use std::sync::{Arc, atomic::AtomicBool};
use tokio::sync::mpsc;

#[allow(clippy::too_many_arguments)]
pub async fn run_diff_command(
    base_ref: String,
    target_ref: Option<String>,
    directory: PathBuf,
    min_tokens: usize,
    format: OutputFormat,
    output: Option<PathBuf>,
    fail_threshold: Option<f64>,
    languages: Vec<String>,
    ignore: Vec<String>,
    git_blame: bool,
    cache_dir: Option<PathBuf>,
    no_cache: bool,
    cddmignore: Option<PathBuf>,
    ignore_tests: bool,
    ignore_mocks: bool,
    ignore_generated: bool,
    ignore_signatures: bool,
    rules: Option<PathBuf>,
    enforce_policies: bool,
    cross_language: bool,
    include_ignored: bool,
    matrix: Vec<String>,
    projection: crate::types::CliProjectionArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    if !matrix.is_empty() {
        let mut branches = vec![base_ref];
        branches.extend(matrix);
        let matrix_report = calculate_branch_matrix(&directory, &branches, Some(min_tokens))?;

        let rendered = match format {
            OutputFormat::Console | OutputFormat::Markdown => {
                format_branch_matrix_console_report(&matrix_report)
            }
            OutputFormat::Json | OutputFormat::Sarif => {
                format_structured_json_output(&matrix_report, false)?
            }
            OutputFormat::Ndjson => format_structured_json_output(&matrix_report, true)?,
        };
        emit_report_output(&rendered, output.as_deref(), "Branch matrix report")?;
        return Ok(());
    }

    let cache_path = cache_dir.as_ref().map(|p| p.to_string_lossy().to_string());

    let config = super::scan::build_cli_scan_config(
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
        true,
        true,
        include_ignored,
        None,
    );

    let (tx, rx) = mpsc::channel::<cddm_core::ScanProgress>(100);
    let cancel_flag = Arc::new(AtomicBool::new(false));

    if format == OutputFormat::Console {
        super::scan::spawn_console_progress_printer(rx);
    }

    let diff_result =
        run_diff_scan(&base_ref, target_ref.as_deref(), config, tx, cancel_flag).await?;

    let default_detail = if matches!(format, OutputFormat::Json | OutputFormat::Ndjson) {
        cddm_core::DetailLevel::Compact
    } else {
        cddm_core::DetailLevel::Standard
    };
    let proj_opts = projection
        .to_projection_options(false, default_detail)
        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;

    let rendered = match format {
        OutputFormat::Console => format_diff_console_report(&diff_result),
        OutputFormat::Json | OutputFormat::Ndjson => {
            let projected = cddm_core::project_diff_result(&diff_result, &proj_opts)
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            format_structured_json_output(&projected, format == OutputFormat::Ndjson)?
        }
        OutputFormat::Markdown => format_diff_markdown_report(&diff_result),
        OutputFormat::Sarif => {
            eprintln!("Warning: SARIF format for diff scanning falls back to JSON");
            let projected = cddm_core::project_diff_result(&diff_result, &proj_opts)
                .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            format_structured_json_output(&projected, false)?
        }
    };
    emit_report_output(&rendered, output.as_deref(), "Differential scan report")?;

    if let Some(threshold) = fail_threshold {
        if (diff_result.summary.new_clones as f64) > threshold {
            eprintln!(
                "Error: Introduced {} new clones, exceeding failure threshold of {:.0}",
                diff_result.summary.new_clones, threshold
            );
            std::process::exit(1);
        }
    } else if diff_result.summary.new_clones > 0 {
        eprintln!(
            "Notice: {} new clone pairs introduced in this changeset.",
            diff_result.summary.new_clones
        );
    }

    Ok(())
}
