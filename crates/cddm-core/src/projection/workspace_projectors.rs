#![forbid(unsafe_code)]

use super::projectors::{project_scan_result, slice_with_meta};
use super::shaper::truncate_preview;
use super::{
    DetailLevel, ProjectionFilter, ProjectionMeta, ProjectionOptions, apply_fields_and_budget,
};
use crate::dead_code::{CrossPackageReachabilitySummary, DeadClonePruneResult, ReachabilityStatus};
use crate::diff_matrix::BranchMatrixReport;
use crate::monorepo::MonorepoScanSummary;
use crate::overlap::OverlapScanResult;
use crate::types::{CompactClusterSummary, TimelineTrend};
use serde_json::{Value, json};

const COMPACT_SNIPPET_CHARS: usize = 240;

/// Projects a `MonorepoScanSummary` according to `ProjectionOptions`.
pub fn project_monorepo_summary(
    summary: &MonorepoScanSummary,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_clusters: summary.scan_result.total_clusters,
        total_pairs: summary.total_clones,
        total_violations: summary.scan_result.policy_violations.len(),
        total_items: summary.scan_result.total_clusters,
        ..Default::default()
    };

    match opts.detail {
        DetailLevel::Compact => {
            let mut clusters = summary
                .scan_result
                .clone_clusters
                .iter()
                .filter(|c| {
                    opts.filter.cluster_id.is_none_or(|cid| c.id == cid)
                        && c.occurrences.iter().any(|o| {
                            ProjectionFilter::path_matches(&glob_matcher, raw_glob, &o.file)
                        })
                })
                .cloned()
                .collect::<Vec<_>>();
            clusters.sort_by(|a, b| {
                let weight_b = b.token_count * b.occurrences.len();
                let weight_a = a.token_count * a.occurrences.len();
                weight_b.cmp(&weight_a)
            });

            let filtered = clusters.len() < summary.scan_result.clone_clusters.len()
                || opts.filter.is_active();
            let sliced_clusters = slice_with_meta(clusters, top_k, &mut meta, filtered);
            let top_clusters: Vec<CompactClusterSummary> = sliced_clusters
                .iter()
                .map(CompactClusterSummary::from_cluster)
                .collect();

            let payload = json!({
                "summary_mode": true,
                "total_workspaces": summary.total_workspaces,
                "total_files": summary.total_files,
                "total_tokens": summary.total_tokens,
                "total_clones": summary.total_clones,
                "cross_workspace_clones": summary.cross_workspace_clones,
                "average_dry_score": summary.average_dry_score,
                "duplication_percentage": summary.scan_result.duplication_percentage,
                "workspaces": summary.workspaces,
                "top_clusters": top_clusters,
            });
            Ok(apply_fields_and_budget(
                payload,
                Some("top_clusters"),
                &["workspaces"],
                meta,
                opts,
            ))
        }
        DetailLevel::Standard | DetailLevel::Full => {
            let projected_scan = project_scan_result(&summary.scan_result, opts)?;
            let workspaces = summary
                .workspaces
                .iter()
                .filter(|w| ProjectionFilter::path_matches(&glob_matcher, raw_glob, &w.path))
                .cloned()
                .collect::<Vec<_>>();
            let filtered = workspaces.len() < summary.workspaces.len() || opts.filter.is_active();
            meta.total_items = summary.workspaces.len();
            let sliced_ws = slice_with_meta(workspaces, top_k, &mut meta, filtered);
            let payload = json!({
                "summary_mode": false,
                "total_workspaces": summary.total_workspaces,
                "total_files": summary.total_files,
                "total_tokens": summary.total_tokens,
                "total_clones": summary.total_clones,
                "cross_workspace_clones": summary.cross_workspace_clones,
                "average_dry_score": summary.average_dry_score,
                "duplication_percentage": summary.scan_result.duplication_percentage,
                "workspaces": sliced_ws,
                "scan_result": projected_scan,
            });
            Ok(apply_fields_and_budget(
                payload,
                Some("workspaces"),
                &[],
                meta,
                opts,
            ))
        }
    }
}

