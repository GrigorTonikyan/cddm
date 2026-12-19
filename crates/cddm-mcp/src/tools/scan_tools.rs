#![forbid(unsafe_code)]

use super::helpers::{
    build_scan_config_from_mcp_args, make_json_payload_response, parse_projection_options,
    run_scan_from_mcp_args,
};
use crate::protocol::{JsonRpcResponse, make_error_response, mcp_tools, rpc_errors};
use cddm_core::{
    DetailLevel, PolicySeverity, QualityGateThresholds, ScanConfig, evaluate_quality_gates,
    generate_sarif_json, project_branch_matrix, project_diff_result, project_monorepo_summary,
    project_sarif_report, project_scan_result, project_timeline_trend, run_diff_scan,
    validate_percentage,
};
use std::path::Path;
use std::sync::{Arc, atomic::AtomicBool};
use tokio::sync::mpsc;

fn parse_optional_percentage(
    args: Option<&serde_json::Value>,
    key: &str,
) -> Result<Option<f64>, String> {
    let Some(val) = args.and_then(|a| a.get(key)) else {
        return Ok(None);
    };
    if val.is_null() {
        return Ok(None);
    }
    let num = val
        .as_f64()
        .ok_or_else(|| format!("Invalid '{key}': expected number between 0.0 and 100.0"))?;
    validate_percentage(key, num).map(Some)
}

pub async fn handle_scan_codebase(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let min_dry_score = match parse_optional_percentage(args, mcp_tools::PARAM_MIN_DRY_SCORE) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    let max_duplication_pct =
        match parse_optional_percentage(args, mcp_tools::PARAM_MAX_DUPLICATION_PCT) {
            Ok(v) => v,
            Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
        };

    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };

    let git_blame = args
        .and_then(|a| a.get(mcp_tools::PARAM_ENABLE_GIT_BLAME))
        .and_then(|b| b.as_bool())
        .unwrap_or(false);

    match run_scan_from_mcp_args(args, git_blame).await {
        Ok(mut scan_res) => {
            if min_dry_score.is_some() || max_duplication_pct.is_some() {
                let thresholds = QualityGateThresholds {
                    max_duplication_pct,
                    min_dry_score,
                    severity: PolicySeverity::Error,
                    remediation: None,
                };
                scan_res
                    .policy_violations
                    .extend(evaluate_quality_gates(&scan_res, &thresholds));
            }
            match project_scan_result(&scan_res, &proj_opts) {
                Ok(projected) => make_json_payload_response(id, &projected),
                Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
            }
        }
        Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
    }
}

pub async fn handle_diff_scan(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let base_ref = args
        .and_then(|a| a.get(mcp_tools::PARAM_BASE_REF))
        .and_then(|b| b.as_str());

    if let Some(base) = base_ref {
        let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
            Ok(v) => v,
            Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
        };
        let target = args
            .and_then(|a| a.get(mcp_tools::PARAM_TARGET_REF))
            .and_then(|t| t.as_str());

        let config = build_scan_config_from_mcp_args(args, false, false);

        let (tx, _rx) = mpsc::channel(100);
        let cancel_flag = Arc::new(AtomicBool::new(false));

        match run_diff_scan(base, target, config, tx, cancel_flag).await {
            Ok(diff_res) => match project_diff_result(&diff_res, &proj_opts) {
                Ok(projected) => make_json_payload_response(id, &projected),
                Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
            },
            Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
        }
    } else {
        make_error_response(
            id,
            rpc_errors::INVALID_PARAMS,
            "Missing required 'base_ref' argument",
        )
    }
}

pub async fn handle_export_sarif(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    match run_scan_from_mcp_args(args, false).await {
        Ok(scan_res) => {
            let sarif = generate_sarif_json(&scan_res);
            match project_sarif_report(&sarif, &scan_res, &proj_opts) {
                Ok(projected) => make_json_payload_response(id, &projected),
                Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
            }
        }
        Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
    }
}

