#![forbid(unsafe_code)]

use crate::protocol::mcp_tools;
use cddm_core::{
    CloneLocation, DEFAULT_DIRECTORY, DEFAULT_MIN_TOKENS, ScanConfig, ScanResult, run_scan,
};
use serde_json::json;
use std::sync::{Arc, atomic::AtomicBool};
use tokio::sync::mpsc;

pub fn clone_pair_input_schema() -> serde_json::Value {
    let mut props = match json!({
        mcp_tools::PARAM_FILE_A: {
            "type": "string",
            "description": "File path of fragment A"
        },
        mcp_tools::PARAM_START_LINE_A: {
            "type": "number",
            "description": "1-based start line of fragment A"
        },
        mcp_tools::PARAM_END_LINE_A: {
            "type": "number",
            "description": "1-based end line of fragment A"
        },
        mcp_tools::PARAM_FILE_B: {
            "type": "string",
            "description": "File path of fragment B"
        },
        mcp_tools::PARAM_START_LINE_B: {
            "type": "number",
            "description": "1-based start line of fragment B"
        },
        mcp_tools::PARAM_END_LINE_B: {
            "type": "number",
            "description": "1-based end line of fragment B"
        }
    }) {
        serde_json::Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    super::schema_helpers::add_agent_projection_props(&mut props, "compact", false, false);
    json!({
        "type": "object",
        "properties": props,
        "required": [
            mcp_tools::PARAM_FILE_A,
            mcp_tools::PARAM_START_LINE_A,
            mcp_tools::PARAM_END_LINE_A,
            mcp_tools::PARAM_FILE_B,
            mcp_tools::PARAM_START_LINE_B,
            mcp_tools::PARAM_END_LINE_B
        ]
    })
}

pub fn parse_clone_pair_args(
    args: Option<&serde_json::Value>,
) -> Option<(&str, usize, usize, &str, usize, usize)> {
    let a = args?;
    Some((
        a.get(mcp_tools::PARAM_FILE_A)?.as_str()?,
        a.get(mcp_tools::PARAM_START_LINE_A)?.as_u64()? as usize,
        a.get(mcp_tools::PARAM_END_LINE_A)?.as_u64()? as usize,
        a.get(mcp_tools::PARAM_FILE_B)?.as_str()?,
        a.get(mcp_tools::PARAM_START_LINE_B)?.as_u64()? as usize,
        a.get(mcp_tools::PARAM_END_LINE_B)?.as_u64()? as usize,
    ))
}

pub fn parse_dir_and_tokens(args: Option<&serde_json::Value>) -> (&str, usize) {
    let dir = args
        .and_then(|a| a.get(mcp_tools::PARAM_DIRECTORY))
        .and_then(|d| d.as_str())
        .unwrap_or(DEFAULT_DIRECTORY);
    let min_tokens = args
        .and_then(|a| a.get(mcp_tools::PARAM_MIN_TOKENS))
        .and_then(|t| t.as_u64())
        .unwrap_or(DEFAULT_MIN_TOKENS as u64) as usize;
    (dir, min_tokens)
}

pub fn get_bool_param(args: Option<&serde_json::Value>, key: &str, default: bool) -> bool {
    args.and_then(|a| a.get(key))
        .and_then(|v| v.as_bool())
        .unwrap_or(default)
}

pub fn get_usize_param(args: Option<&serde_json::Value>, key: &str, default: usize) -> usize {
    args.and_then(|a| a.get(key))
        .and_then(|v| v.as_u64())
        .map(|v| v as usize)
        .unwrap_or(default)
}

pub fn get_string_param(args: Option<&serde_json::Value>, key: &str) -> Option<String> {
    args.and_then(|a| a.get(key))
        .and_then(|v| v.as_str())
        .map(String::from)
}

pub fn get_string_array_param(args: Option<&serde_json::Value>, key: &str) -> Option<Vec<String>> {
    args.and_then(|a| a.get(key))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(String::from))
                .collect()
        })
}

