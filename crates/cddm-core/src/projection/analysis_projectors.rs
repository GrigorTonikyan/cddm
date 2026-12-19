#![forbid(unsafe_code)]

use super::projectors::slice_with_meta;
use super::{
    DetailLevel, ProjectionFilter, ProjectionMeta, ProjectionOptions, apply_fields_and_budget,
};
use crate::coverage::CoverageCorrelationSummary;
use crate::dead_code::{CompactDeadCodeItem, DeadCodeSummary};
use crate::neural::NeuralScanResult;
use crate::types::{CloneCluster, ScanResult};
use serde_json::{Value, json};

/// Projects a `DeadCodeSummary` according to `ProjectionOptions`.
pub fn project_dead_code_summary(
    summary: &DeadCodeSummary,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_items: summary.total_dead_items,
        ..Default::default()
    };

    let mut items: Vec<_> = summary
        .items
        .iter()
        .filter(|item| {
            ProjectionFilter::path_matches(&glob_matcher, raw_glob, &item.file_path)
                && opts
                    .filter
                    .matches_rule(&item.symbol_name, &format!("{:?}", item.kind))
        })
        .cloned()
        .collect();
    items.sort_by(|a, b| {
        b.estimated_lines_saved
            .cmp(&a.estimated_lines_saved)
            .then_with(|| b.token_count.cmp(&a.token_count))
    });

    let filtered = items.len() < summary.items.len() || opts.filter.is_active();
    let sliced = slice_with_meta(items, top_k, &mut meta, filtered);

    match opts.detail {
        DetailLevel::Compact => {
            let top_items: Vec<CompactDeadCodeItem> = sliced
                .into_iter()
                .map(|item| CompactDeadCodeItem {
                    id: item.id,
                    file_path: item.file_path,
                    symbol_name: item.symbol_name,
                    kind: item.kind,
                    line_span: format!("{}-{}", item.line_start, item.line_end),
                    estimated_lines_saved: item.estimated_lines_saved,
                    confidence: item.confidence,
                    reason: item.reason,
                })
                .collect();
            let mut payload = json!({
                "summary_mode": true,
                "total_dead_items": summary.total_dead_items,
                "dead_functions": summary.dead_functions,
                "unreachable_blocks": summary.unreachable_blocks,
                "dead_clones": summary.dead_clones,
                "uncovered_items": summary.uncovered_items,
                "total_dead_lines": summary.total_dead_lines,
                "estimated_savings_pct": summary.estimated_savings_pct,
                "top_items": top_items,
            });
            if let Some(ref gate) = summary.gate {
                payload["gate"] = json!(gate);
            }
            Ok(apply_fields_and_budget(
                payload,
                Some("top_items"),
                &[],
                meta,
                opts,
            ))
        }
        DetailLevel::Standard | DetailLevel::Full => {
            let mut payload = json!({
                "total_dead_items": summary.total_dead_items,
                "dead_functions": summary.dead_functions,
                "unreachable_blocks": summary.unreachable_blocks,
                "dead_clones": summary.dead_clones,
                "uncovered_items": summary.uncovered_items,
                "total_dead_lines": summary.total_dead_lines,
                "estimated_savings_pct": summary.estimated_savings_pct,
                "items": sliced,
            });
            if let Some(ref reach) = summary.reachability_summary {
                payload["reachability_summary"] = json!(reach);
            }
            if let Some(ref gate) = summary.gate {
                payload["gate"] = json!(gate);
            }
            Ok(apply_fields_and_budget(
                payload,
                Some("items"),
                &[],
                meta,
                opts,
            ))
        }
    }
}

