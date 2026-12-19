#![forbid(unsafe_code)]

use super::*;
use crate::types::{
    CloneCluster, CloneLocation, ClonePair, CloneStatus, CloneType, DiffClonePair, DiffScanResult,
    DiffSummary, PolicyEvaluationResult, PolicySeverity, PolicyViolation, ScanResult,
};

fn sample_scan_result(cluster_count: usize, violation_count: usize) -> ScanResult {
    let mut clone_clusters = Vec::new();
    let mut clone_pairs = Vec::new();
    for i in 1..=cluster_count {
        let file_a = format!("src/mod_{i}/a.rs");
        let file_b = format!("src/mod_{i}/b.rs");
        clone_clusters.push(CloneCluster {
            id: i,
            clone_type: CloneType::Exact,
            token_count: 50 + i,
            similarity: 1.0,
            fragment_hash: format!("hash_{i}"),
            occurrences: vec![
                CloneLocation {
                    file: file_a.clone(),
                    start_line: 1,
                    end_line: 15,
                    author: None,
                },
                CloneLocation {
                    file: file_b.clone(),
                    start_line: 1,
                    end_line: 15,
                    author: None,
                },
            ],
        });
        clone_pairs.push(ClonePair {
            file_a,
            start_line_a: 1,
            end_line_a: 15,
            file_b,
            start_line_b: 1,
            end_line_b: 15,
            token_count: 50 + i,
            similarity: 1.0,
            fragment_hash: format!("hash_{i}"),
            clone_type: CloneType::Exact,
            author_a: None,
            author_b: None,
        });
    }

    let mut policy_violations = Vec::new();
    for i in 1..=violation_count {
        let severity = if i % 2 == 0 {
            PolicySeverity::Error
        } else {
            PolicySeverity::Warning
        };
        policy_violations.push(PolicyViolation {
            rule_name: format!("rule-{i}"),
            rule_type: "line_budget".to_string(),
            severity,
            message: format!("Violation {i} message"),
            file_a: format!("src/mod_{i}/a.rs"),
            start_line_a: 1,
            end_line_a: 10,
            file_b: None,
            start_line_b: None,
            end_line_b: None,
            cluster_id: Some(i),
            token_count: 60,
            line_count: Some(550),
            max_lines: Some(500),
            snippet: None,
            remediation: None,
        });
    }

    ScanResult {
        scan_id: "scan-123".to_string(),
        total_files: cluster_count * 2,
        total_tokens: 10_000,
        total_clones: clone_pairs.len(),
        total_clusters: clone_clusters.len(),
        duplication_percentage: 8.5,
        dry_health_score: 91.5,
        clone_pairs,
        clone_clusters,
        duration_ms: 42,
        language_breakdown: Vec::new(),
        policy_violations,
        target_directory: Some(".".to_string()),
    }
}

#[test]
fn test_detail_level_parsing() {
    assert_eq!(
        DetailLevel::parse_str("compact").unwrap(),
        DetailLevel::Compact
    );
    assert_eq!(
        DetailLevel::parse_str("summary").unwrap(),
        DetailLevel::Compact
    );
    assert_eq!(
        DetailLevel::parse_str("STANDARD").unwrap(),
        DetailLevel::Standard
    );
    assert_eq!(DetailLevel::parse_str("full").unwrap(), DetailLevel::Full);
    assert!(DetailLevel::parse_str("invalid").is_err());
}

#[test]
fn test_project_scan_result_fail_closed_totals_and_compact_top_k() {
    let scan = sample_scan_result(12, 4);
    let opts = ProjectionOptions::for_detail(DetailLevel::Compact);
    let projected = project_scan_result(&scan, &opts).expect("projection succeeds");

    assert_eq!(projected["summary_mode"], true);
    assert_eq!(projected["top_clusters"].as_array().unwrap().len(), 5);
    assert_eq!(projected["_meta"]["total_clusters"], 12);
    assert_eq!(projected["_meta"]["total_pairs"], 12);
    assert_eq!(projected["_meta"]["total_violations"], 4);
    assert_eq!(projected["_meta"]["returned_count"], 5);
    assert_eq!(projected["_meta"]["truncated"], true);
    assert!(projected["_meta"]["next_step"].is_string());
}

