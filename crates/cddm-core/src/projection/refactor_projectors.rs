#![forbid(unsafe_code)]

use super::projectors::slice_with_meta;
use super::shaper::{
    apply_fields_and_budget_with_text_keys, sync_returned_bytes, trim_nested_array_to_budget,
};
use super::{
    DetailLevel, ProjectionFilter, ProjectionMeta, ProjectionOptions, apply_fields_and_budget,
};
use crate::refactor::{ClusterRefactorSuggestion, RefactorSuggestion};
use serde_json::{Value, json};

const COMPACT_LINE_CAP: usize = 50;
const STANDARD_LINE_CAP: usize = 200;

fn effective_line_cap(opts: &ProjectionOptions) -> usize {
    if let Some(k) = opts.top_k {
        k
    } else {
        match opts.detail {
            DetailLevel::Compact => COMPACT_LINE_CAP,
            DetailLevel::Standard => STANDARD_LINE_CAP,
            DetailLevel::Full => usize::MAX,
        }
    }
}

/// Projects localized source lines for a clone pair while preserving true `line_count` values.
#[allow(clippy::too_many_arguments)]
pub fn project_clone_pair(
    file_a: &str,
    start_line_a: usize,
    end_line_a: usize,
    lines_a: &[String],
    file_b: &str,
    start_line_b: usize,
    end_line_b: usize,
    lines_b: &[String],
    opts: &ProjectionOptions,
) -> Value {
    let line_cap = effective_line_cap(opts);
    let sliced_a: Vec<String> = lines_a.iter().take(line_cap).cloned().collect();
    let sliced_b: Vec<String> = lines_b.iter().take(line_cap).cloned().collect();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_pairs: 1,
        total_items: lines_a.len() + lines_b.len(),
        returned_count: sliced_a.len() + sliced_b.len(),
        ..Default::default()
    };

    if sliced_a.len() < lines_a.len() || sliced_b.len() < lines_b.len() {
        meta.truncated = true;
        meta.add_reason(match opts.detail {
            DetailLevel::Compact => "detail_compact_line_cap",
            DetailLevel::Standard => "detail_standard_line_cap",
            DetailLevel::Full => "top_k_limit",
        });
    }

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "fragment_a": {
            "file": file_a,
            "start_line": start_line_a,
            "end_line": end_line_a,
            "line_count": lines_a.len(),
            "lines": sliced_a,
        },
        "fragment_b": {
            "file": file_b,
            "start_line": start_line_b,
            "end_line": end_line_b,
            "line_count": lines_b.len(),
            "lines": sliced_b,
        }
    });

    let mut shaped = apply_fields_and_budget(payload, None, &[], meta.clone(), opts);
    let budget = opts.effective_max_bytes();
    if budget > 0 {
        let mut updated_meta: ProjectionMeta = shaped
            .get("_meta")
            .and_then(|m| serde_json::from_value(m.clone()).ok())
            .unwrap_or(meta);
        let trimmed_a = trim_nested_array_to_budget(
            &mut shaped,
            "/fragment_a/lines",
            budget,
            &mut updated_meta,
            false,
        );
        let trimmed_b = trim_nested_array_to_budget(
            &mut shaped,
            "/fragment_b/lines",
            budget,
            &mut updated_meta,
            false,
        );
        if trimmed_a || trimmed_b {
            let len_a = shaped
                .pointer("/fragment_a/lines")
                .and_then(|v| v.as_array())
                .map_or(0, Vec::len);
            let len_b = shaped
                .pointer("/fragment_b/lines")
                .and_then(|v| v.as_array())
                .map_or(0, Vec::len);
            updated_meta.returned_count = len_a + len_b;
            let bytes = serde_json::to_string(&shaped).map(|s| s.len()).unwrap_or(0);
            sync_returned_bytes(&mut shaped, &mut updated_meta, bytes);
        }
    }
    shaped
}

