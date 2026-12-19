#![forbid(unsafe_code)]

use crate::protocol::{JSONRPC_VERSION, JsonRpcResponse, mcp_resources};
use cddm_core::{DEFAULT_COMPACT_TOP_K, DEFAULT_MAX_BYTES, DEFAULT_STANDARD_TOP_K};
use serde_json::json;

/// Returns the `cddm://agent-guide` MCP resource payload documenting context-budget rules.
pub fn agent_guide_response(id: Option<serde_json::Value>) -> JsonRpcResponse {
    let markdown = format!(
        "# CDDM Agent-First Tooling Guide\n\n\
         ## 1. Compact-by-Default & Byte Budgets\n\
         All analysis, semantic, monorepo, hub, overlap, reachability, pruning, clone, and \
         refactor-suggestion tools (`scan_codebase`, `cddm_diff_scan`, `cddm_check_policies`, \
         `cddm_detect_dead_code`, `cddm_semantic_neural_scan`, `cddm_correlate_coverage`, \
         `cddm_detect_dead_clones`, `cddm_get_semantic_graph`, `cddm_compare_semantic_graphs`, \
         `cddm_scan_cross_language`, `cddm_scan_monorepo`, `cddm_diff_matrix`, `cddm_get_timeline`, \
         `cddm_export_sarif`, `cddm_scan_hub`, `cddm_extract_hub_package`, `cddm_sync_hub`, \
         `cddm_detect_overlap`, `cddm_trace_reachability`, `cddm_prune_dead_clones`, \
         `cddm_get_clone_pair`, `cddm_suggest_refactor`, `cddm_suggest_cluster_refactor`, \
         `cddm_generate_ai_prompt`) default to `detail=\"compact\"` (top {DEFAULT_COMPACT_TOP_K} items), \
         emit compact JSON without pretty-print whitespace overhead, and enforce a \
         `{DEFAULT_MAX_BYTES}`-byte (`max_bytes`) budget.\n\n\
         ## 2. Projection & Pinpoint Filter Parameters\n\
         - `detail`: `\"compact\"` (default), `\"standard\"` (top {DEFAULT_STANDARD_TOP_K}), or `\"full\"` (opt-in)\n\
         - `top_k`: override item count limit\n\
         - `fields`: project specific keys while preserving fail-closed `_meta` totals\n\
         - `max_bytes`: override byte budget (`0` = unlimited)\n\
         - `file_glob`: pinpoint files (e.g. `crates/cddm-core/**/*.rs`)\n\
         - `rule_id`: filter violations or SARIF rules by name/type\n\
         - `min_severity`: `\"error\"`, `\"warning\"`, or `\"info\"`\n\
         - `cluster_id`: pinpoint a single N-way clone cluster\n\n\
         ## 3. Fail-Closed `_meta` Telemetry\n\
         Every projected response includes `_meta` computed BEFORE truncation:\n\
         - `total_clusters`, `total_pairs`, `total_violations`, `total_items`\n\
         - `returned_count`, `truncated`, `omitted_reasons`, `max_bytes`, `returned_bytes`, `next_step`\n\n\
         ## 4. Recommended Drill-Down Workflow\n\
         1. Call `scan_codebase` or `cddm_check_policies` with defaults (`detail=\"compact\"`).\n\
         2. Inspect `_meta` totals and `top_clusters` / `top_violations`.\n\
         3. Drill down with `cddm_get_clone_cluster(cluster_id=...)` or `file_glob` / `rule_id`.\n\
         4. Synthesize patches via `cddm_suggest_cluster_refactor` or `cddm_ast_refactor`.\n"
    );

    JsonRpcResponse {
        jsonrpc: JSONRPC_VERSION.to_string(),
        id,
        result: Some(json!({
            "contents": [
                {
                    "uri": mcp_resources::URI_AGENT_GUIDE,
                    "mimeType": mcp_resources::MIME_TEXT_MARKDOWN,
                    "text": markdown
                }
            ]
        })),
        error: None,
        headers: None,
    }
}

/// Decodes percent-encoded URI path segments.
pub fn urlencoding_decode(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '%' {
            if let (Some(c1), Some(c2)) = (chars.next(), chars.next()) {
                let hex_str = format!("{c1}{c2}");
                if let Ok(byte) = u8::from_str_radix(&hex_str, 16) {
                    result.push(byte as char);
                } else {
                    result.push_str(&format!("%{c1}{c2}"));
                }
            } else {
                result.push('%');
            }
        } else {
            result.push(ch);
        }
    }
    result
}
