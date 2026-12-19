#![forbid(unsafe_code)]

pub mod clone_tools;
pub mod coverage_tools;
pub mod dead_code_tools;
pub mod extract_tools;
pub mod helpers;
pub mod hub_tools;
pub mod overlap_tools;
pub mod policy_tools;
pub mod refactor_exec_tools;
pub mod refactor_tools;
pub mod scan_tools;
pub mod schema_helpers;
pub mod schemas;
pub mod schemas_extended;
pub mod semantic_tools;

use crate::protocol::{
    JSONRPC_VERSION, JsonRpcResponse, make_error_response, mcp_tools, rpc_errors,
};
use serde_json::json;

/// Generates the MCP tools list response containing all registered tool schemas.
pub fn tools_list_response(id: Option<serde_json::Value>) -> JsonRpcResponse {
    JsonRpcResponse {
        jsonrpc: JSONRPC_VERSION.to_string(),
        id,
        result: Some(json!({
            "tools": schemas::get_tool_definitions()
        })),
        error: None,
        headers: None,
    }
}

/// Dispatches an incoming MCP tool invocation by name to its corresponding handler.
pub async fn dispatch_tool_call(
    id: Option<serde_json::Value>,
    params: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let tool_name = params
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or("");
    let args = params.and_then(|p| p.get("arguments"));

    match tool_name {
        mcp_tools::SCAN_CODEBASE => scan_tools::handle_scan_codebase(id, args).await,
        mcp_tools::DIFF_SCAN => scan_tools::handle_diff_scan(id, args).await,
        mcp_tools::GET_CLONE_PAIR => clone_tools::handle_get_clone_pair(id, args),
        mcp_tools::SUGGEST_REFACTOR => refactor_tools::handle_suggest_refactor(id, args),
        mcp_tools::GET_CLONE_CLUSTER => clone_tools::handle_get_clone_cluster(id, args).await,
        mcp_tools::SUGGEST_CLUSTER_REFACTOR => {
            refactor_tools::handle_suggest_cluster_refactor(id, args).await
        }
        mcp_tools::EXPORT_SARIF => scan_tools::handle_export_sarif(id, args).await,
        mcp_tools::GET_TIMELINE => scan_tools::handle_get_timeline(id, args),
        mcp_tools::CHECK_SUPPRESSION => policy_tools::handle_check_suppression(id, args),
        mcp_tools::APPLY_CLUSTER_REFACTOR => {
            refactor_exec_tools::handle_apply_cluster_refactor(id, args)
        }
        mcp_tools::GENERATE_AI_PROMPT => refactor_tools::handle_generate_ai_prompt(id, args).await,
        mcp_tools::AST_REFACTOR => refactor_exec_tools::handle_ast_refactor(id, args),
        mcp_tools::VERIFY_REFACTOR => refactor_exec_tools::handle_verify_refactor(id, args),
        mcp_tools::CHECK_POLICIES => policy_tools::handle_check_policies(id, args).await,
        mcp_tools::HEAL_REFACTOR => refactor_exec_tools::handle_heal_refactor(id, args).await,
        mcp_tools::EXPORT_CACHE_PACK => scan_tools::handle_export_cache_pack(id, args),
        mcp_tools::IMPORT_CACHE_PACK => scan_tools::handle_import_cache_pack(id, args),
        mcp_tools::SCAN_MONOREPO => scan_tools::handle_scan_monorepo(id, args).await,
        mcp_tools::GET_SEMANTIC_GRAPH => semantic_tools::handle_get_semantic_graph(id, args),
        mcp_tools::COMPARE_SEMANTIC_GRAPHS => {
            semantic_tools::handle_compare_semantic_graphs(id, args)
        }
        mcp_tools::SCAN_CROSS_LANGUAGE => semantic_tools::handle_scan_cross_language(id, args),
        mcp_tools::EXTRACT_SHARED_MODULE => {
            extract_tools::handle_extract_shared_module(id, args).await
        }
        mcp_tools::DETECT_OVERLAP => overlap_tools::handle_detect_overlap(id, args).await,
        mcp_tools::SCAN_HUB => hub_tools::handle_scan_hub(id, args).await,
        mcp_tools::EXTRACT_HUB_PACKAGE => hub_tools::handle_extract_hub_package(id, args).await,
        mcp_tools::SYNC_HUB => hub_tools::handle_sync_hub(id, args).await,
        mcp_tools::CORRELATE_COVERAGE => coverage_tools::handle_correlate_coverage(id, args).await,
        mcp_tools::DETECT_DEAD_CLONES => coverage_tools::handle_detect_dead_clones(id, args).await,
        mcp_tools::DETECT_DEAD_CODE => dead_code_tools::handle_detect_dead_code(id, args).await,
        mcp_tools::PRUNE_DEAD_CLONES => dead_code_tools::handle_prune_dead_clones(id, args).await,
        mcp_tools::TRACE_REACHABILITY => dead_code_tools::handle_trace_reachability(id, args).await,
        mcp_tools::SEMANTIC_NEURAL_SCAN => semantic_tools::handle_semantic_neural_scan(id, args),

        mcp_tools::DIFF_MATRIX => scan_tools::handle_diff_matrix(id, args).await,
        _ => make_error_response(
            id,
            rpc_errors::METHOD_NOT_FOUND,
            format!("Tool '{}' not found", tool_name),
        ),
    }
}
