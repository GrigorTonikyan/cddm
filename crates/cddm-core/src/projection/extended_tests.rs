#![forbid(unsafe_code)]

use super::*;
use crate::dead_code::{
    CrossPackageReachabilitySummary, DeadClonePruneResult, PruneActionStatus, PrunedItem,
    ReachabilityStatus, SymbolReachability,
};
use crate::diff_matrix::{BranchMatrixReport, BranchPairDrift};
use crate::extract::ExtractedFile;
use crate::hub::{
    CrossRepoClonePair, CrossRepoCluster, CrossRepoOccurrence, HubExtractResult, HubPeerSyncStatus,
    HubRepoConfig, HubScanSummary, HubSyncResult, RepoDuplicationMetric,
};
use crate::monorepo::{MonorepoScanSummary, MonorepoWorkspace};
use crate::overlap::{OverlapMatch, OverlapScanResult, RecommendedLibrary};
use crate::refactor::{ClusterRefactorSuggestion, ClusterSiteRefactor, RefactorSuggestion};
use crate::semantic_graph::{
    CfgNode, CfgNodeType, ControlFlowGraph, CrossLanguageClonePair, ProgramDependenceGraph,
};
use crate::types::{
    CloneCluster, CloneLocation, CloneType, FileChurnMetric, ScanResult, TimelineSnapshot,
    TimelineTrend,
};
use std::path::PathBuf;

fn sample_cfg(idx: usize) -> ControlFlowGraph {
    let nodes = (0..25)
        .map(|n| CfgNode {
            id: n,
            node_type: CfgNodeType::BasicBlock,
            label: format!("node_{n}"),
            statement_count: 1,
            line_start: n + 1,
            line_end: n + 1,
        })
        .collect();
    ControlFlowGraph {
        file_path: format!("src/f{idx}.rs"),
        function_name: format!("fn_{idx}"),
        line_start: 1,
        line_end: 30,
        nodes,
        edges: Vec::new(),
        wl_hash: idx as u64,
    }
}

#[test]
fn test_project_semantic_graph_and_cross_language() {
    let cfgs: Vec<_> = (0..8).map(sample_cfg).collect();
    let pdgs: Vec<_> = cfgs
        .iter()
        .map(|c| ProgramDependenceGraph {
            cfg: c.clone(),
            data_edges: Vec::new(),
        })
        .collect();
    let opts = ProjectionOptions::for_detail(DetailLevel::Compact);
    let val = project_semantic_graph("src/lib.rs", "Rust", &cfgs, &pdgs, &opts).unwrap();
    let raw = serde_json::to_string(&val).unwrap();
    assert!(!raw.contains("\n  "));
    assert_eq!(val["cfg_count"], 8);
    assert_eq!(val["cfgs"].as_array().unwrap().len(), 5);
    assert_eq!(val["cfgs"][0]["nodes"].as_array().unwrap().len(), 20);
    assert!(val["pdgs"][0].get("cfg").is_none());
    assert_eq!(val["_meta"]["returned_bytes"], raw.len());
    assert_eq!(val["_meta"]["truncated"], true);

    let xl_pairs: Vec<_> = (0..8)
        .map(|i| CrossLanguageClonePair {
            file_a: format!("src/a{i}.rs"),
            language_a: "Rust".into(),
            function_a: "f".into(),
            lines_a: (1, 10),
            file_b: format!("src/b{i}.ts"),
            language_b: "TypeScript".into(),
            function_b: "f".into(),
            lines_b: (1, 10),
            graph_similarity: 0.9,
            token_similarity: 0.8,
            hybrid_score: 0.5 + (i as f64) * 0.05,
            clone_type: CloneType::Semantic,
        })
        .collect();
    let xl = project_cross_language_pairs(".", 0.7, &xl_pairs, &opts).unwrap();
    assert_eq!(xl["total_pairs"], 8);
    assert_eq!(xl["pairs"].as_array().unwrap().len(), 5);
    assert!(xl["pairs"][0]["hybrid_score"].as_f64().unwrap() > 0.8);
}

