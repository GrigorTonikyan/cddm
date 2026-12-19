#![forbid(unsafe_code)]

use super::helpers::{make_json_payload_response, parse_projection_options};
use crate::protocol::{JsonRpcResponse, make_error_response, rpc_errors};
use cddm_core::{
    DetailLevel, HubExtractRequest, build_adhoc_hub_config, generate_hub_extraction,
    load_hub_config, project_hub_extract_result, project_hub_scan_summary, project_hub_sync_result,
    run_hub_scan,
};
use std::path::Path;

/// Handler for the `cddm_scan_hub` MCP tool.
pub async fn handle_scan_hub(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let config_path = args
        .and_then(|a| a.get("config_path"))
        .and_then(|p| p.as_str());

    let min_tokens = args
        .and_then(|a| a.get("min_tokens"))
        .and_then(|m| m.as_u64())
        .unwrap_or(50) as usize;

    let config = if let Some(p) = config_path {
        match load_hub_config(p) {
            Ok(cfg) => cfg,
            Err(err) => return make_error_response(id, rpc_errors::INVALID_PARAMS, err),
        }
    } else if let Some(repos) = args
        .and_then(|a| a.get("repositories"))
        .and_then(|r| r.as_array())
    {
        let repo_paths: Vec<&Path> = repos
            .iter()
            .filter_map(|r| r.as_str())
            .map(Path::new)
            .collect();
        build_adhoc_hub_config("mcp-hub", &repo_paths, min_tokens)
    } else if Path::new(cddm_core::DEFAULT_HUB_CONFIG_FILE).exists() {
        match load_hub_config(cddm_core::DEFAULT_HUB_CONFIG_FILE) {
            Ok(cfg) => cfg,
            Err(err) => return make_error_response(id, rpc_errors::INTERNAL_ERROR, err),
        }
    } else {
        build_adhoc_hub_config("mcp-hub", &[Path::new(".")], min_tokens)
    };

    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };

    match run_hub_scan(&config).await {
        Ok(summary) => match project_hub_scan_summary(&summary, &proj_opts) {
            Ok(projected) => make_json_payload_response(id, &projected),
            Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
        },
        Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
    }
}

/// Handler for the `cddm_extract_hub_package` MCP tool.
pub async fn handle_extract_hub_package(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let cluster_id = match args
        .and_then(|a| a.get("cluster_id"))
        .and_then(|c| c.as_u64())
    {
        Some(cid) => cid as usize,
        None => {
            return make_error_response(
                id,
                rpc_errors::INVALID_PARAMS,
                "Missing required parameter 'cluster_id'".to_string(),
            );
        }
    };

    let target_package_name = args
        .and_then(|a| a.get("package_name"))
        .and_then(|n| n.as_str())
        .unwrap_or("@org/shared-extracted")
        .to_string();

    let package_type = args
        .and_then(|a| a.get("package_type"))
        .and_then(|t| t.as_str())
        .unwrap_or("npm")
        .to_string();

    let target_dir = args
        .and_then(|a| a.get("target_dir"))
        .and_then(|d| d.as_str())
        .unwrap_or("./packages/shared-extracted")
        .to_string();

    let dry_run = args
        .and_then(|a| a.get("dry_run"))
        .and_then(|d| d.as_bool())
        .unwrap_or(true);

    let config_path = args
        .and_then(|a| a.get("config_path"))
        .and_then(|p| p.as_str());

    let hub_config = if let Some(p) = config_path {
        load_hub_config(p).ok()
    } else if Path::new(cddm_core::DEFAULT_HUB_CONFIG_FILE).exists() {
        load_hub_config(cddm_core::DEFAULT_HUB_CONFIG_FILE).ok()
    } else {
        Some(build_adhoc_hub_config("mcp-hub", &[Path::new(".")], 50))
    };

    let summary = if let Some(ref cfg) = hub_config {
        match run_hub_scan(cfg).await {
            Ok(s) => s,
            Err(e) => return make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
        }
    } else {
        return make_error_response(
            id,
            rpc_errors::INTERNAL_ERROR,
            "Failed to resolve Federation Hub configuration".to_string(),
        );
    };

    let request = HubExtractRequest {
        hub_config,
        cluster_id,
        target_package_name,
        package_type,
        target_dir,
        dry_run,
    };

    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };

    match generate_hub_extraction(&summary, &request) {
        Ok(result) => {
            let projected = project_hub_extract_result(&result, &proj_opts);
            make_json_payload_response(id, &projected)
        }
        Err(e) => make_error_response(id, rpc_errors::INVALID_PARAMS, e),
    }
}

/// Handler for the `cddm_sync_hub` MCP tool.
pub async fn handle_sync_hub(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let repo_name = args
        .and_then(|a| a.get("repo_name"))
        .and_then(|r| r.as_str())
        .unwrap_or("local-workspace")
        .to_string();

    let hub_config = args
        .and_then(|a| a.get("hub_config"))
        .and_then(|p| p.as_str())
        .map(|s| s.to_string());

    let remote_endpoint = args
        .and_then(|a| a.get("remote_endpoint"))
        .and_then(|e| e.as_str())
        .map(|s| s.to_string());

    let org_salt = args
        .and_then(|a| a.get("org_salt"))
        .and_then(|s| s.as_str())
        .map(|s| s.to_string());

    let dry_run = args
        .and_then(|a| a.get("dry_run"))
        .and_then(|d| d.as_bool())
        .unwrap_or(false);

    let request = cddm_core::HubSyncRequest {
        hub_config,
        remote_endpoint,
        repo_name,
        org_salt,
        bidirectional: true,
        dry_run,
    };

    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };

    match cddm_core::sync_hub_peering(&request).await {
        Ok(res) => {
            let projected = project_hub_sync_result(&res, &proj_opts);
            make_json_payload_response(id, &projected)
        }
        Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
    }
}
