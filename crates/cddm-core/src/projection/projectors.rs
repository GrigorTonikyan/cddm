#![forbid(unsafe_code)]

use super::{
    DetailLevel, ProjectionFilter, ProjectionMeta, ProjectionOptions, apply_fields_and_budget,
    severity_rank,
};
use crate::types::{
    CloneCluster, CloneStatus, CompactClusterSummary, CompactPolicyViolation, DiffScanResult,
    PolicyEvaluationResult, PolicyViolation, ScanResult,
};
use ignore::gitignore::Gitignore;
use serde_json::{Value, json};

fn filter_and_sort_violations(
    violations: &[PolicyViolation],
    opts: &ProjectionOptions,
    glob_matcher: &Option<Gitignore>,
    raw_glob: Option<&str>,
) -> Vec<PolicyViolation> {
    let mut filtered: Vec<PolicyViolation> = violations
        .iter()
        .filter(|v| {
            opts.filter
                .cluster_id
                .is_none_or(|cid| v.cluster_id == Some(cid))
                && opts.filter.matches_rule(&v.rule_name, &v.rule_type)
                && opts.filter.matches_severity(v.severity)
                && (ProjectionFilter::path_matches(glob_matcher, raw_glob, &v.file_a)
                    || v.file_b.as_deref().is_some_and(|fb| {
                        ProjectionFilter::path_matches(glob_matcher, raw_glob, fb)
                    }))
        })
        .cloned()
        .collect();
    filtered.sort_by_key(|a| std::cmp::Reverse(severity_rank(a.severity)));
    filtered
}

pub(crate) fn slice_with_meta<T>(
    items: Vec<T>,
    top_k: usize,
    meta: &mut ProjectionMeta,
    filtered: bool,
) -> Vec<T> {
    if filtered {
        meta.add_reason("pinpoint_filter");
    }
    let total_after_filter = items.len();
    let sliced: Vec<T> = items.into_iter().take(top_k).collect();
    if sliced.len() < total_after_filter {
        meta.truncated = true;
        let reason = match meta.detail {
            DetailLevel::Compact => "detail_compact_top_k",
            DetailLevel::Standard => "detail_standard_top_k",
            DetailLevel::Full => "top_k_limit",
        };
        meta.add_reason(reason);
    }
    if sliced.len() < meta.total_items {
        meta.truncated = true;
    }
    meta.returned_count = sliced.len();
    sliced
}

/// Projects a full `ScanResult` according to `ProjectionOptions` while preserving fail-closed totals.
pub fn project_scan_result(res: &ScanResult, opts: &ProjectionOptions) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_clusters: res.total_clusters,
        total_pairs: res.total_clones,
        total_violations: res.policy_violations.len(),
        total_items: res.total_clusters,
        ..Default::default()
    };

    let mut clusters: Vec<CloneCluster> = res
        .clone_clusters
        .iter()
        .filter(|c| {
            opts.filter.cluster_id.is_none_or(|cid| c.id == cid)
                && c.occurrences
                    .iter()
                    .any(|o| ProjectionFilter::path_matches(&glob_matcher, raw_glob, &o.file))
        })
        .cloned()
        .collect();
    clusters.sort_by(|a, b| {
        let weight_b = b.token_count * b.occurrences.len();
        let weight_a = a.token_count * a.occurrences.len();
        weight_b.cmp(&weight_a)
    });

    let mut violations =
        filter_and_sort_violations(&res.policy_violations, opts, &glob_matcher, raw_glob);

    let filtered = clusters.len() < res.clone_clusters.len()
        || violations.len() < res.policy_violations.len()
        || opts.filter.is_active();

    match opts.detail {
        DetailLevel::Compact => {
            let sliced_clusters = slice_with_meta(clusters, top_k, &mut meta, filtered);
            let top_clusters: Vec<CompactClusterSummary> = sliced_clusters
                .iter()
                .map(CompactClusterSummary::from_cluster)
                .collect();
            let top_violations: Vec<CompactPolicyViolation> = violations
                .iter()
                .take(top_k)
                .map(|v| CompactPolicyViolation {
                    rule_name: v.rule_name.clone(),
                    rule_type: (!v.rule_type.is_empty()).then(|| v.rule_type.clone()),
                    severity: v.severity,
                    file_a: v.file_a.clone(),
                    file_b: v.file_b.clone(),
                    line_count: v.line_count,
                    max_lines: v.max_lines,
                    message: v.message.clone(),
                })
                .collect();
            if top_violations.len() < violations.len() {
                meta.truncated = true;
                meta.add_reason("detail_compact_top_k");
            }

            let mut payload = json!({
                "summary_mode": true,
                "scan_id": res.scan_id,
                "total_files": res.total_files,
                "total_tokens": res.total_tokens,
                "total_clones": res.total_clones,
                "total_clusters": res.total_clusters,
                "duplication_percentage": res.duplication_percentage,
                "dry_health_score": res.dry_health_score,
                "duration_ms": res.duration_ms,
                "language_breakdown": res.language_breakdown,
                "policy_violations_count": res.policy_violations.len(),
                "top_clusters": top_clusters,
            });
            if !top_violations.is_empty()
                && let Some(obj) = payload.as_object_mut()
            {
                obj.insert("top_violations".to_string(), json!(top_violations));
            }
            Ok(apply_fields_and_budget(
                payload,
                Some("top_clusters"),
                &["top_violations", "language_breakdown"],
                meta,
                opts,
            ))
        }
        DetailLevel::Standard | DetailLevel::Full => {
            let sliced_clusters = slice_with_meta(clusters, top_k, &mut meta, filtered);
            let mut pairs: Vec<_> = res
                .clone_pairs
                .iter()
                .filter(|p| {
                    ProjectionFilter::path_matches(&glob_matcher, raw_glob, &p.file_a)
                        || ProjectionFilter::path_matches(&glob_matcher, raw_glob, &p.file_b)
                })
                .cloned()
                .collect();
            if pairs.len() > top_k {
                pairs.truncate(top_k);
                meta.truncated = true;
            }
            if violations.len() > top_k {
                violations.truncate(top_k);
                meta.truncated = true;
            }
            let payload = json!({
                "scan_id": res.scan_id,
                "total_files": res.total_files,
                "total_tokens": res.total_tokens,
                "total_clones": res.total_clones,
                "total_clusters": res.total_clusters,
                "duplication_percentage": res.duplication_percentage,
                "dry_health_score": res.dry_health_score,
                "clone_pairs": pairs,
                "clone_clusters": sliced_clusters,
                "duration_ms": res.duration_ms,
                "language_breakdown": res.language_breakdown,
                "policy_violations": violations,
                "target_directory": res.target_directory,
            });
            Ok(apply_fields_and_budget(
                payload,
                Some("clone_clusters"),
                &["clone_pairs", "policy_violations", "language_breakdown"],
                meta,
                opts,
            ))
        }
    }
}

