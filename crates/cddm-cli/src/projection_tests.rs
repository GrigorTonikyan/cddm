#![forbid(unsafe_code)]

use crate::formatters::{format_compact_console_report_with_top_k, format_structured_json_output};
use crate::types::CliProjectionArgs;
use cddm_core::{DetailLevel, PolicySeverity, PolicyViolation, ScanResult};

#[test]
fn test_format_structured_json_output_is_compact() {
    let payload = serde_json::json!({
        "summary_mode": true,
        "items": [1, 2, 3],
        "_meta": { "detail": "compact", "max_bytes": 16384 }
    });
    let json_out = format_structured_json_output(&payload, false).expect("json format");
    let ndjson_out = format_structured_json_output(&payload, true).expect("ndjson format");
    assert!(!json_out.contains("\n  "), "expected compact JSON output");
    assert_eq!(json_out, ndjson_out);
    assert!(json_out.ends_with('\n'));
}

#[test]
fn test_cli_projection_args_defaults_compact() {
    let args = CliProjectionArgs::default();
    let opts = args
        .to_projection_options(false, DetailLevel::Compact)
        .expect("default projection options");
    assert_eq!(opts.detail, DetailLevel::Compact);
    assert_eq!(opts.effective_max_bytes(), cddm_core::DEFAULT_MAX_BYTES);
    assert_eq!(opts.effective_top_k(), cddm_core::DEFAULT_COMPACT_TOP_K);
}

#[test]
fn test_compact_console_report_caps_policy_violations() {
    let violations: Vec<PolicyViolation> = (0..8)
        .map(|i| PolicyViolation {
            rule_name: format!("rule-{i}"),
            rule_type: "line_budget".to_string(),
            severity: PolicySeverity::Error,
            message: format!("violation {i}"),
            file_a: format!("src/f{i}.rs"),
            start_line_a: 1,
            end_line_a: 10,
            file_b: None,
            start_line_b: None,
            end_line_b: None,
            cluster_id: None,
            token_count: 10,
            line_count: Some(600),
            max_lines: Some(500),
            snippet: None,
            remediation: None,
        })
        .collect();
    let scan = ScanResult {
        scan_id: "s".to_string(),
        total_files: 8,
        total_tokens: 1000,
        total_clones: 0,
        total_clusters: 0,
        duplication_percentage: 0.0,
        dry_health_score: 100.0,
        clone_pairs: Vec::new(),
        clone_clusters: Vec::new(),
        duration_ms: 5,
        language_breakdown: Vec::new(),
        policy_violations: violations,
        target_directory: Some(".".to_string()),
    };
    let report = format_compact_console_report_with_top_k(&scan, 3);
    assert!(report.contains("Top Policy Violations (8 total, showing up to 3)"));
    assert!(report.contains("... and 5 more violations omitted."));
}
