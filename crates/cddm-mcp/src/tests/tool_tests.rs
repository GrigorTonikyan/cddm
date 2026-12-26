#![forbid(unsafe_code)]

use super::make_test_req;
use crate::protocol::{mcp_methods, mcp_tools};
use crate::server::handle_mcp_request;
use serde_json::json;

#[tokio::test]
async fn test_mcp_generate_ai_prompt_tool() {
    let resp = handle_mcp_request(make_test_req(
        16,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::GENERATE_AI_PROMPT,
            "arguments": {
                "function_name": "compute_total",
                "target_module": "src/calc.rs",
                "occurrences": [
                    { "path": "src/a.rs", "start_line": 1, "end_line": 5, "snippet": "let x = a + b;" }
                ],
                "invariant_body": "let x = a + b;",
                "parameters": ["a", "b"]
            }
        })),
    ))
    .await
    .expect("Expected response");

    assert!(resp.error.is_none());
    let content = resp.result.unwrap()["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(content.contains("compute_total"));
    assert!(content.contains("src/calc.rs"));
}

#[tokio::test]
async fn test_mcp_diff_scan_missing_params() {
    let resp = handle_mcp_request(make_test_req(
        15,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::DIFF_SCAN,
            "arguments": {}
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp.error.is_some());
}

#[tokio::test]
async fn test_mcp_check_suppression_tool() {
    let resp = handle_mcp_request(make_test_req(
        35,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::CHECK_SUPPRESSION,
            "arguments": { "path": "test_file.rs" }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp.error.is_none());
}

#[tokio::test]
async fn test_mcp_get_timeline_tool() {
    let resp = handle_mcp_request(make_test_req(
        24,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::GET_TIMELINE,
            "arguments": { "max_samples": 3, "min_tokens": 50 }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp.error.is_none());
}

#[tokio::test]
async fn test_mcp_cluster_refactor_explicit_occurrences() {
    use std::io::Write;
    let mut file_a = tempfile::NamedTempFile::new().unwrap();
    let mut file_b = tempfile::NamedTempFile::new().unwrap();
    let mut file_c = tempfile::NamedTempFile::new().unwrap();

    writeln!(file_a, "fn a() {{\n    let x = 1;\n    let y = 2;\n}}").unwrap();
    writeln!(file_b, "fn b() {{\n    let x = 1;\n    let y = 2;\n}}").unwrap();
    writeln!(file_c, "fn c() {{\n    let x = 1;\n    let y = 2;\n}}").unwrap();

    let resp = handle_mcp_request(make_test_req(
        30,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::SUGGEST_CLUSTER_REFACTOR,
            "arguments": {
                "occurrences": [
                    { "file": file_a.path().to_str().unwrap(), "start_line": 2, "end_line": 3 },
                    { "file": file_b.path().to_str().unwrap(), "start_line": 2, "end_line": 3 },
                    { "file": file_c.path().to_str().unwrap(), "start_line": 2, "end_line": 3 }
                ]
            }
        })),
    ))
    .await
    .expect("Expected response");

    assert!(resp.error.is_none());
}

#[tokio::test]
async fn test_mcp_ast_refactor_tool() {
    use std::io::Write;
    let mut file_a = tempfile::NamedTempFile::with_suffix(".rs").unwrap();
    let mut file_b = tempfile::NamedTempFile::with_suffix(".rs").unwrap();
    writeln!(file_a, "fn a() {{\n    let x = 1;\n    let y = 2;\n}}").unwrap();
    writeln!(file_b, "fn b() {{\n    let x = 1;\n    let y = 2;\n}}").unwrap();

    let resp = handle_mcp_request(make_test_req(
        50,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::AST_REFACTOR,
            "arguments": {
                "custom_function_name": "mcp_ast_helper",
                "occurrences": [
                    { "path": file_a.path().to_str().unwrap(), "start_line": 2, "end_line": 3 },
                    { "path": file_b.path().to_str().unwrap(), "start_line": 2, "end_line": 3 }
                ]
            }
        })),
    ))
    .await
    .expect("Expected response");

    assert!(resp.error.is_none());
}

#[tokio::test]
async fn test_mcp_verify_refactor_tool() {
    let resp = handle_mcp_request(make_test_req(
        51,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::VERIFY_REFACTOR,
            "arguments": { "directory": ".", "test_command": "cargo --version" }
        })),
    ))
    .await
    .expect("Expected response");

    assert!(resp.error.is_none());
}

