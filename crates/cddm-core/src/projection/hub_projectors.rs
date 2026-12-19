#![forbid(unsafe_code)]

use super::projectors::slice_with_meta;
use super::shaper::truncate_preview;
use super::{
    DetailLevel, ProjectionFilter, ProjectionMeta, ProjectionOptions, apply_fields_and_budget,
};
use crate::hub::{HubExtractResult, HubScanSummary, HubSyncResult};
use serde_json::{Value, json};

const COMPACT_HUB_SNIPPET_CHARS: usize = 160;
const COMPACT_HUB_CONTENT_CHARS: usize = 400;

/// Projects a `HubScanSummary` with fail-closed cluster/pair totals and compact snippet previews.
pub fn project_hub_scan_summary(
    summary: &HubScanSummary,
    opts: &ProjectionOptions,
) -> Result<Value, String> {
    let glob_matcher = opts.filter.compile_glob()?;
    let raw_glob = opts.filter.file_glob.as_deref();
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_clusters: summary.clusters.len(),
        total_pairs: summary.total_clones,
        total_items: summary.clusters.len(),
        ..Default::default()
    };

    let mut clusters: Vec<_> = summary
        .clusters
        .iter()
        .filter(|c| {
            opts.filter.cluster_id.is_none_or(|cid| c.id == cid)
                && c.occurrences.iter().any(|o| {
                    ProjectionFilter::path_matches(&glob_matcher, raw_glob, &o.file_path)
                        || ProjectionFilter::path_matches(&glob_matcher, raw_glob, &o.repo_name)
                })
        })
        .cloned()
        .collect();
    clusters.sort_by(|a, b| {
        let weight_b = b.token_count * b.occurrences.len();
        let weight_a = a.token_count * a.occurrences.len();
        weight_b.cmp(&weight_a)
    });

    let filtered = clusters.len() < summary.clusters.len() || opts.filter.is_active();
    let mut sliced_clusters = slice_with_meta(clusters, top_k, &mut meta, filtered);

    if opts.detail == DetailLevel::Compact {
        for cluster in &mut sliced_clusters {
            for occ in &mut cluster.occurrences {
                if let Some(ref snip) = occ.snippet {
                    let (preview, cut) = truncate_preview(snip, COMPACT_HUB_SNIPPET_CHARS);
                    if cut {
                        occ.snippet = Some(preview);
                        meta.truncated = true;
                        meta.add_reason("detail_compact_snippet_preview");
                    }
                }
            }
        }
    }

    let mut pairs = summary.top_cross_repo_pairs.clone();
    if pairs.len() > top_k {
        pairs.truncate(top_k);
        meta.truncated = true;
    }

    let mut matrix = summary.duplication_matrix.clone();
    if matrix.len() > top_k {
        matrix.truncate(top_k);
        meta.truncated = true;
    }

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "hub_name": summary.hub_name,
        "total_repos": summary.total_repos,
        "repos": summary.repos,
        "total_files": summary.total_files,
        "total_tokens": summary.total_tokens,
        "total_clones": summary.total_clones,
        "cross_repo_clones": summary.cross_repo_clones,
        "cross_repo_clusters": summary.cross_repo_clusters,
        "organization_dry_score": summary.organization_dry_score,
        "cross_repo_duplication_pct": summary.cross_repo_duplication_pct,
        "duplication_matrix": matrix,
        "clusters": sliced_clusters,
        "top_cross_repo_pairs": pairs,
    });

    Ok(apply_fields_and_budget(
        payload,
        Some("clusters"),
        &["top_cross_repo_pairs", "duplication_matrix", "repos"],
        meta,
        opts,
    ))
}

/// Projects a `HubExtractResult`, slicing files/updates and previewing large content in compact mode.
pub fn project_hub_extract_result(result: &HubExtractResult, opts: &ProjectionOptions) -> Value {
    let top_k = opts.effective_top_k();
    let total_items = result.generated_files.len() + result.repo_updates.len();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_items,
        ..Default::default()
    };

    let mut gen_files = result.generated_files.clone();
    let mut repo_updates = result.repo_updates.clone();
    if gen_files.len() > top_k {
        gen_files.truncate(top_k);
        meta.truncated = true;
        meta.add_reason(match opts.detail {
            DetailLevel::Compact => "detail_compact_top_k",
            DetailLevel::Standard => "detail_standard_top_k",
            DetailLevel::Full => "top_k_limit",
        });
    }
    if repo_updates.len() > top_k {
        repo_updates.truncate(top_k);
        meta.truncated = true;
        meta.add_reason(match opts.detail {
            DetailLevel::Compact => "detail_compact_top_k",
            DetailLevel::Standard => "detail_standard_top_k",
            DetailLevel::Full => "top_k_limit",
        });
    }

    if opts.detail == DetailLevel::Compact {
        for f in &mut gen_files {
            let (preview, cut) = truncate_preview(&f.content, COMPACT_HUB_CONTENT_CHARS);
            if cut {
                f.content = preview;
                meta.truncated = true;
                meta.add_reason("detail_compact_snippet_preview");
            }
        }
        for u in &mut repo_updates {
            let (preview, cut) = truncate_preview(&u.patch_diff, COMPACT_HUB_CONTENT_CHARS);
            if cut {
                u.patch_diff = preview;
                meta.truncated = true;
                meta.add_reason("detail_compact_snippet_preview");
            }
        }
    }

    meta.returned_count = gen_files.len();

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "package_name": result.package_name,
        "package_type": result.package_type,
        "target_dir": result.target_dir,
        "generated_files": gen_files,
        "repo_updates": repo_updates,
        "lines_saved": result.lines_saved,
        "repos_updated": result.repos_updated,
    });

    apply_fields_and_budget(
        payload,
        Some("generated_files"),
        &["repo_updates"],
        meta,
        opts,
    )
}

/// Projects a `HubSyncResult` under `ProjectionOptions`.
pub fn project_hub_sync_result(result: &HubSyncResult, opts: &ProjectionOptions) -> Value {
    let top_k = opts.effective_top_k();

    let mut meta = ProjectionMeta {
        detail: opts.detail,
        total_items: result.sync_manifest.len(),
        ..Default::default()
    };

    let manifest = slice_with_meta(result.sync_manifest.clone(), top_k, &mut meta, false);

    let payload = json!({
        "summary_mode": opts.detail == DetailLevel::Compact,
        "status": result.status,
        "remote_endpoint": result.remote_endpoint,
        "peers_synced": result.peers_synced,
        "total_remote_tokens": result.total_remote_tokens,
        "cross_repo_matches_found": result.cross_repo_matches_found,
        "privacy_mode": result.privacy_mode,
        "duration_ms": result.duration_ms,
        "sync_manifest": manifest,
    });

    apply_fields_and_budget(payload, Some("sync_manifest"), &[], meta, opts)
}