pub fn build_scan_config_from_mcp_args(
    args: Option<&serde_json::Value>,
    enable_git_blame: bool,
    default_semantic: bool,
) -> ScanConfig {
    let (dir, min_tokens) = parse_dir_and_tokens(args);
    let defaults = ScanConfig::default();
    let cross_language = get_bool_param(args, "cross_language", default_semantic);
    let detect_type3 = get_bool_param(args, "detect_type3", true);
    let detect_type4 = get_bool_param(args, "detect_type4", default_semantic);
    let threads = args
        .and_then(|a| a.get("threads"))
        .and_then(|v| v.as_u64())
        .map(|v| v as usize);
    let include_ignored = get_bool_param(args, mcp_tools::PARAM_INCLUDE_IGNORED, false);
    let ignore_tests = get_bool_param(args, mcp_tools::PARAM_IGNORE_TESTS, defaults.ignore_tests);
    let ignore_mocks = get_bool_param(args, mcp_tools::PARAM_IGNORE_MOCKS, defaults.ignore_mocks);
    let ignore_generated = get_bool_param(
        args,
        mcp_tools::PARAM_IGNORE_GENERATED,
        defaults.ignore_generated,
    );
    let ignore_signatures = get_bool_param(
        args,
        mcp_tools::PARAM_IGNORE_SIGNATURES,
        defaults.ignore_signatures,
    );
    let languages = get_string_array_param(args, mcp_tools::PARAM_LANGUAGES).unwrap_or_default();
    let ignore_patterns = get_string_array_param(args, mcp_tools::PARAM_IGNORE_PATTERNS)
        .unwrap_or_else(|| defaults.ignore_patterns.clone());
    let rules_path = get_string_param(args, mcp_tools::PARAM_RULES);
    let cddmignore_path = get_string_param(args, mcp_tools::PARAM_CDDMIGNORE);

    ScanConfig {
        directory: dir.to_string(),
        min_tokens,
        languages,
        ignore_patterns,
        enable_git_blame,
        cross_language,
        detect_type3,
        detect_type4,
        threads,
        include_ignored,
        ignore_tests,
        ignore_mocks,
        ignore_generated,
        ignore_signatures,
        rules_path,
        cddmignore_path,
        ..defaults
    }
}

pub async fn run_scan_from_mcp_args(
    args: Option<&serde_json::Value>,
    enable_git_blame: bool,
) -> Result<ScanResult, String> {
    let config = build_scan_config_from_mcp_args(args, enable_git_blame, true);

    let (tx, _rx) = mpsc::channel(100);
    let cancel_flag = Arc::new(AtomicBool::new(false));

    run_scan(config, tx, cancel_flag).await
}

pub fn get_str_arg<'a>(args: Option<&'a serde_json::Value>, key: &str) -> Option<&'a str> {
    args.and_then(|a| a.get(key)).and_then(|v| v.as_str())
}

pub fn get_bool_arg(args: Option<&serde_json::Value>, key: &str, default: bool) -> bool {
    args.and_then(|a| a.get(key))
        .and_then(|v| v.as_bool())
        .unwrap_or(default)
}

pub fn get_usize_arg(args: Option<&serde_json::Value>, key: &str) -> Option<usize> {
    args.and_then(|a| a.get(key))
        .and_then(|v| v.as_u64())
        .map(|v| v as usize)
}

pub fn make_json_payload_response<T: serde::Serialize>(
    id: Option<serde_json::Value>,
    payload: &T,
) -> crate::protocol::JsonRpcResponse {
    let text = serde_json::to_string(payload).unwrap_or_default();
    crate::protocol::make_text_response(id, text)
}

/// Checks if an MCP tool invocation requested a compact / summary_only response
/// to conserve AI agent context tokens.
pub fn is_summary_requested(args: Option<&serde_json::Value>) -> bool {
    let summary_only = args
        .and_then(|a| a.get(mcp_tools::PARAM_SUMMARY_ONLY))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let detail = args
        .and_then(|a| {
            a.get(mcp_tools::PARAM_DETAIL)
                .or_else(|| a.get(mcp_tools::PARAM_DETAIL_LEVEL))
        })
        .and_then(|v| v.as_str())
        .map(|s| s.to_lowercase());

    summary_only || detail.as_deref() == Some("compact") || detail.as_deref() == Some("summary")
}

