#![forbid(unsafe_code)]

use super::helpers::{
    get_bool_arg, get_str_arg, parse_occurrences_locations, resolve_occurrences_from_args,
};
use crate::protocol::{
    JsonRpcResponse, make_app_widget_response, make_error_response, make_text_response, mcp_tools,
    rpc_errors,
};
use cddm_core::{
    DEFAULT_HEAL_ITERATIONS, DEFAULT_PROVIDER_TIMEOUT_SECS, DEFAULT_TEMPERATURE,
    apply_cluster_refactor_branch, generate_ast_cluster_refactor, verify_refactor_test_suite,
};
use std::path::Path;

pub fn handle_apply_cluster_refactor(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    if let Some(patch) = get_str_arg(args, mcp_tools::PARAM_PATCH) {
        let dry_run = get_bool_arg(args, "dry_run", false);
        let (branch_name, create_branch) =
            match args.and_then(|a| a.get(mcp_tools::PARAM_CREATE_BRANCH)) {
                Some(serde_json::Value::String(s)) => (Some(s.as_str()), true),
                Some(serde_json::Value::Bool(b)) => {
                    (get_str_arg(args, mcp_tools::PARAM_BRANCH_NAME), *b)
                }
                _ => (get_str_arg(args, mcp_tools::PARAM_BRANCH_NAME), false),
            };

        if dry_run {
            match cddm_core::apply_patch_to_workspace(patch, true) {
                Ok(patch_res) => {
                    let res = cddm_core::types::ApplyRefactorBranchResult {
                        success: patch_res.success,
                        branch_created: None,
                        modified_files: patch_res.modified_files,
                        hunks_applied: patch_res.hunks_applied,
                        message: format!("[DRY RUN] {}", patch_res.message),
                    };
                    make_text_response(id, serde_json::to_string(&res).unwrap_or_default())
                }
                Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
            }
        } else {
            match apply_cluster_refactor_branch(Path::new("."), patch, branch_name, create_branch) {
                Ok(res) => make_text_response(id, serde_json::to_string(&res).unwrap_or_default()),
                Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
            }
        }
    } else {
        make_error_response(
            id,
            rpc_errors::INVALID_PARAMS,
            "Missing required 'patch' parameter",
        )
    }
}

pub fn handle_ast_refactor(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    if let Some(args_val) = args {
        let fn_name = args_val
            .get("custom_function_name")
            .and_then(|v| v.as_str());
        let target_mod = args_val.get("target_module_path").and_then(|v| v.as_str());
        let custom_params: Option<Vec<String>> = args_val
            .get("custom_parameter_names")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            });

        let occurrences = parse_occurrences_locations(args_val);
        if occurrences.is_empty() {
            return make_error_response(
                id,
                rpc_errors::INVALID_PARAMS,
                "No occurrences provided for AST refactoring",
            );
        }

        match generate_ast_cluster_refactor(
            &occurrences,
            fn_name,
            target_mod,
            custom_params.as_deref(),
        ) {
            Ok(ast_res) => {
                let json_str = serde_json::to_string(&ast_res).unwrap_or_default();
                let include_widget = args_val
                    .get(mcp_tools::PARAM_INCLUDE_WIDGET)
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if include_widget {
                    let first_occ = occurrences.first();
                    let file = first_occ.map(|o| o.file.as_str()).unwrap_or("site.rs");
                    let lines = first_occ
                        .map(|o| (o.start_line, o.end_line))
                        .unwrap_or((1, 1));
                    let widget = crate::apps::generate_diff_split_view_widget(
                        "AST Cluster Refactoring Diff",
                        file,
                        lines,
                        &ast_res.target_module_path,
                        (1, ast_res.helper_function_code.lines().count()),
                        &ast_res.helper_function_code,
                        &ast_res.helper_function_code,
                        Some(&ast_res.unified_patch),
                    );
                    let widget_val = serde_json::to_value(&widget).unwrap_or_default();
                    make_app_widget_response(id, json_str, &widget_val)
                } else {
                    make_text_response(id, json_str)
                }
            }
            Err(err) => make_error_response(id, rpc_errors::INTERNAL_ERROR, err),
        }
    } else {
        make_error_response(
            id,
            rpc_errors::INVALID_PARAMS,
            "Missing arguments for cddm_ast_refactor",
        )
    }
}

