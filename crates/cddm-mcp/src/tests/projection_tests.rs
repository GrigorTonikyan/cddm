#![forbid(unsafe_code)]

use super::make_test_req;
use crate::protocol::{mcp_methods, mcp_tools, rpc_errors};
use crate::server::handle_mcp_request;
use serde_json::{Value, json};

async fn call_tool_text(id: u64, name: &str, arguments: Value) -> (String, Value) {
    let resp = handle_mcp_request(make_test_req(
        id,
        mcp_methods::TOOLS_CALL,
        Some(json!({ "name": name, "arguments": arguments })),
    ))
    .await
    .expect("expected response");
    assert!(resp.error.is_none(), "tool {name} error: {:?}", resp.error);
    let text = resp.result.unwrap()["content"][0]["text"]
        .as_str()
        .expect("text content")
        .to_string();
    let parsed: Value = serde_json::from_str(&text).expect("valid JSON");
    (text, parsed)
}

fn assert_compact_meta(text: &str, parsed: &Value, expected_max_bytes: usize) {
    assert!(
        !text.contains("\n  "),
        "expected compact JSON without pretty indentation"
    );
    let meta = &parsed["_meta"];
    assert!(meta.is_object(), "expected _meta object in {parsed}");
    assert_eq!(meta["detail"], "compact");
    assert_eq!(meta["max_bytes"], expected_max_bytes);
    assert_eq!(meta["returned_bytes"], text.len());
    if expected_max_bytes > 0 {
        assert!(
            text.len() <= expected_max_bytes,
            "payload {} bytes exceeded max_bytes {expected_max_bytes}",
            text.len()
        );
    }
}

#[tokio::test]
async fn test_semantic_and_neural_tools_compact_projection() {
    let (t1, v1) = call_tool_text(
        1,
        mcp_tools::GET_SEMANTIC_GRAPH,
        json!({ "code": "fn f(x: i32) -> i32 { if x > 0 { x } else { 0 } }", "language": "Rust" }),
    )
    .await;
    assert_compact_meta(&t1, &v1, 16384);

    let (t2, v2) = call_tool_text(
        2,
        mcp_tools::COMPARE_SEMANTIC_GRAPHS,
        json!({
            "code_a": "fn a(x: i32) -> i32 { x + 1 }",
            "code_b": "fn b(y: i32) -> i32 { y + 1 }",
            "language_a": "Rust",
            "language_b": "Rust"
        }),
    )
    .await;
    assert_compact_meta(&t2, &v2, 16384);

    let (t3, v3) = call_tool_text(
        3,
        mcp_tools::SCAN_CROSS_LANGUAGE,
        json!({ "directory": "../cddm-lsp", "threshold": 0.75 }),
    )
    .await;
    assert_compact_meta(&t3, &v3, 16384);

    let (t4, v4) = call_tool_text(
        4,
        mcp_tools::SEMANTIC_NEURAL_SCAN,
        json!({
            "code_a": "fn a() { let x = 1; }",
            "code_b": "fn b() { let y = 1; }",
            "language_a": "rs",
            "language_b": "rs"
        }),
    )
    .await;
    assert_compact_meta(&t4, &v4, 16384);
}

