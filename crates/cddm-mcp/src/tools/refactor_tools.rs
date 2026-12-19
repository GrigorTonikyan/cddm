#![forbid(unsafe_code)]

use super::helpers::{
    get_bool_arg, get_str_arg, make_json_payload_response, parse_clone_pair_args,
    parse_occurrences_locations, parse_projection_options, resolve_occurrences_from_args,
    run_scan_from_mcp_args,
};
use crate::protocol::{
    JsonRpcResponse, make_app_widget_response, make_error_response, mcp_tools, rpc_errors,
};
use cddm_core::{
    AiRefactorPromptRequest, CloneType, DEFAULT_EXTRACTED_FUNCTION_NAME,
    DEFAULT_HEAL_LINES_SAVED_MULTIPLIER, DEFAULT_HEAL_SIMILARITY, DEFAULT_HEAL_TOKEN_COUNT,
    DEFAULT_TARGET_MODULE, DetailLevel, analyze_clone_refactoring, analyze_cluster_refactoring,
    generate_ai_refactor_prompt, project_ai_prompt, project_cluster_refactor_suggestion,
    project_refactor_suggestion,
};

fn respond_suggestion(
    id: Option<serde_json::Value>,
    projected: serde_json::Value,
    widget: Option<crate::apps::types::AppWidget>,
) -> JsonRpcResponse {
    if let Some(w) = widget {
        let widget_val = serde_json::to_value(&w).unwrap_or_default();
        let mut val = projected;
        if let Some(obj) = val.as_object_mut() {
            obj.insert("_widget".to_string(), widget_val.clone());
        }
        let json_text = serde_json::to_string(&val).unwrap_or_default();
        make_app_widget_response(id, json_text, &widget_val)
    } else {
        make_json_payload_response(id, &projected)
    }
}

pub fn handle_suggest_refactor(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    if let Some((fa, sa, ea, fb, sb, eb)) = parse_clone_pair_args(args) {
        match analyze_clone_refactoring(fa, (sa, ea), fb, (sb, eb)) {
            Ok(suggestion) => {
                let widget = if get_bool_arg(args, mcp_tools::PARAM_INCLUDE_WIDGET, false) {
                    let common_body = suggestion.common_body_lines.join("\n");
                    Some(crate::apps::generate_diff_split_view_widget(
                        "Clone Pair Refactoring Diff",
                        fa,
                        (sa, ea),
                        fb,
                        (sb, eb),
                        &common_body,
                        &common_body,
                        Some(&suggestion.unified_patch),
                    ))
                } else {
                    None
                };
                let projected = project_refactor_suggestion(&suggestion, &proj_opts);
                respond_suggestion(id, projected, widget)
            }
            Err(e) => make_error_response(id, rpc_errors::INVALID_PARAMS, e),
        }
    } else {
        make_error_response(
            id,
            rpc_errors::INVALID_PARAMS,
            "Missing required line range parameters",
        )
    }
}