/// Projects a `NeuralScanResult` according to `ProjectionOptions`.
pub fn project_neural_scan_result(
    res: &NeuralScanResult,
    directory: &str,
    threshold: f32,
    dimension: usize,
    use_hnsw: bool,
    use_sq8: bool,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_pairs: res.total_neural_pairs,
        total_items: res.pairs.len(),
        ..Default::default()
    };

    let mut pairs: Vec<_> = res
        .pairs
        .iter()
        .filter(|p| {
            ProjectionFilter::path_matches(&glob_matcher, raw_glob, &p.file_a)
                || ProjectionFilter::path_matches(&glob_matcher, raw_glob, &p.file_b)
        })
        .cloned()
        .collect();
    pairs.sort_by(|a, b| {
        b.similarity
            .partial_cmp(&a.similarity)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let filtered = pairs.len() < res.pairs.len() || opts.filter.is_active();
    let sliced = slice_with_meta(pairs, top_k, &mut meta, filtered);

    let list_key = match opts.detail {
        DetailLevel::Compact => "top_pairs",
        DetailLevel::Standard | DetailLevel::Full => "pairs",
    };

    let mut payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "directory": directory,
        "threshold": threshold,
        "dimension": dimension,
        "use_hnsw": use_hnsw,
        "use_sq8": use_sq8,
        "total_blocks_embedded": res.total_blocks_embedded,
        "total_neural_pairs": res.total_neural_pairs,
        "high_confidence_count": res.high_confidence_count,
    });
    if let Some(ref idx) = res.index_type {
        payload["index_type"] = json!(idx);
    }
    if let Some(ratio) = res.memory_reduction_ratio {
        payload["memory_reduction_ratio"] = json!(ratio);
    }
    payload[list_key] = json!(sliced);

    Ok(apply_fields_and_budget(
        payload,
        Some(list_key),
        &[],
        meta,
        opts,
    ))
}

/// Projects a `CoverageCorrelationSummary` according to `ProjectionOptions`.
pub fn project_coverage_summary(
    summary: &CoverageCorrelationSummary,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_pairs: summary.total_clone_pairs,
        total_items: summary.metrics.len(),
        ..Default::default()
    };

    let mut metrics: Vec<_> = summary
        .metrics
        .iter()
        .filter(|m| {
            ProjectionFilter::path_matches(&glob_matcher, raw_glob, &m.file_a)
                || ProjectionFilter::path_matches(&glob_matcher, raw_glob, &m.file_b)
        })
        .cloned()
        .collect();
    metrics.sort_by(|a, b| {
        b.risk_score
            .partial_cmp(&a.risk_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let filtered = metrics.len() < summary.metrics.len() || opts.filter.is_active();
    let sliced = slice_with_meta(metrics, top_k, &mut meta, filtered);

    let list_key = match opts.detail {
        DetailLevel::Compact => "top_metrics",
        DetailLevel::Standard | DetailLevel::Full => "metrics",
    };

    let mut payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "total_clone_pairs": summary.total_clone_pairs,
        "dead_code_clones": summary.dead_code_clones,
        "test_gap_clones": summary.test_gap_clones,
        "hot_path_clones": summary.hot_path_clones,
        "total_runtime_hits": summary.total_runtime_hits,
        "overall_covered_clones_pct": summary.overall_covered_clones_pct,
    });
    payload[list_key] = json!(sliced);

    Ok(apply_fields_and_budget(
        payload,
        Some(list_key),
        &[],
        meta,
        opts,
    ))
}