#[test]
fn test_project_sarif_enforces_max_bytes() {
    let results: Vec<_> = (0..30)
        .map(|i| {
            serde_json::json!({
                "ruleId": format!("rule-{i}"),
                "message": { "text": "x".repeat(80) },
                "locations": []
            })
        })
        .collect();
    let sarif = serde_json::json!({
        "version": "2.1.0",
        "runs": [{ "tool": { "driver": { "name": "CDDM" } }, "results": results }]
    });
    let scan = ScanResult {
        scan_id: "s".into(),
        total_files: 1,
        total_tokens: 100,
        total_clones: 30,
        total_clusters: 1,
        duplication_percentage: 10.0,
        dry_health_score: 90.0,
        clone_pairs: Vec::new(),
        clone_clusters: Vec::new(),
        duration_ms: 1,
        language_breakdown: Vec::new(),
        policy_violations: Vec::new(),
        target_directory: None,
    };
    let opts = ProjectionOptions {
        detail: DetailLevel::Compact,
        top_k: Some(30),
        max_bytes: Some(900),
        ..Default::default()
    };
    let out = project_sarif_report(&sarif, &scan, &opts).unwrap();
    let raw = serde_json::to_string(&out).unwrap();
    assert!(raw.len() <= 900, "got {} bytes", raw.len());
    assert_eq!(out["_meta"]["truncated"], true);
    assert_eq!(out["_meta"]["returned_bytes"], raw.len());
}

