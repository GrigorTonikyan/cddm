#![forbid(unsafe_code)]

use std::error::Error;

use cddm_core::dead_code::{DeadCodeConfig, run_dead_code_detection};
use cddm_core::{DeadCodeGate, PolicyEngine, apply_dead_code_gate};

use crate::formatters::format_dead_code_report;
use crate::types::commands::DeadCodeArgs;

/// Run the `cddm dead-code` CLI command.
pub async fn run_dead_code_command(args: DeadCodeArgs) -> Result<(), Box<dyn Error>> {
    tracing::info!(
        directory = %args.directory.display(),
        format = %args.format,
        min_tokens = args.min_tokens,
        static_only = args.static_only,
        "Executing cddm dead-code command"
    );

    let engine = PolicyEngine::discover(&args.directory, args.rules.as_deref());
    let gate = DeadCodeGate::resolve(
        args.fail_on_findings,
        args.max_items,
        engine.config().dead_code.as_ref(),
    );

    let config = DeadCodeConfig {
        directory: args.directory.to_string_lossy().to_string(),
        min_tokens: args.min_tokens,
        static_only: args.static_only,
        report_path: args.coverage.map(|p| p.to_string_lossy().to_string()),
        report_content: None,
        languages: args.languages,
        ignore: args.ignore,
        include_ignored: Some(args.include_ignored),
        cddmignore_path: args.cddmignore.map(|p| p.to_string_lossy().to_string()),
    };

    let mut summary = run_dead_code_detection(config).await?;
    if let Some(ref gate_spec) = gate {
        apply_dead_code_gate(&mut summary, gate_spec);
    }

    let is_json = args.format.eq_ignore_ascii_case("json");
    let is_ndjson = args.format.eq_ignore_ascii_case("ndjson");
    let is_console = !is_json
        && !is_ndjson
        && !args.format.eq_ignore_ascii_case("markdown")
        && !args.format.eq_ignore_ascii_case("md")
        && !args.format.eq_ignore_ascii_case("sarif");
    let default_detail = if is_console || is_json || is_ndjson {
        cddm_core::DetailLevel::Compact
    } else {
        cddm_core::DetailLevel::Standard
    };
    let proj_opts = args
        .projection
        .to_projection_options(args.summary, default_detail)
        .map_err(|e| -> Box<dyn Error> { e.into() })?;

    if is_json || is_ndjson {
        let projected = cddm_core::project_dead_code_summary(&summary, &proj_opts)
            .map_err(|e| -> Box<dyn Error> { e.into() })?;
        crate::formatters::print_structured_json_output(&projected, is_ndjson)?;
    } else if proj_opts.detail == cddm_core::DetailLevel::Compact {
        let top_k = proj_opts.effective_top_k();
        let compact = cddm_core::CompactDeadCodeSummary::from_summary(&summary, top_k);
        println!("\n=== CDDM Dead Code Analysis Report (Summary Mode) ===\n");
        println!("Total Dead Code Items:   {}", compact.total_dead_items);
        println!("Unreferenced Functions:  {}", compact.dead_functions);
        println!("Unreachable Blocks:      {}", compact.unreachable_blocks);
        println!("Dead Duplicate Clones:   {}", compact.dead_clones);
        println!("Uncovered Test Items:    {}", compact.uncovered_items);
        println!("Total Dead Code Lines:   {}", compact.total_dead_lines);
        println!(
            "Estimated Line Savings:  {:.2}%",
            compact.estimated_savings_pct
        );
        if let Some(ref gate_res) = compact.gate {
            let badge = if gate_res.passed { "[PASS]" } else { "[FAIL]" };
            println!(
                "Dead Code Gate:          {badge} ({}/{})",
                gate_res.total_dead_items, gate_res.max_items
            );
        }
        println!();
        if !compact.top_items.is_empty() {
            println!("--- Top Dead Code Candidates (Showing Top {top_k}) ---");
            for (idx, item) in compact.top_items.iter().enumerate() {
                println!(
                    "  #{}: [{:?}] {} in {}:{} ({} lines saved, {:.0}% confidence)",
                    idx + 1,
                    item.kind,
                    item.symbol_name,
                    item.file_path,
                    item.line_span,
                    item.estimated_lines_saved,
                    item.confidence * 100.0
                );
            }
        }
    } else {
        let output = format_dead_code_report(&summary, &args.format)?;
        print!("{output}");
    }

    if let Some(ref gate_res) = summary.gate
        && !gate_res.passed
    {
        eprintln!("Error: {}", gate_res.message);
        std::process::exit(1);
    }

    Ok(())
}
