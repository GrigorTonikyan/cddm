#![forbid(unsafe_code)]

use super::schema_helpers::*;
use crate::protocol::mcp_tools;
use cddm_core::DEFAULT_MIN_TOKENS;
use serde_json::json;

/// Returns extended MCP tool definitions (monorepo, semantic, hub, coverage, dead-code, matrix).
pub fn get_extended_tool_definitions() -> Vec<serde_json::Value> {
    vec![
        tool_def(
            mcp_tools::SCAN_MONOREPO,
            "Discover all workspaces and packages across Cargo, npm/pnpm/yarn, and Python Poetry \
             monorepos and analyze cross-package duplicates. Defaults to detail='compact' \
             (max_bytes=16384).",
            dir_and_tokens_schema(),
        ),
        tool_def(
            mcp_tools::GET_SEMANTIC_GRAPH,
            "Extract Control Flow Graph (CFG) and Program Dependence Graph (PDG) from source code \
             for AST semantic analysis. Defaults to detail='compact' (max_bytes=16384).",
            obj_schema_with_projection(
                json!({
                    "file_path": { "type": "string", "description": "File path of source code (alias: file)" },
                    "file": { "type": "string", "description": "Alias for file_path" },
                    "code_content": { "type": "string", "description": "Source code snippet (alias: code)" },
                    "code": { "type": "string", "description": "Alias for code_content" },
                    "language": { "type": "string", "description": "Programming language (e.g. rust, typescript, python)" }
                }),
                &[],
                "compact",
                true,
                false,
            ),
        ),
        tool_def(
            mcp_tools::COMPARE_SEMANTIC_GRAPHS,
            "Compare two code snippets or files using semantic CFG/PDG graph isomorphism and \
             Weisfeiler-Lehman graph kernels. Defaults to detail='compact' (max_bytes=16384).",
            obj_schema_with_projection(
                json!({
                    "code_a": { "type": "string", "description": "First code snippet" },
                    "language_a": { "type": "string", "description": "Language of first code snippet" },
                    "code_b": { "type": "string", "description": "Second code snippet" },
                    "language_b": { "type": "string", "description": "Language of second code snippet" }
                }),
                &["code_a", "code_b"],
                "compact",
                false,
                false,
            ),
        ),
        tool_def(
            mcp_tools::SCAN_CROSS_LANGUAGE,
            "Scan workspace for cross-language semantic clones across Rust, TypeScript, Python, \
             and Go using CFG WL graph kernels. Defaults to detail='compact' (max_bytes=16384).",
            obj_schema_with_projection(
                json!({
                    mcp_tools::PARAM_DIRECTORY: { "type": "string", "description": "Target workspace directory path (default: .)" },
                    "threshold": { "type": "number", "description": "Minimum similarity threshold from 0.0 to 1.0 (default: 0.70)" },
                    "min_tokens": { "type": "number", "description": format!("Minimum token threshold (default: {})", DEFAULT_MIN_TOKENS) },
                    "languages": { "type": "array", "items": { "type": "string" }, "description": "Subset of languages to scan" },
                    "threads": { "type": "number", "description": "Maximum parallel worker threads" }
                }),
                &[],
                "compact",
                false,
                false,
            ),
        ),
        tool_def(
            mcp_tools::EXTRACT_SHARED_MODULE,
            "Automated shared crate or module extraction generator with caller AST rewrites and \
             manifest updates.",
            obj_schema(
                json!({
                    "cluster_id": { "type": "number", "description": "1-based cluster index to extract" },
                    "target_kind": { "type": "string", "description": "Target extraction kind: new_crate or existing_module (default: new_crate)" },
                    "target_path": { "type": "string", "description": "Destination crate or module path (e.g. 'crates/shared_utils')" },
                    "function_name": { "type": "string", "description": "Custom name for extracted function" },
                    "generate_tests": { "type": "boolean", "description": "Generate companion unit test file" },
                    "generate_benchmarks": { "type": "boolean", "description": "Generate performance micro-benchmark file" },
                    "dry_run": { "type": "boolean", "description": "Preview without writing to disk (default: true)" }
                }),
                &["cluster_id"],
            ),
        ),
        tool_def(
            mcp_tools::DETECT_OVERLAP,
            "Scan workspace for custom algorithms that reimplement standard library or popular \
             open-source packages. Defaults to detail='compact' (max_bytes=16384).",
            obj_schema_with_projection(
                json!({
                    mcp_tools::PARAM_DIRECTORY: { "type": "string", "description": "Target workspace directory path (default: .)" },
                    "threshold": { "type": "number", "description": "Confidence threshold from 0.0 to 1.0 (default: 0.3)" }
                }),
                &[],
                "compact",
                true,
                false,
            ),
        ),
        tool_def(
            mcp_tools::SCAN_HUB,
            "Scan multiple repositories in an Organization Federation Hub for cross-repository \
             code duplication. Defaults to detail='compact' (max_bytes=16384).",
            obj_schema_with_projection(
                json!({
                    "config_path": { "type": "string", "description": "Path to .cddmhub.toml configuration file" },
                    "repositories": { "type": "array", "items": { "type": "string" }, "description": "List of repository directory paths to scan" },
                    "min_tokens": { "type": "number", "description": "Minimum token threshold (default: 50)" }
                }),
                &[],
                "compact",
                false,
                true,
            ),
        ),
        tool_def(
            mcp_tools::EXTRACT_HUB_PACKAGE,
            "Extract a cross-repository clone cluster into a standalone shared package with \
             caller repository PR updates. Defaults to detail='compact' (max_bytes=16384).",
            obj_schema_with_projection(
                json!({
                    "cluster_id": { "type": "number", "description": "1-based cross-repository cluster index" },
                    "package_name": { "type": "string", "description": "Name for the shared package" },
                    "package_type": { "type": "string", "description": "Package ecosystem: npm, cargo, pypi, go (default: npm)" },
                    "target_dir": { "type": "string", "description": "Destination path for standalone package directory" },
                    "config_path": { "type": "string", "description": "Optional path to .cddmhub.toml" },
                    "dry_run": { "type": "boolean", "description": "Preview without writing to disk (default: true)" }
                }),
                &["cluster_id"],
                "compact",
                false,
                false,
            ),
        ),
        tool_def(
            mcp_tools::SYNC_HUB,
            "Synchronize privacy-preserving fingerprint caches with remote Federation Hub peers. \
             Defaults to detail='compact' (max_bytes=16384).",
            obj_schema_with_projection(
                json!({
                    "repo_name": { "type": "string", "description": "Local repository identifier" },
                    "hub_config": { "type": "string", "description": "Optional path to .cddmhub.toml configuration file" },
                    "remote_endpoint": { "type": "string", "description": "Remote peering endpoint URL (HTTPS/gRPC)" },
                    "org_salt": { "type": "string", "description": "Shared cryptographic privacy salt for organization-wide keyed hashing" },
                    "dry_run": { "type": "boolean", "description": "Dry run preview without persistent storage (default: false)" }
                }),
                &[],
                "compact",
                false,
                false,
            ),
        ),
        tool_def(
            mcp_tools::CORRELATE_COVERAGE,
            "Correlate test and runtime execution coverage tracefiles (LCOV, Cobertura, Istanbul) \
             with duplicate clone pairs. Defaults to detail='compact' (max_bytes=16384); pass \
             file_glob or detail='full' for complete metrics.",
            coverage_schema(true),
        ),
        tool_def(
            mcp_tools::DETECT_DEAD_CLONES,
            "Find duplicate code fragments across the codebase that have zero runtime/test \
             executions. Defaults to detail='compact' (max_bytes=16384).",
            coverage_schema(false),
        ),
        tool_def(
            mcp_tools::DETECT_DEAD_CODE,
            "Polyglot dead code detector finding unreferenced functions, unreachable blocks, \
             uncovered items, and dead clone duplicates. Defaults to detail='compact' \
             (max_bytes=16384); use file_glob or detail='full' to inspect all items.",
            dead_code_schema(),
        ),
        tool_def(
            mcp_tools::PRUNE_DEAD_CLONES,
            "Safely prune dead clone clusters and unreferenced code with Program Dependence Graph (PDG) \
             and closed-loop reachability verification. Defaults to detail='compact' (max_bytes=16384).",
            dead_clone_prune_schema(),
        ),
        tool_def(
            mcp_tools::TRACE_REACHABILITY,
            "Trace cross-repository and cross-package call-graph reachability across polyglot monorepo \
             packages. Defaults to detail='compact' (max_bytes=16384).",
            dead_code_schema(),
        ),
        tool_def(
            mcp_tools::SEMANTIC_NEURAL_SCAN,
            "In-process local neural code embedding & algorithmic equivalence scan using subword \
             projections and cosine similarity. Defaults to detail='compact' (max_bytes=16384); \
             pass file_glob or detail='full' to inspect all pairs.",
            obj_schema_with_projection(
                json!({
                    "directory": { "type": "string", "description": "Target workspace directory path (default: .)" },
                    "threshold": { "type": "number", "description": "Minimum cosine similarity threshold from 0.0 to 1.0 (default: 0.85)" },
                    "dimension": { "type": "number", "description": "Dense embedding vector dimensionality (default: 256)" },
                    "use_hnsw": { "type": "boolean", "description": "Enable Hierarchical Navigable Small World (HNSW) index for sub-linear logarithmic vector search (default: false)" },
                    "use_sq8": { "type": "boolean", "description": "Enable 8-bit scalar quantization (SQ8) for 4x vector memory reduction during retrieval (default: false)" },
                    "code_a": { "type": "string", "description": "Optional snippet A for direct pairwise comparison" },
                    "language_a": { "type": "string", "description": "Programming language for snippet A" },
                    "code_b": { "type": "string", "description": "Optional snippet B for direct pairwise comparison" },
                    "language_b": { "type": "string", "description": "Programming language for snippet B" }
                }),
                &[],
                "compact",
                false,
                false,
            ),
        ),
        tool_def(
            mcp_tools::DIFF_MATRIX,
            "Evaluate multi-branch and Git worktree clone drift divergence matrix across multiple \
             branches/revisions. Defaults to detail='compact' (max_bytes=16384).",
            obj_schema_with_projection(
                json!({
                    "branches": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "List of 2 or more Git branch names or commit hashes to compare"
                    },
                    "directory": { "type": "string", "description": "Target Git repository directory path (default: .)" },
                    "min_tokens": { "type": "number", "description": "Minimum token threshold for clone identification (default: 50)" }
                }),
                &["branches"],
                "compact",
                false,
                false,
            ),
        ),
    ]
}