#[test]
fn test_project_workspace_hub_and_refactor_projectors() {
    let opts = ProjectionOptions {
        detail: DetailLevel::Compact,
        top_k: Some(2),
        max_bytes: Some(1200),
        ..Default::default()
    };

    let mono = MonorepoScanSummary {
        workspaces: vec![MonorepoWorkspace {
            name: "cddm-core".into(),
            path: "crates/cddm-core".into(),
            manifest_file: "Cargo.toml".into(),
            package_type: "Rust (Cargo)".into(),
        }],
        total_workspaces: 1,
        total_files: 10,
        total_tokens: 500,
        total_clones: 3,
        cross_workspace_clones: 1,
        average_dry_score: 95.0,
        scan_result: ScanResult {
            scan_id: "m".into(),
            total_files: 10,
            total_tokens: 500,
            total_clones: 3,
            total_clusters: 1,
            duplication_percentage: 5.0,
            dry_health_score: 95.0,
            clone_pairs: Vec::new(),
            clone_clusters: vec![CloneCluster {
                id: 1,
                clone_type: CloneType::Exact,
                token_count: 50,
                similarity: 1.0,
                fragment_hash: "h".into(),
                occurrences: vec![CloneLocation {
                    file: "src/a.rs".into(),
                    start_line: 1,
                    end_line: 10,
                    author: None,
                }],
            }],
            duration_ms: 5,
            language_breakdown: Vec::new(),
            policy_violations: Vec::new(),
            target_directory: None,
        },
    };
    let mono_val = project_monorepo_summary(&mono, &opts).unwrap();
    assert!(mono_val.get("scan_result").is_none());
    assert_eq!(mono_val["summary_mode"], true);

    let matrix = BranchMatrixReport {
        workspace_root: PathBuf::from("."),
        branches: vec!["a".into(), "b".into()],
        matrix: vec![BranchPairDrift {
            base_branch: "a".into(),
            target_branch: "b".into(),
            base_dry_score: 99.0,
            target_dry_score: 98.0,
            net_dry_delta: -1.0,
            changed_files_count: 2,
            new_clones_count: 0,
            divergence_index: 1.0,
        }],
        cleanest_branch: Some("a".into()),
        highest_drift_branch: Some("b".into()),
        summary: "ok".into(),
    };
    assert_eq!(
        project_branch_matrix(&matrix, &opts).unwrap()["_meta"]["total_items"],
        1
    );

    let trend = TimelineTrend {
        snapshots: (0..4)
            .map(|i| TimelineSnapshot {
                commit_hash: format!("h{i}"),
                short_hash: format!("s{i}"),
                author: "a".into(),
                commit_time: i,
                formatted_date: "2026-01-01".into(),
                message: "m".into(),
                tag: None,
                total_files: 1,
                total_tokens: 10,
                total_clones: 0,
                total_clusters: 0,
                duplication_percentage: 0.0,
                dry_health_score: 100.0,
            })
            .collect(),
        initial_score: 100.0,
        current_score: 100.0,
        score_delta: 0.0,
        duplication_delta: 0.0,
        churn_hotspots: vec![FileChurnMetric {
            file_path: "src/a.rs".into(),
            commit_count: 2,
            clone_count: 0,
        }],
    };
    let trend_val = project_timeline_trend(&trend, &opts).unwrap();
    assert_eq!(trend_val["total_snapshots"], 4);
    assert_eq!(trend_val["snapshots"].as_array().unwrap().len(), 2);

    let overlap = OverlapScanResult {
        matches: vec![OverlapMatch {
            algorithm_name: "slug".into(),
            category: "text".into(),
            file_path: "src/a.rs".into(),
            function_name: "slugify".into(),
            line_span: (1, 10),
            confidence: 0.9,
            snippet: "x".repeat(400),
            recommended_library: RecommendedLibrary {
                language: "rust".into(),
                package_name: "slug".into(),
                install_command: "cargo add slug".into(),
                replacement_snippet: "y".repeat(400),
            },
        }],
        total_files_scanned: 1,
        scanned_functions: 1,
        summary: "1 match".into(),
    };
    let ov_val = project_overlap_result(&overlap, &opts).unwrap();
    assert_eq!(ov_val["_meta"]["truncated"], true);

    let reach = CrossPackageReachabilitySummary {
        total_packages: 1,
        packages: vec!["core".into()],
        live_cross_package_symbols: 0,
        live_internal_symbols: 0,
        unused_exported_symbols: 0,
        dead_internal_symbols: 1,
        total_cross_package_calls: 0,
        symbol_traces: vec![SymbolReachability {
            symbol_name: "dead_fn".into(),
            declaring_package: "core".into(),
            declaring_file: "src/a.rs".into(),
            is_exported: false,
            status: ReachabilityStatus::DeadInternal,
            direct_callers: Vec::new(),
            transitive_callers: Vec::new(),
            caller_packages: Vec::new(),
            total_references: 0,
        }],
    };
    assert_eq!(
        project_reachability_summary(&reach, &opts).unwrap()["_meta"]["returned_count"],
        1
    );

    let prune = DeadClonePruneResult {
        total_candidates: 1,
        pruned_items: 1,
        skipped_items: 0,
        total_lines_removed: 10,
        dry_run: true,
        files_affected: vec!["src/a.rs".into()],
        items: vec![PrunedItem {
            id: 1,
            file_path: "src/a.rs".into(),
            symbol_name: "f".into(),
            line_start: 1,
            line_end: 10,
            lines_removed: 10,
            status: PruneActionStatus::DryRunPruned,
            confidence: 0.99,
            reason: "dead".into(),
            diff_preview: Some("z".repeat(400)),
        }],
    };
    assert_eq!(
        project_prune_result(&prune, &opts).unwrap()["_meta"]["truncated"],
        true
    );

    let hub_scan = HubScanSummary {
        hub_name: "h".into(),
        total_repos: 1,
        repos: vec![HubRepoConfig {
            name: "r".into(),
            path: ".".into(),
            tags: Vec::new(),
            branch: None,
        }],
        total_files: 1,
        total_tokens: 100,
        total_clones: 1,
        cross_repo_clones: 0,
        cross_repo_clusters: 1,
        organization_dry_score: 99.0,
        cross_repo_duplication_pct: 1.0,
        duplication_matrix: vec![RepoDuplicationMetric {
            repo_a: "r1".into(),
            repo_b: "r2".into(),
            shared_clones: 1,
            shared_tokens: 10,
        }],
        clusters: vec![CrossRepoCluster {
            id: 1,
            repos: vec!["r".into()],
            occurrences: vec![CrossRepoOccurrence {
                repo_name: "r".into(),
                file_path: "src/a.rs".into(),
                start_line: 1,
                end_line: 10,
                snippet: Some("w".repeat(300)),
            }],
            token_count: 50,
            similarity: 1.0,
            suggested_package: "pkg".into(),
        }],
        top_cross_repo_pairs: vec![CrossRepoClonePair {
            id: 1,
            repo_a: "r".into(),
            file_a: "a".into(),
            lines_a: (1, 2),
            repo_b: "r".into(),
            file_b: "b".into(),
            lines_b: (1, 2),
            tokens: 50,
            similarity: 1.0,
            clone_type: "Exact".into(),
        }],
    };
    assert_eq!(
        project_hub_scan_summary(&hub_scan, &opts).unwrap()["_meta"]["total_clusters"],
        1
    );

    let hub_ext = HubExtractResult {
        package_name: "pkg".into(),
        package_type: "npm".into(),
        target_dir: "pkgs/pkg".into(),
        generated_files: vec![ExtractedFile {
            file_path: "index.ts".into(),
            content: "c".repeat(600),
            is_new: true,
        }],
        repo_updates: Vec::new(),
        lines_saved: 10,
        repos_updated: 0,
    };
    assert_eq!(
        project_hub_extract_result(&hub_ext, &opts)["_meta"]["truncated"],
        true
    );

    let hub_sync = HubSyncResult {
        status: "synced_ok".into(),
        remote_endpoint: "https://hub.example".into(),
        peers_synced: 1,
        total_remote_tokens: 10,
        cross_repo_matches_found: 0,
        privacy_mode: "BLAKE3".into(),
        duration_ms: 1,
        sync_manifest: vec![HubPeerSyncStatus {
            repo_name: "r".into(),
            status: "ok".into(),
            fingerprints_synced: 1,
            shared_clusters_detected: 0,
        }],
    };
    assert_eq!(
        project_hub_sync_result(&hub_sync, &opts)["_meta"]["returned_count"],
        1
    );
}