/// Projects an OASIS SARIF JSON report while preserving valid SARIF envelope fields and `_meta`.
pub fn project_sarif_report(
    sarif: &Value,
    scan_res: &ScanResult,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let total_results = sarif
        .get("runs")
        .and_then(|r| r.as_array())
        .and_then(|arr| arr.first())
        .and_then(|run| run.get("results"))
        .and_then(|res| res.as_array())
        .map_or(0, Vec::len);

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_clusters: scan_res.total_clusters,
        total_pairs: scan_res.total_clones,
        total_violations: scan_res.policy_violations.len(),
        total_items: total_results,
        ..Default::default()
    };

    let mut out = sarif.clone();
    if let Some(results_arr) = out
        .get_mut("runs")
        .and_then(|r| r.as_array_mut())
        .and_then(|arr| arr.first_mut())
        .and_then(|run| run.get_mut("results"))
        .and_then(|res| res.as_array_mut())
    {
        let filtered_items: Vec<Value> = results_arr
            .iter()
            .filter(|item| {
                let rule_ok = opts.filter.rule_id.as_deref().is_none_or(|rid| {
                    item.get("ruleId")
                        .and_then(|v| v.as_str())
                        .is_some_and(|s| s.to_ascii_lowercase().contains(&rid.to_ascii_lowercase()))
                });
                let file_ok = glob_matcher.is_none()
                    || item
                        .get("locations")
                        .and_then(|l| l.as_array())
                        .is_some_and(|locs| {
                            locs.iter().any(|loc| {
                                loc.pointer("/physicalLocation/artifactLocation/uri")
                                    .and_then(|u| u.as_str())
                                    .is_some_and(|uri| {
                                        ProjectionFilter::path_matches(&glob_matcher, raw_glob, uri)
                                    })
                            })
                        });
                rule_ok && file_ok
            })
            .cloned()
            .collect();

        let filtered = filtered_items.len() < results_arr.len() || opts.filter.is_active();
        *results_arr = slice_with_meta(filtered_items, top_k, &mut meta, filtered);
    }

    let mut shaped = apply_fields_and_budget(out, None, &[], meta.clone(), opts);
    let budget = opts.effective_max_bytes();
    if budget > 0 {
        let mut updated_meta: ProjectionMeta = shaped
            .get("_meta")
            .and_then(|m| serde_json::from_value(m.clone()).ok())
            .unwrap_or(meta);
        let trimmed_results = super::shaper::trim_nested_array_to_budget(
            &mut shaped,
            "/runs/0/results",
            budget,
            &mut updated_meta,
            true,
        );
        let trimmed_rules = super::shaper::trim_nested_array_to_budget(
            &mut shaped,
            "/runs/0/tool/driver/rules",
            budget,
            &mut updated_meta,
            false,
        );
        if trimmed_results || trimmed_rules {
            let len = serde_json::to_string(&shaped).map(|s| s.len()).unwrap_or(0);
            super::shaper::sync_returned_bytes(&mut shaped, &mut updated_meta, len);
        }
    }
    Ok(shaped)
}

/// Projects a single clone cluster's occurrences and code snippets under `ProjectionOptions`.
pub fn project_clone_cluster(
    cluster: &CloneCluster,
    occurrences_with_code: Vec<Value>,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_clusters: 1,
        total_items: occurrences_with_code.len(),
        ..Default::default()
    };

    let filtered_items: Vec<Value> = occurrences_with_code
        .into_iter()
        .filter(|occ| {
            occ.get("file")
                .and_then(|f| f.as_str())
                .is_some_and(|f| ProjectionFilter::path_matches(&glob_matcher, raw_glob, f))
        })
        .collect();

    let filtered = filtered_items.len() < cluster.occurrences.len() || opts.filter.is_active();
    let mut sliced = slice_with_meta(filtered_items, top_k, &mut meta, filtered);

    if opts.detail == DetailLevel::Compact {
        for occ in &mut sliced {
            let preview_opt = occ
                .get("code")
                .and_then(|c| c.as_str())
                .filter(|code| code.len() > 240)
                .map(|code| code.chars().take(240).collect::<String>());
            if let Some(preview) = preview_opt
                && let Some(obj) = occ.as_object_mut()
            {
                obj.insert(
                    "code".to_string(),
                    json!(format!("{preview}\n... [truncated]")),
                );
                meta.truncated = true;
                meta.add_reason("detail_compact_snippet_preview");
            }
        }
    }

    let payload = json!({
        "cluster_id": cluster.id,
        "clone_type": format!("{:?}", cluster.clone_type),
        "token_count": cluster.token_count,
        "similarity": cluster.similarity,
        "fragment_hash": cluster.fragment_hash,
        "total_occurrences": cluster.occurrences.len(),
        "occurrences": sliced,
    });

    Ok(apply_fields_and_budget(
        payload,
        Some("occurrences"),
        &[],
        meta,
        opts,
    ))
}