#[test]
fn test_project_scan_result_pinpoint_filters_and_max_bytes() {
    let scan = sample_scan_result(15, 6);
    let opts = ProjectionOptions {
        detail: DetailLevel::Standard,
        top_k: Some(15),
        fields: None,
        filter: ProjectionFilter {
            file_glob: Some("**/mod_3/*.rs".to_string()),
            ..Default::default()
        },
        max_bytes: Some(2048),
    };
    let projected = project_scan_result(&scan, &opts).expect("projection succeeds");
    assert_eq!(projected["_meta"]["total_clusters"], 15);
    assert_eq!(projected["_meta"]["returned_count"], 1);
    assert_eq!(projected["clone_clusters"][0]["id"], 3);

    // Tight byte budget forces truncation while keeping fail-closed totals.
    let tight_opts = ProjectionOptions {
        detail: DetailLevel::Standard,
        top_k: Some(15),
        fields: None,
        filter: ProjectionFilter::default(),
        max_bytes: Some(1500),
    };
    let tight = project_scan_result(&scan, &tight_opts).expect("tight projection");
    let len = serde_json::to_string(&tight).unwrap().len();
    assert!(len <= 1500, "expected <= 1500 bytes, got {len}");
    assert_eq!(tight["_meta"]["returned_bytes"], len);
    assert_eq!(tight["_meta"]["total_clusters"], 15);
    assert_eq!(tight["_meta"]["truncated"], true);
}

#[test]
fn test_project_policy_result_severity_and_rule_filter() {
    let scan = sample_scan_result(4, 4);
    let eval = PolicyEvaluationResult {
        passed: false,
        total_violations: scan.policy_violations.len(),
        error_count: 2,
        warning_count: 2,
        info_count: 0,
        violations: scan.policy_violations,
    };
    let opts = ProjectionOptions {
        detail: DetailLevel::Compact,
        top_k: Some(10),
        fields: Some(vec!["rule_name".to_string(), "severity".to_string()]),
        filter: ProjectionFilter {
            min_severity: Some(PolicySeverity::Error),
            rule_id: Some("rule-2".to_string()),
            ..Default::default()
        },
        max_bytes: None,
    };
    let projected = project_policy_result(&eval, &opts).expect("policy projection");
    assert_eq!(projected["_meta"]["total_violations"], 4);
    assert_eq!(projected["_meta"]["returned_count"], 1);
    assert_eq!(projected["top_violations"][0]["rule_name"], "rule-2");
    assert!(projected["top_violations"][0].get("message").is_none());
}

#[test]
fn test_project_diff_result_prioritizes_new_clones() {
    let scan = sample_scan_result(2, 0);
    let diff = DiffScanResult {
        scan_id: "diff-1".to_string(),
        summary: DiffSummary {
            base_ref: "main".to_string(),
            target_ref: "HEAD".to_string(),
            base_dry_score: 95.0,
            target_dry_score: 92.0,
            net_dry_delta: -3.0,
            total_changed_files: 2,
            new_clones: 1,
            legacy_clones: 1,
            resolved_clones: 0,
        },
        diff_clones: vec![
            DiffClonePair {
                clone_pair: scan.clone_pairs[0].clone(),
                status: CloneStatus::Legacy,
            },
            DiffClonePair {
                clone_pair: scan.clone_pairs[1].clone(),
                status: CloneStatus::New,
            },
        ],
        duration_ms: 15,
    };

    let opts = ProjectionOptions {
        detail: DetailLevel::Compact,
        top_k: Some(1),
        ..Default::default()
    };
    let projected = project_diff_result(&diff, &opts).expect("diff projection");
    assert_eq!(projected["_meta"]["total_pairs"], 2);
    assert_eq!(projected["_meta"]["returned_count"], 1);
    assert_eq!(projected["top_diff_clones"][0]["status"], "New");
}
