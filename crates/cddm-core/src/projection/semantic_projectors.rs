#![forbid(unsafe_code)]

use super::projectors::slice_with_meta;
use super::{
    DetailLevel, ProjectionFilter, ProjectionMeta, ProjectionOptions, apply_fields_and_budget,
};
use crate::semantic_graph::{ControlFlowGraph, CrossLanguageClonePair, ProgramDependenceGraph};
use serde_json::{Value, json};

const COMPACT_CFG_NODE_LIMIT: usize = 20;

/// Projects extracted CFG/PDG graphs according to `ProjectionOptions`.
///
/// Preserves `cfg_count`, `pdg_count`, `cfgs` (with nodes and `wl_hash`), and `pdgs` keys for
/// backwards compatibility while stripping redundant embedded CFG duplicates inside compact PDGs.
pub fn project_semantic_graph(
    file: &str,
    language: &str,
    cfgs: &[ControlFlowGraph],
    pdgs: &[ProgramDependenceGraph],
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_items: cfgs.len(),
        ..Default::default()
    };

    let matched_indices: Vec<usize> = cfgs
        .iter()
        .enumerate()
        .filter(|(_, cfg)| {
            ProjectionFilter::path_matches(&glob_matcher, raw_glob, &cfg.file_path)
                && opts.filter.matches_rule(&cfg.function_name, language)
        })
        .map(|(idx, _)| idx)
        .collect();

    let filtered = matched_indices.len() < cfgs.len() || opts.filter.is_active();
    let sliced_indices = slice_with_meta(matched_indices, top_k, &mut meta, filtered);

    let (cfgs_val, pdgs_val) = match opts.detail {
        DetailLevel::Compact => {
            let mut compact_cfgs = Vec::with_capacity(sliced_indices.len());
            let mut compact_pdgs = Vec::with_capacity(sliced_indices.len());
            for idx in &sliced_indices {
                let cfg = &cfgs[*idx];
                let nodes_truncated = cfg.nodes.len() > COMPACT_CFG_NODE_LIMIT;
                if nodes_truncated {
                    meta.truncated = true;
                    meta.add_reason("detail_compact_graph_nodes");
                }
                let nodes_slice: Vec<_> = cfg
                    .nodes
                    .iter()
                    .take(COMPACT_CFG_NODE_LIMIT)
                    .cloned()
                    .collect();
                compact_cfgs.push(json!({
                    "file_path": cfg.file_path,
                    "function_name": cfg.function_name,
                    "line_start": cfg.line_start,
                    "line_end": cfg.line_end,
                    "wl_hash": cfg.wl_hash,
                    "node_count": cfg.nodes.len(),
                    "edge_count": cfg.edges.len(),
                    "nodes": nodes_slice,
                }));
                if let Some(pdg) = pdgs.get(*idx) {
                    compact_pdgs.push(json!({
                        "function_name": pdg.cfg.function_name,
                        "wl_hash": pdg.cfg.wl_hash,
                        "line_start": pdg.cfg.line_start,
                        "line_end": pdg.cfg.line_end,
                        "data_edge_count": pdg.data_edges.len(),
                    }));
                }
            }
            (json!(compact_cfgs), json!(compact_pdgs))
        }
        DetailLevel::Standard | DetailLevel::Full => {
            let full_cfgs: Vec<&ControlFlowGraph> =
                sliced_indices.iter().map(|idx| &cfgs[*idx]).collect();
            let full_pdgs: Vec<&ProgramDependenceGraph> = sliced_indices
                .iter()
                .filter_map(|idx| pdgs.get(*idx))
                .collect();
            (json!(full_cfgs), json!(full_pdgs))
        }
    };

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "file": file,
        "language": language,
        "cfg_count": cfgs.len(),
        "pdg_count": pdgs.len(),
        "cfgs": cfgs_val,
        "pdgs": pdgs_val,
    });

    Ok(apply_fields_and_budget(
        payload,
        Some("cfgs"),
        &["pdgs"],
        meta,
        opts,
    ))
}

/// Shapes a pairwise semantic graph comparison response under `ProjectionOptions`.
pub fn project_semantic_comparison(mut payload: Value, opts: &ProjectionOptions) -> Value {
    if let Some(obj) = payload.as_object_mut() {
        obj.insert(
            "summary_mode".to_string(),
            json!(opts.detail == DetailLevel::Compact),
        );
    }
    let meta = ProjectionMeta {
        detail: opts.detail,
        total_items: 1,
        returned_count: 1,
        ..Default::default()
    };
    apply_fields_and_budget(payload, None, &[], meta, opts)
}

/// Projects cross-language semantic clone pairs sorted by descending `hybrid_score`.
pub fn project_cross_language_pairs(
    directory: &str,
    threshold: f64,
    pairs: &[CrossLanguageClonePair],
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_pairs: pairs.len(),
        total_items: pairs.len(),
        ..Default::default()
    };

    let mut filtered_pairs: Vec<CrossLanguageClonePair> = pairs
        .iter()
        .filter(|p| {
            ProjectionFilter::path_matches(&glob_matcher, raw_glob, &p.file_a)
                || ProjectionFilter::path_matches(&glob_matcher, raw_glob, &p.file_b)
        })
        .cloned()
        .collect();
    filtered_pairs.sort_by(|a, b| {
        b.hybrid_score
            .partial_cmp(&a.hybrid_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let filtered = filtered_pairs.len() < pairs.len() || opts.filter.is_active();
    let sliced = slice_with_meta(filtered_pairs, top_k, &mut meta, filtered);

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "directory": directory,
        "threshold": threshold,
        "total_pairs": pairs.len(),
        "pairs": sliced,
    });

    Ok(apply_fields_and_budget(
        payload,
        Some("pairs"),
        &[],
        meta,
        opts,
    ))
}

/// Shapes a pairwise neural similarity comparison response under `ProjectionOptions`.
pub fn project_neural_pair_comparison(mut payload: Value, opts: &ProjectionOptions) -> Value {
    if let Some(obj) = payload.as_object_mut() {
        obj.insert(
            "summary_mode".to_string(),
            json!(opts.detail == DetailLevel::Compact),
        );
    }
    let meta = ProjectionMeta {
        detail: opts.detail,
        total_items: 1,
        returned_count: 1,
        ..Default::default()
    };
    apply_fields_and_budget(payload, None, &[], meta, opts)
}
