#![forbid(unsafe_code)]

use crate::protocol::mcp_tools;
use cddm_core::DEFAULT_MIN_TOKENS;
use serde_json::json;

pub fn tool_def(
    name: &str,
    description: &str,
    input_schema: serde_json::Value,
) -> serde_json::Value {
    let category = if name.contains("scan")
        || name.contains("diff")
        || name.contains("timeline")
        || name.contains("overlap")
        || name.contains("coverage")
        || name.contains("dead_clones")
        || name.contains("dead_code")
        || name.contains("graph")
    {
        "detection"
    } else if name.contains("refactor") || name.contains("extract") || name.contains("heal") {
        "refactoring"
    } else if name.contains("polic") || name.contains("suppression") || name.contains("sarif") {
        "governance"
    } else {
        "synchronization"
    };

    let is_destructive = name.contains("apply")
        || name.contains("heal")
        || name.contains("import")
        || (name.contains("extract") && !name.contains("suggest"));

    let is_read_only = !is_destructive
        && (name.contains("scan")
            || name.contains("get_")
            || name.contains("check_")
            || name.contains("detect_")
            || name.contains("export_")
            || name.contains("correlate_")
            || name.contains("compare_"));

    let is_idempotent = is_read_only
        || name.contains("suggest")
        || name.contains("generate")
        || name.contains("verify");

    let is_open_world = name.contains("heal") || name.contains("prompt");

    let (ttl_ms, cache_scope) = if is_destructive {
        (0, "none")
    } else if is_read_only {
        (30000, "workspace")
    } else {
        (10000, "workspace")
    };

    let annotations = json!({
        "readOnly": is_read_only,
        "consequential": is_destructive,
        "idempotent": is_idempotent,
        "readOnlyHint": is_read_only,
        "destructiveHint": is_destructive,
        "idempotentHint": is_idempotent,
        "openWorldHint": is_open_world,
        "ttlMs": ttl_ms,
        "cacheScope": cache_scope
    });

    json!({
        "name": name,
        "description": description,
        "inputSchema": input_schema,
        "x-cddm-category": category,
        "annotations": annotations
    })
}

pub fn add_agent_projection_props(
    props: &mut serde_json::Map<String, serde_json::Value>,
    default_detail: &str,
    include_policy_filters: bool,
    include_cluster_filter: bool,
) {
    props.insert(
        mcp_tools::PARAM_DETAIL.to_string(),
        json!({
            "type": "string",
            "enum": ["compact", "standard", "full"],
            "description": format!(
                "Response detail level (default: '{default_detail}'). 'compact' returns aggregate telemetry + top_k items bounded by max_bytes; opt into 'full' only when drilling down."
            )
        }),
    );
    props.insert(
        mcp_tools::PARAM_DETAIL_LEVEL.to_string(),
        json!({
            "type": "string",
            "enum": ["summary", "compact", "standard", "full"],
            "description": "Legacy alias for 'detail'"
        }),
    );
    props.insert(
        mcp_tools::PARAM_SUMMARY_ONLY.to_string(),
        json!({
            "type": "boolean",
            "description": "Legacy boolean alias for detail='compact'"
        }),
    );
    props.insert(
        mcp_tools::PARAM_TOP_K.to_string(),
        json!({
            "type": "integer",
            "description": "Maximum number of top items/clusters/violations returned (default: 5 in compact, 20 in standard)"
        }),
    );
    props.insert(
        mcp_tools::PARAM_FIELDS.to_string(),
        json!({
            "type": "array",
            "items": { "type": "string" },
            "description": "Optional field allowlist to project (always preserves fail-closed _meta totals)"
        }),
    );
    props.insert(
        mcp_tools::PARAM_MAX_BYTES.to_string(),
        json!({
            "type": "integer",
            "description": "Maximum serialized JSON payload bytes (default: 16384 in compact/standard, 0 = unlimited)"
        }),
    );
    props.insert(
        mcp_tools::PARAM_FILE_GLOB.to_string(),
        json!({
            "type": "string",
            "description": "Pinpoint filter matching file path glob or substring (e.g. 'crates/cddm-core/**/*.rs')"
        }),
    );
    if include_policy_filters {
        props.insert(
            mcp_tools::PARAM_RULE_ID.to_string(),
            json!({
                "type": "string",
                "description": "Pinpoint filter matching policy rule name or rule type"
            }),
        );
        props.insert(
            mcp_tools::PARAM_MIN_SEVERITY.to_string(),
            json!({
                "type": "string",
                "enum": ["error", "warning", "info"],
                "description": "Pinpoint filter requiring minimum policy severity"
            }),
        );
    }
    if include_cluster_filter {
        props.insert(
            mcp_tools::PARAM_CLUSTER_ID.to_string(),
            json!({
                "type": "integer",
                "description": "Pinpoint filter for a specific 1-based cluster ID"
            }),
        );
    }
}

pub fn obj_schema(props: serde_json::Value, required: &[&str]) -> serde_json::Value {
    if required.is_empty() {
        json!({ "type": "object", "properties": props })
    } else {
        json!({ "type": "object", "properties": props, "required": required })
    }
}

