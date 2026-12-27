#![forbid(unsafe_code)]

use crate::formatters::print_sarif_report;
use crate::types::{OutputFormat, RulesAction};
use cddm_core::{
    PolicyEngine, PolicyEvaluationOptions, PolicySeverity, ScanConfig,
    evaluate_dead_code_policy_with_options, run_scan,
};
use std::fs;
use std::sync::{Arc, atomic::AtomicBool};
use tokio::sync::mpsc;

pub async fn run_rules_command(action: RulesAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        RulesAction::Init {
            output,
            force,
            write,
        } => {
            if output.exists() && !force {
                eprintln!(
                    "[ERROR] '{}' already exists. Use --force to overwrite.",
                    output.display()
                );
                std::process::exit(1);
            }
            let template = PolicyEngine::starter_rules_toml();
            if write {
                fs::write(&output, template)?;
                println!(
                    "[PASS] Generated starter .cddmrules.toml template at '{}'",
                    output.display()
                );
            } else {
                println!("{}", template);
            }
        }
        RulesAction::Check {
            directory,
            rules,
            ignore,
            cddmignore,
            min_tokens,
            format,
            enforce_policies,
            summary,
            include_ignored,
            ignore_tests,
            no_ignore_tests,
            ignore_mocks,
            no_ignore_mocks,
            ignore_generated,
            ignore_signatures,
            no_ignore_signatures,
            projection,
        } => {
            let engine = PolicyEngine::discover(&directory, rules.as_deref());
            let force_ignore_tests = if no_ignore_tests {
                Some(false)
            } else {
                ignore_tests
            };
            let force_ignore_mocks = if no_ignore_mocks {
                Some(false)
            } else {
                ignore_mocks
            };
            let force_ignore_signatures = if no_ignore_signatures {
                Some(false)
            } else {
                ignore_signatures
            };
            let force_include_ignored = include_ignored.then_some(true);

            let effective_ignore_tests = force_ignore_tests
                .or(engine.config().effective_ignore_tests())
                .unwrap_or(true);
            let effective_ignore_mocks = force_ignore_mocks
                .or(engine.config().effective_ignore_mocks())
                .unwrap_or(true);
            let effective_ignore_signatures = force_ignore_signatures
                .or(engine.config().effective_ignore_signatures())
                .unwrap_or(true);
            let effective_include_ignored = force_include_ignored
                .or(engine.config().include_ignored)
                .unwrap_or(false);
            let cddmignore_path = cddmignore.as_ref().map(|p| p.to_string_lossy().to_string());

            let mut config = ScanConfig {
                directory: directory.to_string_lossy().to_string(),
                min_tokens,
                ignore_patterns: if ignore.is_empty() {
                    ScanConfig::default().ignore_patterns
                } else {
                    ignore.clone()
                },
                cddmignore_path: cddmignore_path.clone(),
                rules_path: rules.as_ref().map(|p| p.to_string_lossy().to_string()),
                enforce_policies,
                ignore_tests: effective_ignore_tests,
                ignore_mocks: effective_ignore_mocks,
                ignore_generated,
                ignore_signatures: effective_ignore_signatures,
                include_ignored: effective_include_ignored,
                ..Default::default()
            };
            if let Some(ref scan_policy) = engine.config().scan {
                scan_policy.apply_to(&mut config);
            }
            if let Some(explicit_sig) = force_ignore_signatures {
                config.ignore_signatures = explicit_sig;
            }

            let eval_opts = PolicyEvaluationOptions {
                ignore_tests: effective_ignore_tests,
                ignore_mocks: effective_ignore_mocks,
                include_ignored: effective_include_ignored,
                force_ignore_tests,
                force_ignore_mocks,
                force_include_ignored,
                ignore_patterns: ignore,
                cddmignore_path,
            };

            let (tx, _rx) = mpsc::channel(100);
            let cancel_flag = Arc::new(AtomicBool::new(false));
            let mut result = run_scan(config.clone(), tx, cancel_flag).await?;
            let dead_violations = evaluate_dead_code_policy_with_options(
                &config.directory,
                engine.config(),
                &eval_opts,
            )
            .await?;
            result.policy_violations.extend(dead_violations.clone());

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

            match format {
                OutputFormat::Console => {
                    if proj_opts.detail == cddm_core::DetailLevel::Compact {
                        let top_k = proj_opts.effective_top_k();
                        println!(
                            "\n=== CDDM Architectural Policy Evaluation Report (Summary Mode) ==="
                        );
                        println!("Scanned Target:     {}", directory.display());
                        println!("Total Violations:   {}", result.policy_violations.len());
                        println!();

                        if result.policy_violations.is_empty() {
                            println!(
                                "[PASS] All architectural boundary and zero-duplication policies \
                                 verified cleanly."
                            );
                        } else {
                            println!("--- Top Violations (Showing Top {top_k}) ---");
                            for (idx, v) in result.policy_violations.iter().take(top_k).enumerate()
                            {
                                let scope = if let (Some(actual), Some(allowed)) =
                                    (v.line_count, v.max_lines)
                                {
                                    format!("{} ({actual}/{allowed} lines)", v.file_a)
                                } else if let Some(ref fb) = v.file_b {
                                    format!("{} vs {fb}", v.file_a)
                                } else {
                                    format!("{}:{}-{}", v.file_a, v.start_line_a, v.end_line_a)
                                };
                                println!(
                                    "  #{}: [{:?}] {} ({scope})",
                                    idx + 1,
                                    v.severity,
                                    v.rule_name,
                                );
                            }
                            if result.policy_violations.len() > top_k {
                                println!(
                                    "... and {} more violations omitted. Use --detail full to inspect all.",
                                    result.policy_violations.len() - top_k
                                );
                            }
                        }
                    } else {
                        println!("\n=== CDDM Architectural Policy Evaluation Report ===");
                        println!("Scanned Target:     {}", directory.display());
                        println!("Total Violations:   {}", result.policy_violations.len());
                        println!();

                        if result.policy_violations.is_empty() {
                            println!(
                                "[PASS] All architectural boundary and zero-duplication policies \
                                 verified cleanly."
                            );
                        } else {
                            crate::formatters::print_policy_violations_console(
                                &result.policy_violations,
                            );
                        }
                    }
                }
                OutputFormat::Json | OutputFormat::Ndjson => {
                    let mut eval_res = engine.evaluate_with_options(&result, &eval_opts);
                    eval_res.push_violations(dead_violations);
                    let projected = cddm_core::project_policy_result(&eval_res, &proj_opts)
                        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
                    crate::formatters::print_structured_json_output(
                        &projected,
                        format == OutputFormat::Ndjson,
                    )?;
                }
                OutputFormat::Markdown => {
                    println!("# CDDM Architectural Policy Evaluation Report\n");
                    println!("- **Scanned Target**: `{}`", directory.display());
                    println!(
                        "- **Total Violations**: `{}`\n",
                        result.policy_violations.len()
                    );
                    if result.policy_violations.is_empty() {
                        println!(
                            "> [PASS] All architectural boundary and zero-duplication policies \
                             verified cleanly."
                        );
                    } else {
                        crate::formatters::print_policy_violations_markdown(
                            &result.policy_violations,
                        );
                    }
                }
                OutputFormat::Sarif => {
                    print_sarif_report(&result)?;
                }
            }

            if enforce_policies
                && result
                    .policy_violations
                    .iter()
                    .any(|v| v.severity == PolicySeverity::Error)
            {
                eprintln!(
                    "Error: Policy enforcement failed with {} error-level violation(s).",
                    result
                        .policy_violations
                        .iter()
                        .filter(|v| v.severity == PolicySeverity::Error)
                        .count()
                );
                std::process::exit(1);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::types::{Cli, Commands, RulesAction};
    use clap::Parser;
    use std::path::PathBuf;

    #[test]
    fn test_cli_rules_check_parses_ignore_and_cddmignore() {
        let cli = Cli::try_parse_from([
            "cddm",
            "rules",
            "check",
            ".",
            "--ignore",
            "backup/**",
            "--ignore",
            "vendor/**",
            "--cddmignore",
            "custom.cddmignore",
        ])
        .expect("parse rules check ignore flags");

        match cli.command {
            Commands::Rules { action } => match action {
                RulesAction::Check {
                    ignore, cddmignore, ..
                } => {
                    assert_eq!(ignore, vec!["backup/**", "vendor/**"]);
                    assert_eq!(cddmignore, Some(PathBuf::from("custom.cddmignore")));
                }
                _ => panic!("expected RulesAction::Check"),
            },
            _ => panic!("expected Rules command"),
        }
    }
}