#[tokio::test]
async fn test_scan_hub_overlap_and_dead_code_tools_compact_projection() {
    let (t1, v1) = call_tool_text(
        10,
        mcp_tools::SCAN_MONOREPO,
        json!({ "directory": ".", "min_tokens": 50 }),
    )
    .await;
    assert_compact_meta(&t1, &v1, 16384);

    let (t2, v2) = call_tool_text(
        11,
        mcp_tools::DIFF_MATRIX,
        json!({ "branches": ["HEAD", "HEAD"], "directory": ".", "min_tokens": 50 }),
    )
    .await;
    assert_compact_meta(&t2, &v2, 16384);

    let (t3, v3) = call_tool_text(
        12,
        mcp_tools::GET_TIMELINE,
        json!({ "directory": ".", "max_samples": 3, "min_tokens": 50 }),
    )
    .await;
    assert_compact_meta(&t3, &v3, 16384);

    let (t4, v4) = call_tool_text(
        13,
        mcp_tools::EXPORT_SARIF,
        json!({ "directory": "../cddm-lsp", "min_tokens": 50, "max_bytes": 2048 }),
    )
    .await;
    assert_compact_meta(&t4, &v4, 2048);

    let (t5, v5) = call_tool_text(
        14,
        mcp_tools::SCAN_HUB,
        json!({ "repositories": ["."], "min_tokens": 50 }),
    )
    .await;
    assert_compact_meta(&t5, &v5, 16384);

    let (t6, v6) = call_tool_text(
        15,
        mcp_tools::EXTRACT_HUB_PACKAGE,
        json!({ "cluster_id": 1, "package_name": "@org/shared-proj", "dry_run": true }),
    )
    .await;
    assert_compact_meta(&t6, &v6, 16384);

    let (t7, v7) = call_tool_text(
        16,
        mcp_tools::SYNC_HUB,
        json!({ "repo_name": "proj-test", "dry_run": true }),
    )
    .await;
    assert_compact_meta(&t7, &v7, 16384);

    let (t8, v8) = call_tool_text(
        17,
        mcp_tools::DETECT_OVERLAP,
        json!({ "directory": ".", "threshold": 0.3 }),
    )
    .await;
    assert_compact_meta(&t8, &v8, 16384);

    let (t9, v9) = call_tool_text(
        18,
        mcp_tools::TRACE_REACHABILITY,
        json!({ "directory": "../cddm-lsp", "min_tokens": 50 }),
    )
    .await;
    assert_compact_meta(&t9, &v9, 16384);

    let (t10, v10) = call_tool_text(
        19,
        mcp_tools::PRUNE_DEAD_CLONES,
        json!({ "directory": "../cddm-lsp", "dry_run": true }),
    )
    .await;
    assert_compact_meta(&t10, &v10, 16384);
}

#[tokio::test]
async fn test_clone_pair_refactor_and_prompt_tools_compact_and_budget() {
    let (t1, v1) = call_tool_text(
        20,
        mcp_tools::GET_CLONE_PAIR,
        json!({
            "file_a": "../cddm-core/src/extract/mod.rs",
            "start_line_a": 1,
            "end_line_a": 60,
            "file_b": "../cddm-core/src/refactor/ast.rs",
            "start_line_b": 1,
            "end_line_b": 60,
            "max_bytes": 1024
        }),
    )
    .await;
    assert_compact_meta(&t1, &v1, 1024);
    assert_eq!(v1["_meta"]["truncated"], true);

    let (t2, v2) = call_tool_text(
        21,
        mcp_tools::SUGGEST_REFACTOR,
        json!({
            "file_a": "../cddm-cli/src/commands/diff.rs",
            "start_line_a": 33,
            "end_line_a": 66,
            "file_b": "../cddm-cli/src/commands/scan.rs",
            "start_line_b": 43,
            "end_line_b": 76,
            "max_bytes": 1024
        }),
    )
    .await;
    assert_compact_meta(&t2, &v2, 1024);

    let (t3, v3) = call_tool_text(
        22,
        mcp_tools::SUGGEST_CLUSTER_REFACTOR,
        json!({
            "occurrences": [
                { "file": "../cddm-cli/src/tui/views/extract.rs", "start_line": 1, "end_line": 14 },
                { "file": "../cddm-cli/src/tui/views/refactor.rs", "start_line": 1, "end_line": 14 }
            ],
            "max_bytes": 1024
        }),
    )
    .await;
    assert_compact_meta(&t3, &v3, 1024);

    let (t4, v4) = call_tool_text(
        23,
        mcp_tools::GENERATE_AI_PROMPT,
        json!({
            "function_name": "compute_total",
            "target_module": "src/calc.rs",
            "invariant_body": "let x = a + b;".repeat(120),
            "max_bytes": 768
        }),
    )
    .await;
    assert_compact_meta(&t4, &v4, 768);
    assert_eq!(v4["_meta"]["truncated"], true);

    // Invalid detail level rejected cleanly.
    let err_resp = handle_mcp_request(make_test_req(
        24,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::DETECT_OVERLAP,
            "arguments": { "detail": "ultra_invalid" }
        })),
    ))
    .await
    .expect("expected response");
    assert_eq!(err_resp.error.unwrap()["code"], rpc_errors::INVALID_PARAMS);

    // Fields allowlist preserves _meta.
    let (_t5, v5) = call_tool_text(
        25,
        mcp_tools::COMPARE_SEMANTIC_GRAPHS,
        json!({
            "code_a": "fn a(x: i32) -> i32 { x + 1 }",
            "code_b": "fn b(y: i32) -> i32 { y + 1 }",
            "fields": ["similarity", "is_semantic_clone"]
        }),
    )
    .await;
    assert!(v5.get("similarity").is_some());
    assert!(v5.get("wl_hash_a").is_none());
    assert!(v5.get("_meta").is_some());
}