/// Projects a `BranchMatrixReport` sorted by descending `divergence_index`.
pub fn project_branch_matrix(
    report: &BranchMatrixReport,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_pairs: report.matrix.len(),
        total_items: report.matrix.len(),
        ..Default::default()
    };

    let mut entries: Vec<_> = report
        .matrix
        .iter()
        .filter(|e| {
            ProjectionFilter::path_matches(&glob_matcher, raw_glob, &e.base_branch)
                || ProjectionFilter::path_matches(&glob_matcher, raw_glob, &e.target_branch)
        })
        .cloned()
        .collect();
    entries.sort_by(|a, b| {
        b.divergence_index
            .partial_cmp(&a.divergence_index)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let filtered = entries.len() < report.matrix.len() || opts.filter.is_active();
    let sliced = slice_with_meta(entries, top_k, &mut meta, filtered);

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "workspace_root": report.workspace_root,
        "branches": report.branches,
        "cleanest_branch": report.cleanest_branch,
        "highest_drift_branch": report.highest_drift_branch,
        "summary": report.summary,
        "matrix": sliced,
    });

    Ok(apply_fields_and_budget(
        payload,
        Some("matrix"),
        &["branches"],
        meta,
        opts,
    ))
}

/// Projects a `TimelineTrend`, keeping the most recent `top_k` snapshots in chronological order.
pub fn project_timeline_trend(
    trend: &TimelineTrend,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_items: trend.snapshots.len(),
        ..Default::default()
    };

    let skip_count = trend.snapshots.len().saturating_sub(top_k);
    let recent_snapshots: Vec<_> = trend.snapshots.iter().skip(skip_count).cloned().collect();
    if recent_snapshots.len() < trend.snapshots.len() {
        meta.truncated = true;
        meta.add_reason(match opts.detail {
            DetailLevel::Compact => "detail_compact_top_k",
            DetailLevel::Standard => "detail_standard_top_k",
            DetailLevel::Full => "top_k_limit",
        });
    }
    meta.returned_count = recent_snapshots.len();

    let mut hotspots: Vec<_> = trend
        .churn_hotspots
        .iter()
        .filter(|h| ProjectionFilter::path_matches(&glob_matcher, raw_glob, &h.file_path))
        .cloned()
        .collect();
    if opts.filter.is_active() {
        meta.add_reason("pinpoint_filter");
    }
    if hotspots.len() > top_k {
        hotspots.truncate(top_k);
        meta.truncated = true;
    }

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "initial_score": trend.initial_score,
        "current_score": trend.current_score,
        "score_delta": trend.score_delta,
        "duplication_delta": trend.duplication_delta,
        "total_snapshots": trend.snapshots.len(),
        "snapshots": recent_snapshots,
        "churn_hotspots": hotspots,
    });

    Ok(apply_fields_and_budget(
        payload,
        Some("snapshots"),
        &["churn_hotspots"],
        meta,
        opts,
    ))
}

/// Projects an `OverlapScanResult` sorted by descending confidence, with snippet previews in compact mode.
pub fn project_overlap_result(
    result: &OverlapScanResult,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_items: result.matches.len(),
        ..Default::default()
    };

    let mut matches: Vec<_> = result
        .matches
        .iter()
        .filter(|m| {
            ProjectionFilter::path_matches(&glob_matcher, raw_glob, &m.file_path)
                && opts.filter.matches_rule(&m.algorithm_name, &m.category)
        })
        .cloned()
        .collect();
    matches.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let filtered = matches.len() < result.matches.len() || opts.filter.is_active();
    let mut sliced = slice_with_meta(matches, top_k, &mut meta, filtered);

    if opts.detail == DetailLevel::Compact {
        for item in &mut sliced {
            let (preview, cut_snip) = truncate_preview(&item.snippet, COMPACT_SNIPPET_CHARS);
            item.snippet = preview;
            let (rep_preview, cut_rep) = truncate_preview(
                &item.recommended_library.replacement_snippet,
                COMPACT_SNIPPET_CHARS,
            );
            item.recommended_library.replacement_snippet = rep_preview;
            if cut_snip || cut_rep {
                meta.truncated = true;
                meta.add_reason("detail_compact_snippet_preview");
            }
        }
    }

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "total_files_scanned": result.total_files_scanned,
        "scanned_functions": result.scanned_functions,
        "total_matches": result.matches.len(),
        "summary": result.summary,
        "matches": sliced,
    });

    Ok(apply_fields_and_budget(
        payload,
        Some("matches"),
        &[],
        meta,
        opts,
    ))
}