#[test]
fn test_project_clone_pair_refactor_and_prompt_budgets() {
    let lines: Vec<String> = (0..80).map(|i| format!("let line_{i} = {i};")).collect();
    let pair_opts = ProjectionOptions {
        detail: DetailLevel::Compact,
        max_bytes: Some(800),
        ..Default::default()
    };
    let pair_val = project_clone_pair("a.rs", 1, 80, &lines, "b.rs", 1, 80, &lines, &pair_opts);
    let pair_raw = serde_json::to_string(&pair_val).unwrap();
    assert!(pair_raw.len() <= 800, "got {} bytes", pair_raw.len());
    assert_eq!(pair_val["fragment_a"]["line_count"], 80);
    assert_eq!(pair_val["_meta"]["truncated"], true);

    let ref_opts = ProjectionOptions {
        detail: DetailLevel::Compact,
        max_bytes: Some(700),
        ..Default::default()
    };
    let sug = RefactorSuggestion {
        suggested_function_name: "helper".into(),
        strategy: "extract_function".into(),
        common_body_lines: lines.clone(),
        parameter_differences: Vec::new(),
        target_module_hint: "src/shared.rs".into(),
        unified_patch: format!("@@ -1 +1 @@\n{}", "+line\n".repeat(200)),
        lines_saved: 40,
    };
    let sug_val = project_refactor_suggestion(&sug, &ref_opts);
    let sug_raw = serde_json::to_string(&sug_val).unwrap();
    assert!(sug_raw.len() <= 700, "got {} bytes", sug_raw.len());
    assert_eq!(sug_val["_meta"]["returned_bytes"], sug_raw.len());

    let csug = ClusterRefactorSuggestion {
        cluster_id: "1".into(),
        suggested_function_name: "helper".into(),
        strategy: "extract_function".into(),
        common_body_lines: lines,
        target_module_hint: "src/shared.rs".into(),
        sites: vec![ClusterSiteRefactor {
            file: "a.rs".into(),
            start_line: 1,
            end_line: 10,
            parameter_differences: Vec::new(),
            call_site_replacement: "helper()".into(),
        }],
        unified_patch: "+patch\n".repeat(200),
        total_lines_saved: 40,
    };
    let csug_val = project_cluster_refactor_suggestion(&csug, &ref_opts).unwrap();
    let csug_raw = serde_json::to_string(&csug_val).unwrap();
    assert!(csug_raw.len() <= 700, "got {} bytes", csug_raw.len());

    let prompt_val = project_ai_prompt(
        &"prompt text ".repeat(300),
        "helper",
        "mod.rs",
        2,
        &ref_opts,
    );
    let prompt_raw = serde_json::to_string(&prompt_val).unwrap();
    assert!(prompt_raw.len() <= 700, "got {} bytes", prompt_raw.len());
    assert_eq!(prompt_val["_meta"]["truncated"], true);
}