pub async fn handle_suggest_cluster_refactor(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    let cluster_id_opt = args
        .and_then(|a| a.get(mcp_tools::PARAM_CLUSTER_ID))
        .and_then(|cid| cid.as_u64())
        .map(|cid| cid as usize);

    let explicit_occs = args.map(parse_occurrences_locations).unwrap_or_default();

    if !explicit_occs.is_empty() {
        if explicit_occs.len() < 2 {
            return make_error_response(
                id,
                rpc_errors::INVALID_PARAMS,
                "At least 2 occurrence locations required for cluster refactoring",
            );
        }

        match analyze_cluster_refactoring("cluster-custom", &explicit_occs) {
            Ok(suggestion) => {
                let widget = if get_bool_arg(args, mcp_tools::PARAM_INCLUDE_WIDGET, false) {
                    let first_file = explicit_occs
                        .first()
                        .map(|o| o.file.as_str())
                        .unwrap_or("site_a.rs");
                    let common_body = suggestion.common_body_lines.join("\n");
                    Some(crate::apps::generate_diff_split_view_widget(
                        "Cluster Refactoring Diff",
                        first_file,
                        (1, 1),
                        &suggestion.target_module_hint,
                        (1, 1),
                        &common_body,
                        &common_body,
                        Some(&suggestion.unified_patch),
                    ))
                } else {
                    None
                };
                match project_cluster_refactor_suggestion(&suggestion, &proj_opts) {
                    Ok(projected) => respond_suggestion(id, projected, widget),
                    Err(msg) => make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
                }
            }
            Err(e) => make_error_response(id, rpc_errors::INVALID_PARAMS, e),
        }
    } else if let Some(target_id) = cluster_id_opt {
        match run_scan_from_mcp_args(args, false).await {
            Ok(scan_res) => {
                if let Some(cluster) = scan_res.clone_clusters.iter().find(|c| c.id == target_id) {
                    match analyze_cluster_refactoring(&cluster.id.to_string(), &cluster.occurrences)
                    {
                        Ok(suggestion) => {
                            let widget =
                                if get_bool_arg(args, mcp_tools::PARAM_INCLUDE_WIDGET, false) {
                                    let first_file = cluster
                                        .occurrences
                                        .first()
                                        .map(|o| o.file.as_str())
                                        .unwrap_or("cluster_site.rs");
                                    let common_body = suggestion.common_body_lines.join("\n");
                                    Some(crate::apps::generate_diff_split_view_widget(
                                        &format!("Cluster #{} Refactoring Diff", cluster.id),
                                        first_file,
                                        (1, 1),
                                        &suggestion.target_module_hint,
                                        (1, 1),
                                        &common_body,
                                        &common_body,
                                        Some(&suggestion.unified_patch),
                                    ))
                                } else {
                                    None
                                };
                            match project_cluster_refactor_suggestion(&suggestion, &proj_opts) {
                                Ok(projected) => respond_suggestion(id, projected, widget),
                                Err(msg) => {
                                    make_error_response(id, rpc_errors::INVALID_PARAMS, msg)
                                }
                            }
                        }
                        Err(e) => make_error_response(id, rpc_errors::INVALID_PARAMS, e),
                    }
                } else {
                    make_error_response(
                        id,
                        rpc_errors::INVALID_PARAMS,
                        format!("Cluster #{} not found in scan results", target_id),
                    )
                }
            }
            Err(e) => make_error_response(id, rpc_errors::INTERNAL_ERROR, e),
        }
    } else {
        make_error_response(
            id,
            rpc_errors::INVALID_PARAMS,
            "Must specify either 'cluster_id' or 'occurrences' parameter",
        )
    }
}

pub async fn handle_generate_ai_prompt(
    id: Option<serde_json::Value>,
    args: Option<&serde_json::Value>,
) -> JsonRpcResponse {
    let proj_opts = match parse_projection_options(args, DetailLevel::Compact) {
        Ok(v) => v,
        Err(msg) => return make_error_response(id, rpc_errors::INVALID_PARAMS, msg),
    };
    if let Some(args_val) = args {
        let fn_name = args_val
            .get("function_name")
            .or_else(|| args_val.get("custom_function_name"))
            .and_then(|v| v.as_str())
            .unwrap_or(DEFAULT_EXTRACTED_FUNCTION_NAME);
        let target_mod = args_val
            .get("target_module")
            .and_then(|v| v.as_str())
            .unwrap_or(DEFAULT_TARGET_MODULE);
        let inv_body = args_val
            .get("invariant_body")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let mut custom_inst = get_str_arg(args, "custom_instructions").map(|s| s.to_string());
        if let Some(model_target) = args_val
            .get("model_target")
            .or_else(|| args_val.get("model"))
            .and_then(|v| v.as_str())
        {
            let note = format!("Target model: {model_target}");
            custom_inst = Some(match custom_inst {
                Some(prev) => format!("{prev}\n{note}"),
                None => note,
            });
        }
        let params: Vec<String> = args_val
            .get("parameters")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let parsed_occs = resolve_occurrences_from_args(args).await;
        let occurrence_count = parsed_occs.len();
        let occurrences = cddm_core::occurrences_to_ai_context(&parsed_occs);

        let prompt_req = AiRefactorPromptRequest {
            clone_type: CloneType::Renamed,
            similarity: DEFAULT_HEAL_SIMILARITY,
            token_count: DEFAULT_HEAL_TOKEN_COUNT,
            lines_saved_est: occurrences.len() * DEFAULT_HEAL_LINES_SAVED_MULTIPLIER,
            function_name: fn_name.to_string(),
            target_module: target_mod.to_string(),
            occurrences,
            invariant_body: inv_body.to_string(),
            parameters: params,
            context_slices: None,
            custom_instructions: custom_inst,
        };

        let prompt_text = generate_ai_refactor_prompt(&prompt_req);
        let projected = project_ai_prompt(
            &prompt_text,
            fn_name,
            target_mod,
            occurrence_count,
            &proj_opts,
        );
        make_json_payload_response(id, &projected)
    } else {
        make_error_response(
            id,
            rpc_errors::INVALID_PARAMS,
            "Missing arguments for cddm_generate_ai_prompt",
        )
    }
}