pub fn handle_verify_refactor(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let dir_str = args
        .and_then(|a| a.get("directory"))
        .and_then(|v| v.as_str())
        .unwrap_or(".");
    let test_cmd = args
        .and_then(|a| a.get("test_command"))
        .and_then(|v| v.as_str());
    let branch = args
        .and_then(|a| a.get("branch_name"))
        .and_then(|v| v.as_str());
    let timeout = args
        .and_then(|a| a.get("timeout_seconds"))
        .and_then(|v| v.as_u64());

    if let Some(patch) = args.and_then(|a| a.get("patch")).and_then(|v| v.as_str())
        && let Err(e) = cddm_core::apply_patch_to_workspace_dir(Path::new(dir_str), patch, true)
    {
        return make_error_response(
            id,
            rpc_errors::INVALID_PARAMS,
            format!("Patch verification failed: {e}"),
        );
    }

    match verify_refactor_test_suite(Path::new(dir_str), test_cmd, branch, timeout) {
        Ok(v_res) => {
            let json_str = serde_json::to_string(&v_res).unwrap_or_default();
            make_text_response(id, json_str)
        }
        Err(err) => make_error_response(id, rpc_errors::INTERNAL_ERROR, err),
    }
}

pub async fn handle_heal_refactor(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    if let Some(args_val) = args {
        let dir_str = args_val
            .get("directory")
            .and_then(|v| v.as_str())
            .unwrap_or(".");
        let cluster_id = args_val
            .get("cluster_id")
            .and_then(|v| v.as_u64())
            .map(|c| c as usize);
        let pair_id = args_val
            .get("pair_id")
            .and_then(|v| v.as_u64())
            .map(|p| p as usize);
        let provider_str = args_val
            .get("provider")
            .and_then(|v| v.as_str())
            .unwrap_or("mock");
        let get_str = |k: &str| {
            args_val
                .get(k)
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        };
        let model = get_str("model");
        let api_key = get_str("api_key");
        let endpoint = get_str("endpoint");
        let max_iters = args_val
            .get("max_iterations")
            .and_then(|v| v.as_u64())
            .unwrap_or(DEFAULT_HEAL_ITERATIONS as u64) as usize;
        let verify = args_val
            .get("verify")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let test_cmd = get_str("test_command");
        let branch = get_str("branch_name");
        let fn_name = get_str("function_name");
        let target_mod = get_str("target_module");

        let occurrences = resolve_occurrences_from_args(args).await;

        let provider_kind = match provider_str.to_lowercase().as_str() {
            "gemini" => cddm_core::AiProviderKind::Gemini,
            "claude" | "anthropic" => cddm_core::AiProviderKind::Claude,
            "openai" => cddm_core::AiProviderKind::OpenAi,
            "ollama" => cddm_core::AiProviderKind::Ollama,
            "custom" => cddm_core::AiProviderKind::Custom,
            _ => cddm_core::AiProviderKind::Mock,
        };

        let req = cddm_core::HealRefactorRequest {
            cluster_id,
            pair_id,
            occurrences,
            function_name: fn_name,
            target_module: target_mod,
            custom_instructions: None,
            provider_config: cddm_core::AiProviderConfig {
                provider: provider_kind,
                model,
                api_key,
                endpoint,
                temperature: Some(DEFAULT_TEMPERATURE),
                timeout_secs: Some(DEFAULT_PROVIDER_TIMEOUT_SECS),
            },
            max_iterations: max_iters,
            apply_branch: branch,
            verify,
            test_cmd,
            workspace_root: Some(Path::new(dir_str).to_path_buf()),
        };

        match cddm_core::heal_cluster_refactor(Path::new(dir_str), &req).await {
            Ok(heal_res) => {
                let json_str = serde_json::to_string(&heal_res).unwrap_or_default();
                make_text_response(id, json_str)
            }
            Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
        }
    } else {
        make_error_response(
            id,
            rpc_errors::INVALID_PARAMS,
            "Missing arguments for cddm_heal_refactor",
        )
    }
}