#[tokio::test]
async fn test_mcp_semantic_graph_tools() {
    let resp = handle_mcp_request(make_test_req(
        70,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::GET_SEMANTIC_GRAPH,
            "arguments": {
                "code": "fn test() { let a = 1; if a > 0 { let b = 2; } }",
                "language": "Rust"
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp.error.is_none());

    let resp_comp = handle_mcp_request(make_test_req(
        71,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::COMPARE_SEMANTIC_GRAPHS,
            "arguments": {
                "code_a": "pub fn calc(a: i32) -> i32 { let mut x = a; if x > 0 { x += 1; } return x; }",
                "code_b": "export function calc(b: number): number { let x = b; if (x > 0) { x += 1; } return x; }",
                "language_a": "Rust",
                "language_b": "TypeScript"
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp_comp.error.is_none());

    let resp_scan = handle_mcp_request(make_test_req(
        72,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::SCAN_CROSS_LANGUAGE,
            "arguments": {
                "directory": ".",
                "threshold": 0.70
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp_scan.error.is_none());
}

#[tokio::test]
async fn test_mcp_extract_shared_module_tool() {
    let resp = handle_mcp_request(make_test_req(
        73,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::EXTRACT_SHARED_MODULE,
            "arguments": {
                "directory": ".",
                "target": "crates/test_shared",
                "fn_name": "helper_test",
                "dry_run": true
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp.error.is_none());
}

#[tokio::test]
async fn test_mcp_detect_overlap_tool() {
    let resp = handle_mcp_request(make_test_req(
        74,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::DETECT_OVERLAP,
            "arguments": {
                "directory": ".",
                "threshold": 0.1
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp.error.is_none());
}

#[tokio::test]
async fn test_mcp_hub_tools() {
    let resp_scan = handle_mcp_request(make_test_req(
        75,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::SCAN_HUB,
            "arguments": {
                "repositories": ["."],
                "min_tokens": 50
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp_scan.error.is_none());

    let resp_extract = handle_mcp_request(make_test_req(
        76,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::EXTRACT_HUB_PACKAGE,
            "arguments": {
                "cluster_id": 1,
                "package_name": "@org/shared-test",
                "dry_run": true
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp_extract.error.is_none());
}

#[tokio::test]
async fn test_mcp_coverage_tools() {
    let lcov_content = "SF:src/auth.ts\nDA:10,5\nDA:11,5\nend_of_record\n";
    let resp_cov = handle_mcp_request(make_test_req(
        77,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::CORRELATE_COVERAGE,
            "arguments": {
                "report_content": lcov_content,
                "format": "lcov",
                "directory": "."
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp_cov.error.is_none());

    let resp_dead = handle_mcp_request(make_test_req(
        78,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::DETECT_DEAD_CLONES,
            "arguments": {
                "report_content": lcov_content,
                "directory": "."
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp_dead.error.is_none());
}

#[tokio::test]
async fn test_mcp_semantic_neural_scan_tool() {
    let resp = handle_mcp_request(make_test_req(
        79,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::SEMANTIC_NEURAL_SCAN,
            "arguments": {
                "directory": ".",
                "threshold": 0.85
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp.error.is_none());

    let resp_pair = handle_mcp_request(make_test_req(
        80,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::SEMANTIC_NEURAL_SCAN,
            "arguments": {
                "code_a": "fn compute_a() { let x = 1; }",
                "language_a": "rs",
                "code_b": "def compute_a():\n    x = 1",
                "language_b": "py",
                "threshold": 0.70
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp_pair.error.is_none());
}

#[tokio::test]
async fn test_mcp_trace_reachability_tool() {
    let resp = handle_mcp_request(make_test_req(
        81,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::TRACE_REACHABILITY,
            "arguments": {
                "directory": ".",
                "min_tokens": 50
            }
        })),
    ))
    .await
    .expect("Expected response");
    assert!(resp.error.is_none());
}

#[tokio::test]
async fn test_mcp_ignore_signatures_default_and_override() {
    let dir = tempfile::tempdir().unwrap();
    let domain_dir = dir.path().join("src/forge_client/domain");
    let mcp_dir = dir.path().join("src/forge_client/mcp");
    std::fs::create_dir_all(&domain_dir).unwrap();
    std::fs::create_dir_all(&mcp_dir).unwrap();

    std::fs::write(
        domain_dir.join("errors.py"),
        r#"class VcsDomainError(Exception):
    def __init__(
        self,
        message: str,
        code: str | None = None,
        status_code: int | None = None,
        provider: str | None = None,
        owner: str | None = None,
        repo: str | None = None,
        details: dict | None = None,
    ) -> None:
        super().__init__(message)
"#,
    )
    .unwrap();
    std::fs::write(
        mcp_dir.join("issues.py"),
        r#"def suggest_enhancement(
    title: str,
    body: str | None = None,
    code: str | None = None,
    status_code: int | None = None,
    provider: str | None = None,
    owner: str | None = None,
    repo: str | None = None,
    details: dict | None = None,
) -> dict:
    return {"title": title}
"#,
    )
    .unwrap();
    std::fs::write(
        dir.path().join(".cddmrules.toml"),
        "[[zero_duplication]]\nname = \"domain-errors-zero-duplication\"\npattern = \"src/forge_client/domain/**\"\nseverity = \"error\"\n",
    )
    .unwrap();

    let dir_str = dir.path().to_string_lossy().to_string();

    // Default scan_codebase (ignore_signatures=true) should report 0 clones
    let resp_default = handle_mcp_request(make_test_req(
        82,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::SCAN_CODEBASE,
            "arguments": {
                "directory": dir_str,
                "min_tokens": 30,
                "ignore_tests": false,
                "ignore_mocks": false
            }
        })),
    ))
    .await
    .expect("Expected scan response");
    assert!(resp_default.error.is_none());
    let text = resp_default.result.unwrap()["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["total_clones"].as_u64().unwrap(), 0);

    // cddm_check_policies with ignore_signatures=false should report the violation
    let resp_off = handle_mcp_request(make_test_req(
        83,
        mcp_methods::TOOLS_CALL,
        Some(json!({
            "name": mcp_tools::CHECK_POLICIES,
            "arguments": {
                "directory": dir_str,
                "min_tokens": 30,
                "ignore_tests": false,
                "ignore_mocks": false,
                "ignore_signatures": false
            }
        })),
    ))
    .await
    .expect("Expected policy response");
    assert!(resp_off.error.is_none());
    let off_text = resp_off.result.unwrap()["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    let off_parsed: serde_json::Value = serde_json::from_str(&off_text).unwrap();
    assert!(off_parsed["total_violations"].as_u64().unwrap() >= 1);
}