pub fn obj_schema_with_projection(
    props: serde_json::Value,
    required: &[&str],
    default_detail: &str,
    include_policy_filters: bool,
    include_cluster_filter: bool,
) -> serde_json::Value {
    let mut map = match props {
        serde_json::Value::Object(m) => m,
        _ => serde_json::Map::new(),
    };
    add_agent_projection_props(
        &mut map,
        default_detail,
        include_policy_filters,
        include_cluster_filter,
    );
    obj_schema(serde_json::Value::Object(map), required)
}

pub fn dir_and_tokens_schema() -> serde_json::Value {
    let mut props = match json!({
        mcp_tools::PARAM_DIRECTORY: { "type": "string", "description": "Target directory path (default: current directory)" },
        mcp_tools::PARAM_MIN_TOKENS: { "type": "number", "description": format!("Minimum token threshold (default: {})", DEFAULT_MIN_TOKENS) },
        "include_ignored": { "type": "boolean", "description": "Include files and directories ignored by .gitignore (default: false)" }
    }) {
        serde_json::Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    add_agent_projection_props(&mut props, "compact", true, true);
    obj_schema(serde_json::Value::Object(props), &[])
}

pub fn occurrences_item_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "properties": {
            "file": { "type": "string" },
            "start_line": { "type": "integer" },
            "end_line": { "type": "integer" }
        },
        "required": ["file", "start_line", "end_line"]
    })
}

pub fn coverage_schema(include_extra: bool) -> serde_json::Value {
    let mut props = serde_json::Map::new();
    props.insert(
        "report_path".to_string(),
        json!({ "type": "string", "description": "Path to coverage tracefile (e.g. lcov.info, coverage.xml)" }),
    );
    props.insert(
        "report_content".to_string(),
        json!({ "type": "string", "description": "Raw coverage report file content" }),
    );
    props.insert(
        "directory".to_string(),
        json!({ "type": "string", "description": "Target workspace directory path (default: .)" }),
    );
    props.insert(
        "min_tokens".to_string(),
        json!({ "type": "number", "description": "Minimum token threshold (default: 50)" }),
    );
    props.insert(
        "dead_code_only".to_string(),
        json!({ "type": "boolean", "description": "Filter for dead code duplicates with 0 runtime executions" }),
    );
    props.insert(
        "min_hits".to_string(),
        json!({ "type": "number", "description": "Minimum combined runtime execution hits" }),
    );
    if include_extra {
        props.insert(
            "format".to_string(),
            json!({ "type": "string", "description": "Coverage format: lcov, cobertura, istanbul, auto (default: auto)" }),
        );
    }
    add_agent_projection_props(&mut props, "compact", false, false);
    json!({
        "type": "object",
        "properties": props
    })
}

pub fn dead_code_schema() -> serde_json::Value {
    let mut props = match json!({
        "directory": { "type": "string", "description": "Target workspace directory path (default: .)" },
        "min_tokens": { "type": "number", "description": "Minimum token threshold (default: 30)" },
        "static_only": { "type": "boolean", "description": "Restrict analysis to static AST & symbols only (default: false)" },
        "report_path": { "type": "string", "description": "Path to optional coverage report file (e.g. lcov.info)" },
        "report_content": { "type": "string", "description": "Optional raw coverage report string content" },
        mcp_tools::PARAM_IGNORE_PATTERNS: { "type": "array", "items": { "type": "string" }, "description": "Optional glob patterns to ignore (e.g. ['backup/**'])" },
        mcp_tools::PARAM_CDDMIGNORE: { "type": "string", "description": "Optional custom path to .cddmignore suppression file" },
        "include_ignored": { "type": "boolean", "description": "Include files and directories ignored by .gitignore (default: false)" },
        mcp_tools::PARAM_FAIL_ON_FINDINGS: { "type": "boolean", "description": "Evaluate dead-code gate with max_items = 0 when true" },
        mcp_tools::PARAM_MAX_ITEMS: { "type": "integer", "description": "Maximum allowed dead code findings before gate failure" }
    }) {
        serde_json::Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    add_agent_projection_props(&mut props, "compact", true, false);
    obj_schema(serde_json::Value::Object(props), &[])
}

pub fn dead_clone_prune_schema() -> serde_json::Value {
    obj_schema_with_projection(
        json!({
            "directory": { "type": "string", "description": "Target workspace directory path (default: .)" },
            "min_tokens": { "type": "number", "description": "Minimum token threshold (default: 30)" },
            "dry_run": { "type": "boolean", "description": "Preview without writing changes to disk (default: false)" },
            "safe_only": { "type": "boolean", "description": "Enforce strict closed-loop safety threshold (default: true)" },
            "threshold": { "type": "number", "description": "Confidence threshold from 0.0 to 1.0 (default: 0.90)" },
            "item_ids": { "type": "array", "items": { "type": "number" }, "description": "Optional list of specific dead code item IDs to prune" }
        }),
        &[],
        "compact",
        true,
        false,
    )
}