pub fn handle_get_timeline(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    let (dir, min_tokens) = crate::tools::helpers::parse_dir_and_tokens(args);
    let max_samples = args
        .and_then(|a| a.get(mcp_tools::PARAM_MAX_SAMPLES))
        .and_then(|s| s.as_u64())
        .unwrap_or(10) as usize;

    let cancel_flag = Arc::new(AtomicBool::new(false));
    match cddm_core::collect_git_timeline(Path::new(dir), max_samples, min_tokens, cancel_flag) {
        Ok(trend) => match project_timeline_trend(&trend, &proj_opts) {
            Ok(projected) => make_json_payload_response(id, &projected),
            Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
        },
        Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
    }
}

pub fn handle_export_cache_pack(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let default_db_path = cddm_core::resolve_default_cache_path(Path::new("."));
    let default_db_str = default_db_path.to_string_lossy();
    let db_path_str = args
        .and_then(|a| a.get("cache_dir"))
        .and_then(|v| v.as_str())
        .unwrap_or(&default_db_str);
    let out_path_str = args
        .and_then(|a| a.get("output_file").or_else(|| a.get("output_pack_path")))
        .and_then(|v| v.as_str())
        .unwrap_or("cddm-cache.cddmpack");

    match cddm_core::export_cache_pack(Path::new(db_path_str), Path::new(out_path_str)) {
        Ok(summary) => make_json_payload_response(id, &summary),
        Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
    }
}

pub fn handle_import_cache_pack(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    if let Some(pack_str) = args
        .and_then(|a| a.get("pack_file"))
        .and_then(|v| v.as_str())
    {
        let default_target_dir = cddm_core::find_workspace_root(Path::new(".")).join(".cddm");
        let default_target_str = default_target_dir.to_string_lossy();
        let target_dir_str = args
            .and_then(|a| a.get("target_dir").or_else(|| a.get("target_cache_dir")))
            .and_then(|v| v.as_str())
            .unwrap_or(&default_target_str);

        match cddm_core::import_cache_pack(Path::new(pack_str), Path::new(target_dir_str)) {
            Ok(summary) => make_json_payload_response(id, &summary),
            Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
        }
    } else {
        make_error_response(
            id,
            rpc_errors::INVALID_PARAMS,
            "Missing required 'pack_file' parameter",
        )
    }
}

pub async fn handle_scan_monorepo(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    let (dir_str, min_tokens) = crate::tools::helpers::parse_dir_and_tokens(args);
    let include_ignored = args
        .and_then(|a| a.get("include_ignored"))
        .and_then(|b| b.as_bool())
        .unwrap_or(false);

    let config = ScanConfig {
        directory: dir_str.to_string(),
        min_tokens,
        scan_self: false,
        enable_cache: false,
        include_ignored,
        ..Default::default()
    };

    match cddm_core::run_monorepo_scan(Path::new(dir_str), &config).await {
        Ok(summary) => match project_monorepo_summary(&summary, &proj_opts) {
            Ok(projected) => make_json_payload_response(id, &projected),
            Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
        },
        Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
    }
}

pub async fn handle_diff_matrix(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    let branches = args
        .and_then(|a| a.get("branches"))
        .and_then(|b| b.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect::<Vec<_>>()
        });

    let branches = match branches {
        Some(b) if b.len() >= 2 => b,
        _ => {
            return make_error_response(
                id,
                rpc_errors::INVALID_PARAMS,
                "Missing or invalid 'branches' parameter: must provide at least 2 branches",
            );
        }
    };

    let (dir_str, min_tokens) = crate::tools::helpers::parse_dir_and_tokens(args);

    match cddm_core::calculate_branch_matrix(Path::new(dir_str), &branches, Some(min_tokens)) {
        Ok(matrix_res) => match project_branch_matrix(&matrix_res, &proj_opts) {
            Ok(projected) => make_json_payload_response(id, &projected),
            Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
        },
        Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
    }
}