/// Projects a `DiffScanResult` according to `ProjectionOptions`.
pub fn project_diff_result(
    res: &DiffScanResult,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_pairs: res.diff_clones.len(),
        total_items: res.diff_clones.len(),
        ..Default::default()
    };

    let mut items: Vec<_> = res
        .diff_clones
        .iter()
        .filter(|d| {
            ProjectionFilter::path_matches(&glob_matcher, raw_glob, &d.clone_pair.file_a)
                || ProjectionFilter::path_matches(&glob_matcher, raw_glob, &d.clone_pair.file_b)
        })
        .cloned()
        .collect();
    items.sort_by_key(|d| match d.status {
        CloneStatus::New => 0,
        CloneStatus::Legacy => 1,
        CloneStatus::Resolved => 2,
    });

    let filtered = items.len() < res.diff_clones.len() || opts.filter.is_active();
    let sliced = slice_with_meta(items, top_k, &mut meta, filtered);

    match opts.detail {
        DetailLevel::Compact => {
            let payload = json!({
                "summary_mode": true,
                "scan_id": res.scan_id,
                "summary": res.summary,
                "top_diff_clones": sliced,
                "duration_ms": res.duration_ms,
            });
            Ok(apply_fields_and_budget(
                payload,
                Some("top_diff_clones"),
                &[],
                meta,
                opts,
            ))
        }
        DetailLevel::Standard | DetailLevel::Full => {
            let payload = json!({
                "scan_id": res.scan_id,
                "summary": res.summary,
                "diff_clones": sliced,
                "duration_ms": res.duration_ms,
            });
            Ok(apply_fields_and_budget(
                payload,
                Some("diff_clones"),
                &[],
                meta,
                opts,
            ))
        }
    }
}

/// Projects a `PolicyEvaluationResult` according to `ProjectionOptions`.
pub fn project_policy_result(
    eval: &PolicyEvaluationResult,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_violations: eval.total_violations,
        total_items: eval.total_violations,
        ..Default::default()
    };

    let items = filter_and_sort_violations(&eval.violations, opts, &glob_matcher, raw_glob);

    let filtered = items.len() < eval.violations.len() || opts.filter.is_active();
    let sliced = slice_with_meta(items, top_k, &mut meta, filtered);

    match opts.detail {
        DetailLevel::Compact => {
            let top_violations: Vec<CompactPolicyViolation> = sliced
                .into_iter()
                .map(|v| CompactPolicyViolation {
                    rule_name: v.rule_name,
                    rule_type: (!v.rule_type.is_empty()).then_some(v.rule_type),
                    severity: v.severity,
                    file_a: v.file_a,
                    file_b: v.file_b,
                    line_count: v.line_count,
                    max_lines: v.max_lines,
                    message: v.message,
                })
                .collect();
            let payload = json!({
                "summary_mode": true,
                "passed": eval.passed,
                "total_violations": eval.total_violations,
                "error_count": eval.error_count,
                "warning_count": eval.warning_count,
                "info_count": eval.info_count,
                "top_violations": top_violations,
            });
            Ok(apply_fields_and_budget(
                payload,
                Some("top_violations"),
                &[],
                meta,
                opts,
            ))
        }
        DetailLevel::Standard | DetailLevel::Full => {
            let payload = json!({
                "passed": eval.passed,
                "total_violations": eval.total_violations,
                "error_count": eval.error_count,
                "warning_count": eval.warning_count,
                "info_count": eval.info_count,
                "violations": sliced,
            });
            Ok(apply_fields_and_budget(
                payload,
                Some("violations"),
                &[],
                meta,
                opts,
            ))
        }
    }
}