/// Parses agent-first projection, byte-budget, and pinpoint filter parameters from MCP tool args.
pub fn parse_projection_options(
    args: Option<&serde_json::Value>,
    default_detail: cddm_core::DetailLevel,
) -> Result<cddm_core::ProjectionOptions, String> {
    let detail_raw = args
        .and_then(|a| {
            a.get(mcp_tools::PARAM_DETAIL)
                .or_else(|| a.get(mcp_tools::PARAM_DETAIL_LEVEL))
        })
        .and_then(|v| v.as_str());
    let summary_only = get_bool_arg(args, mcp_tools::PARAM_SUMMARY_ONLY, false);

    let detail = if let Some(raw) = detail_raw {
        cddm_core::DetailLevel::parse_str(raw)?
    } else if summary_only {
        cddm_core::DetailLevel::Compact
    } else {
        default_detail
    };

    let top_k = args
        .and_then(|a| a.get(mcp_tools::PARAM_TOP_K).or_else(|| a.get("top")))
        .and_then(|v| v.as_u64())
        .map(|v| v as usize);
    let fields = get_string_array_param(args, mcp_tools::PARAM_FIELDS);
    let max_bytes = args
        .and_then(|a| a.get(mcp_tools::PARAM_MAX_BYTES))
        .and_then(|v| v.as_u64())
        .map(|v| v as usize);
    let file_glob = get_string_param(args, mcp_tools::PARAM_FILE_GLOB);
    let rule_id = get_string_param(args, mcp_tools::PARAM_RULE_ID);
    let min_severity = match get_str_arg(args, mcp_tools::PARAM_MIN_SEVERITY) {
        Some(raw) => Some(cddm_core::parse_policy_severity(raw)?),
        None => None,
    };
    let cluster_id = get_usize_arg(args, mcp_tools::PARAM_CLUSTER_ID);

    Ok(cddm_core::ProjectionOptions {
        detail,
        top_k,
        fields,
        filter: cddm_core::ProjectionFilter {
            file_glob,
            rule_id,
            min_severity,
            cluster_id,
        },
        max_bytes,
    })
}

pub fn parse_occurrences_locations(args_val: &serde_json::Value) -> Vec<CloneLocation> {
    args_val
        .get("occurrences")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .map(|item| {
                    let path = item
                        .get("file")
                        .or_else(|| item.get("path"))
                        .and_then(|p| p.as_str())
                        .unwrap_or("")
                        .to_string();
                    let s_line =
                        item.get("start_line").and_then(|l| l.as_u64()).unwrap_or(1) as usize;
                    let e_line = item
                        .get("end_line")
                        .and_then(|l| l.as_u64())
                        .unwrap_or(s_line as u64) as usize;
                    CloneLocation {
                        file: path,
                        start_line: s_line,
                        end_line: e_line,
                        author: None,
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

pub async fn resolve_occurrences_from_args(args: Option<&serde_json::Value>) -> Vec<CloneLocation> {
    if let Some(args_val) = args {
        let explicit = parse_occurrences_locations(args_val);
        if !explicit.is_empty() {
            return explicit;
        }

        let cluster_id = args_val
            .get("cluster_id")
            .and_then(|v| v.as_u64())
            .map(|c| c as usize);
        let pair_id = args_val
            .get("pair_id")
            .and_then(|v| v.as_u64())
            .map(|p| p as usize);

        if (cluster_id.is_some() || pair_id.is_some())
            && let Ok(scan_res) = run_scan_from_mcp_args(args, false).await
        {
            if let Some(cid) = cluster_id
                && let Some(cluster) = scan_res.clone_clusters.iter().find(|c| c.id == cid)
            {
                return cluster.occurrences.clone();
            }
            if let Some(pid) = pair_id
                && pid > 0
                && pid <= scan_res.clone_pairs.len()
            {
                let pair = &scan_res.clone_pairs[pid - 1];
                return vec![
                    CloneLocation {
                        file: pair.file_a.clone(),
                        start_line: pair.start_line_a,
                        end_line: pair.end_line_a,
                        author: None,
                    },
                    CloneLocation {
                        file: pair.file_b.clone(),
                        start_line: pair.start_line_b,
                        end_line: pair.end_line_b,
                        author: None,
                    },
                ];
            }
        }
    }
    Vec::new()
}