/// Projects a `CrossPackageReachabilitySummary`, prioritizing dead/unused symbols first.
pub fn project_reachability_summary(
    summary: &CrossPackageReachabilitySummary,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_items: summary.symbol_traces.len(),
        ..Default::default()
    };

    let mut traces: Vec<_> = summary
        .symbol_traces
        .iter()
        .filter(|t| {
            (ProjectionFilter::path_matches(&glob_matcher, raw_glob, &t.declaring_file)
                || ProjectionFilter::path_matches(&glob_matcher, raw_glob, &t.declaring_package))
                && opts.filter.matches_rule(&t.symbol_name, t.status.as_str())
        })
        .cloned()
        .collect();
    traces.sort_by(|a, b| {
        let rank = |s: ReachabilityStatus| match s {
            ReachabilityStatus::DeadInternal => 0u8,
            ReachabilityStatus::UnusedExport => 1,
            ReachabilityStatus::LiveInternal => 2,
            ReachabilityStatus::LiveCrossPackage => 3,
        };
        rank(a.status)
            .cmp(&rank(b.status))
            .then_with(|| b.total_references.cmp(&a.total_references))
    });

    let filtered = traces.len() < summary.symbol_traces.len() || opts.filter.is_active();
    let sliced = slice_with_meta(traces, top_k, &mut meta, filtered);

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "total_packages": summary.total_packages,
        "packages": summary.packages,
        "live_cross_package_symbols": summary.live_cross_package_symbols,
        "live_internal_symbols": summary.live_internal_symbols,
        "unused_exported_symbols": summary.unused_exported_symbols,
        "dead_internal_symbols": summary.dead_internal_symbols,
        "total_cross_package_calls": summary.total_cross_package_calls,
        "symbol_traces": sliced,
    });

    Ok(apply_fields_and_budget(
        payload,
        Some("symbol_traces"),
        &["packages"],
        meta,
        opts,
    ))
}

/// Projects a `DeadClonePruneResult` sorted by descending `lines_removed`.
pub fn project_prune_result(
    result: &DeadClonePruneResult,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_items: result.items.len(),
        ..Default::default()
    };

    let mut items: Vec<_> = result
        .items
        .iter()
        .filter(|i| {
            ProjectionFilter::path_matches(&glob_matcher, raw_glob, &i.file_path)
                && opts.filter.matches_rule(&i.symbol_name, i.status.as_str())
        })
        .cloned()
        .collect();
    items.sort_by_key(|a| std::cmp::Reverse(a.lines_removed));

    let filtered = items.len() < result.items.len() || opts.filter.is_active();
    let mut sliced = slice_with_meta(items, top_k, &mut meta, filtered);

    if opts.detail == DetailLevel::Compact {
        for item in &mut sliced {
            if let Some(ref diff) = item.diff_preview {
                let (preview, cut) = truncate_preview(diff, COMPACT_SNIPPET_CHARS);
                if cut {
                    item.diff_preview = Some(preview);
                    meta.truncated = true;
                    meta.add_reason("detail_compact_snippet_preview");
                }
            }
        }
    }

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "total_candidates": result.total_candidates,
        "pruned_items": result.pruned_items,
        "skipped_items": result.skipped_items,
        "total_lines_removed": result.total_lines_removed,
        "dry_run": result.dry_run,
        "files_affected": result.files_affected,
        "items": sliced,
    });

    Ok(apply_fields_and_budget(
        payload,
        Some("items"),
        &["files_affected"],
        meta,
        opts,
    ))
}
