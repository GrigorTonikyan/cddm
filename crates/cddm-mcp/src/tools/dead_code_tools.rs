#![forbid(unsafe_code)]

use cddm_core::dead_code::{DeadCodeConfig, run_dead_code_detection};
use cddm_core::{
    DeadCodeGate, DetailLevel, PolicyEngine, apply_dead_code_gate, project_dead_code_summary,
    project_prune_result, project_reachability_summary,
};
use serde_json::Value;

use super::helpers::{make_json_payload_response, parse_projection_options};
use crate::protocol::{JsonRpcResponse, make_error_response, mcp_tools, rpc_errors};

/// Handle tool `cddm_detect_dead_code`: finds unreferenced functions, unreachable blocks, and dead clones.
pub async fn handle_detect_dead_code(id: Option<Value>, args: Option<&Value>) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    let (directory, _) = crate::tools::helpers::parse_dir_and_tokens(args);
    let min_tokens = crate::tools::helpers::get_usize_param(args, "min_tokens", 30);
    let static_only = crate::tools::helpers::get_bool_param(args, "static_only", false);
    let report_path = crate::tools::helpers::get_string_param(args, "report_path");
    let report_content = crate::tools::helpers::get_string_param(args, "report_content");
    let include_ignored = args
        .and_then(|a| a.get("include_ignored"))
        .and_then(|b| b.as_bool());
    let ignore_patterns =
        crate::tools::helpers::get_string_array_param(args, mcp_tools::PARAM_IGNORE_PATTERNS);
    let cddmignore_path =
        crate::tools::helpers::get_string_param(args, mcp_tools::PARAM_CDDMIGNORE);
    let fail_on_findings =
        crate::tools::helpers::get_bool_param(args, mcp_tools::PARAM_FAIL_ON_FINDINGS, false);
    let max_items = crate::tools::helpers::get_usize_arg(args, mcp_tools::PARAM_MAX_ITEMS);

    let engine = PolicyEngine::discover(std::path::Path::new(directory), None);
    let gate = DeadCodeGate::resolve(
        fail_on_findings,
        max_items,
        engine.config().dead_code.as_ref(),
    );

    let config = DeadCodeConfig {
        directory: directory.to_string(),
        min_tokens,
        static_only,
        report_path,
        report_content,
        languages: None,
        ignore: ignore_patterns,
        include_ignored,
        cddmignore_path,
    };

    match run_dead_code_detection(config).await {
        Ok(mut summary) => {
            if let Some(ref gate_spec) = gate {
                apply_dead_code_gate(&mut summary, gate_spec);
            }
            match project_dead_code_summary(&summary, &proj_opts) {
                Ok(projected) => make_json_payload_response(id, &projected),
                Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
            }
        }
        Err(err) => make_error_response(id, rpc_errors::INTERNAL_ERROR, err.to_string()),
    }
}

/// Handle tool `cddm_prune_dead_clones`: safely prunes dead clone clusters with closed-loop reachability verification.
pub async fn handle_prune_dead_clones(id: Option<Value>, args: Option<&Value>) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    let (directory, _) = crate::tools::helpers::parse_dir_and_tokens(args);
    let min_tokens = crate::tools::helpers::get_usize_param(args, "min_tokens", 30);
    let dry_run = crate::tools::helpers::get_bool_param(args, "dry_run", false);
    let safe_only = crate::tools::helpers::get_bool_param(args, "safe_only", true);
    let threshold = args
        .and_then(|a| a.get("threshold"))
        .and_then(|t| t.as_f64())
        .unwrap_or(0.90);
    let item_ids = args
        .and_then(|a| a.get("item_ids"))
        .and_then(|ids| ids.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_u64().map(|n| n as usize))
                .collect()
        });

    let config = cddm_core::dead_code::DeadClonePruneConfig {
        directory: directory.to_string(),
        min_tokens,
        dry_run,
        safe_only,
        confidence_threshold: threshold,
        item_ids,
        languages: None,
        ignore: None,
    };

    match cddm_core::dead_code::prune_dead_clone_clusters(config).await {
        Ok(result) => match project_prune_result(&result, &proj_opts) {
            Ok(projected) => make_json_payload_response(id, &projected),
            Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
        },
        Err(err) => make_error_response(id, rpc_errors::INTERNAL_ERROR, err.to_string()),
    }
}

/// Handle tool `cddm_trace_reachability`: computes cross-package call-graph reachability for polyglot monorepos.
pub async fn handle_trace_reachability(id: Option<Value>, args: Option<&Value>) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    let directory = args
        .and_then(|a| a.get("directory"))
        .and_then(|d| d.as_str())
        .unwrap_or(".");
    let min_tokens = args
        .and_then(|a| a.get("min_tokens"))
        .and_then(|m| m.as_u64())
        .unwrap_or(30) as usize;

    let config = DeadCodeConfig {
        directory: directory.to_string(),
        min_tokens,
        static_only: false,
        ..Default::default()
    };

    match run_dead_code_detection(config).await {
        Ok(summary) => {
            let reachability = summary.reachability_summary.unwrap_or_default();
            match project_reachability_summary(&reachability, &proj_opts) {
                Ok(projected) => make_json_payload_response(id, &projected),
                Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
            }
        }
        Err(err) => make_error_response(id, rpc_errors::INTERNAL_ERROR, err.to_string()),
    }
}