/// Projects a pairwise `RefactorSuggestion` with line caps and patch budget trimming.
pub fn project_refactor_suggestion(
    suggestion: &RefactorSuggestion,
    opts: &ProjectionOptions,
) -> Value {
    let line_cap = effective_line_cap(opts);
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_pairs: 1,
        total_items: suggestion.common_body_lines.len(),
        ..Default::default()
    };

    let body_lines: Vec<String> = suggestion
        .common_body_lines
        .iter()
        .take(line_cap)
        .cloned()
        .collect();
    if body_lines.len() < suggestion.common_body_lines.len() {
        meta.truncated = true;
        meta.add_reason(match opts.detail {
            DetailLevel::Compact => "detail_compact_line_cap",
            DetailLevel::Standard => "detail_standard_line_cap",
            DetailLevel::Full => "top_k_limit",
        });
    }

    let mut param_diffs = suggestion.parameter_differences.clone();
    if param_diffs.len() > top_k {
        param_diffs.truncate(top_k);
        meta.truncated = true;
    }

    meta.returned_count = body_lines.len();

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "suggested_function_name": suggestion.suggested_function_name,
        "strategy": suggestion.strategy,
        "common_body_lines": body_lines,
        "parameter_differences": param_diffs,
        "target_module_hint": suggestion.target_module_hint,
        "unified_patch": suggestion.unified_patch,
        "lines_saved": suggestion.lines_saved,
    });

    apply_fields_and_budget_with_text_keys(
        payload,
        Some("common_body_lines"),
        &["parameter_differences"],
        &["unified_patch"],
        meta,
        opts,
    )
}

/// Projects a multi-site `ClusterRefactorSuggestion` with `file_glob` filtering and budget caps.
pub fn project_cluster_refactor_suggestion(
    suggestion: &ClusterRefactorSuggestion,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();
    let line_cap = effective_line_cap(opts);

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_clusters: 1,
        total_items: suggestion.sites.len(),
        ..Default::default()
    };

    let sites: Vec<_> = suggestion
        .sites
        .iter()
        .filter(|s| ProjectionFilter::path_matches(&glob_matcher, raw_glob, &s.file))
        .cloned()
        .collect();
    let filtered = sites.len() < suggestion.sites.len() || opts.filter.is_active();
    let sliced_sites = slice_with_meta(sites, top_k, &mut meta, filtered);

    let body_lines: Vec<String> = suggestion
        .common_body_lines
        .iter()
        .take(line_cap)
        .cloned()
        .collect();
    if body_lines.len() < suggestion.common_body_lines.len() {
        meta.truncated = true;
        meta.add_reason(match opts.detail {
            DetailLevel::Compact => "detail_compact_line_cap",
            DetailLevel::Standard => "detail_standard_line_cap",
            DetailLevel::Full => "top_k_limit",
        });
    }

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "cluster_id": suggestion.cluster_id,
        "suggested_function_name": suggestion.suggested_function_name,
        "strategy": suggestion.strategy,
        "common_body_lines": body_lines,
        "target_module_hint": suggestion.target_module_hint,
        "sites": sliced_sites,
        "unified_patch": suggestion.unified_patch,
        "total_lines_saved": suggestion.total_lines_saved,
    });

    Ok(apply_fields_and_budget_with_text_keys(
        payload,
        Some("sites"),
        &["common_body_lines"],
        &["unified_patch"],
        meta,
        opts,
    ))
}

/// Shapes a generated AI refactoring prompt under `ProjectionOptions` and `max_bytes`.
pub fn project_ai_prompt(
    prompt_text: &str,
    function_name: &str,
    target_module: &str,
    occurrence_count: usize,
    opts: &ProjectionOptions,
) -> Value {
    let count = occurrence_count.max(1);
    let meta = ProjectionMeta {
        detail: opts.detail,
        total_items: count,
        returned_count: count,
        ..Default::default()
    };

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "function_name": function_name,
        "target_module": target_module,
        "occurrence_count": occurrence_count,
        "prompt": prompt_text,
    });

    apply_fields_and_budget_with_text_keys(payload, None, &[], &["prompt"], meta, opts)
}
