#![forbid(unsafe_code)]

use super::helpers::{make_json_payload_response, parse_projection_options};
use crate::protocol::{JsonRpcResponse, make_error_response, mcp_tools, rpc_errors};
use cddm_core::{DetailLevel, project_overlap_result, scan_workspace_overlap};
use std::path::Path;

/// Handler for the `cddm_detect_overlap` MCP tool.
pub async fn handle_detect_overlap(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };

    let dir_str = args
        .and_then(|a| a.get(mcp_tools::PARAM_DIRECTORY))
        .and_then(|d| d.as_str())
        .unwrap_or(".");

    let threshold = args
        .and_then(|a| a.get("threshold"))
        .and_then(|t| t.as_f64())
        .unwrap_or(0.3);

    let workspace_path = Path::new(dir_str);
    if !workspace_path.exists() {
        return make_error_response(
            id,
            rpc_errors::INVALID_PARAMS,
            format!("Target directory '{}' does not exist", dir_str),
        );
    }

    match scan_workspace_overlap(workspace_path, threshold) {
        Ok(result) => match project_overlap_result(&result, &proj_opts) {
            Ok(projected) => make_json_payload_response(id, &projected),
            Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
        },
        Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
    }
}
