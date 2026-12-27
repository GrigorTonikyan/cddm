/** MCP Tool and Resource Metadata Catalogs for CDDM Interface Documentation. */

export interface McpToolDef {
  name: string;
  category: string;
  summary: string;
  keyParams: string;
}

export interface McpResourceDef {
  uri: string;
  name: string;
  summary: string;
}

export interface WebUiModalDef {
  modal: string;
  trigger: string;
  description: string;
}

export const MCP_TOOLS_CATALOG: McpToolDef[] = [
  {
    name: "scan_codebase",
    category: "Core Scan",
    summary: "Runs full polyglot duplicate code clone detection & DRY scoring",
    keyParams:
      "directory, min_tokens, languages, ignore_patterns, cddmignore, ignore_tests, ignore_mocks, ignore_signatures, min_dry_score, max_duplication_pct, detail, top_k, fields, max_bytes, file_glob, rule_id, min_severity, cluster_id",
  },
  {
    name: "cddm_diff_scan",
    category: "Differential",
    summary: "Differential clone scan comparing working tree against Git revisions",
    keyParams:
      "base_ref, target_ref, directory, min_tokens, ignore_tests, ignore_mocks, ignore_signatures, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_get_clone_pair",
    category: "Inspection",
    summary: "Retrieves localized source snippet lines, token counts, and Git blame",
    keyParams: "file_a, file_b, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_suggest_refactor",
    category: "Refactoring",
    summary: "Performs invariant analysis and synthesizes unified .patch diffs",
    keyParams: "file_a, file_b, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_get_clone_cluster",
    category: "Clustering",
    summary: "Retrieves all occurrences and statistics for an N-way equivalence cluster",
    keyParams: "cluster_id, directory, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_suggest_cluster_refactor",
    category: "Refactoring",
    summary: "Performs multi-site consensus refactoring across an N-way cluster",
    keyParams: "cluster_id, directory, occurrences, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_export_sarif",
    category: "CI/CD",
    summary: "Generates OASIS SARIF v2.1.0 report on demand for code scanning",
    keyParams:
      "directory, min_tokens, detail, top_k, fields, max_bytes, file_glob, rule_id, min_severity, cluster_id",
  },
  {
    name: "cddm_get_timeline",
    category: "Git History",
    summary: "Samples Git history and evaluates time-series DRY Health trajectory",
    keyParams: "directory, max_samples, min_tokens, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_check_suppression",
    category: "Suppression",
    summary: "Checks if paths or lines are suppressed by .cddmignore rules",
    keyParams: "path, line, ignore_tests, ignore_mocks",
  },
  {
    name: "cddm_apply_cluster_refactor",
    category: "Refactoring",
    summary: "Applies synthesized refactoring patch with optional Git branch creation",
    keyParams: "cluster_id, branch_name, directory",
  },
  {
    name: "cddm_generate_ai_prompt",
    category: "AI Workflows",
    summary: "Synthesizes structured Markdown prompts for LLM refactoring agents",
    keyParams:
      "pair_id, cluster_id, occurrences, function_name, target_module, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_ast_refactor",
    category: "AST Engine",
    summary: "Synthesizes Tree-sitter AST transformations and helper signatures",
    keyParams: "cluster_id, fn_name, target_module",
  },
  {
    name: "cddm_verify_refactor",
    category: "Closed-Loop",
    summary: "Executes closed-loop test suite verification on refactored branch",
    keyParams: "test_cmd, branch",
  },
  {
    name: "cddm_check_policies",
    category: "Policies",
    summary:
      "Evaluates boundary policies, prohibited patterns, token/line budgets (max_file_lines), and zero-emoji sensors",
    keyParams:
      "directory, rules, ignore_patterns, cddmignore, ignore_tests, ignore_mocks, ignore_signatures, include_ignored, detail, top_k, fields, max_bytes, file_glob, rule_id, min_severity, cluster_id",
  },
  {
    name: "cddm_heal_refactor",
    category: "AI Surgeon",
    summary: "Autonomous AI refactoring with closed-loop iterative test healing",
    keyParams: "cluster_id, provider, model, test_cmd",
  },
  {
    name: "cddm_export_cache_pack",
    category: "Caching",
    summary: "Exports persistent fingerprint cache into portable .cddmpack archive",
    keyParams: "cache_dir, output_path",
  },
  {
    name: "cddm_import_cache_pack",
    category: "Caching",
    summary: "Imports .cddmpack archive into persistent fingerprint database",
    keyParams: "pack_file, target_dir",
  },
  {
    name: "cddm_scan_monorepo",
    category: "Monorepos",
    summary: "Scans multi-package workspaces and identifies cross-package clones",
    keyParams:
      "directory, min_tokens, detail, top_k, fields, max_bytes, file_glob, rule_id, min_severity, cluster_id",
  },
  {
    name: "cddm_get_semantic_graph",
    category: "Semantic AST",
    summary: "Extracts Control Flow Graphs (CFG) and Program Dependence Graphs (PDG)",
    keyParams: "file_path, code, language, detail, top_k, fields, max_bytes, file_glob, rule_id",
  },
  {
    name: "cddm_compare_semantic_graphs",
    category: "Semantic AST",
    summary: "Computes Weisfeiler-Lehman graph kernel isomorphism scores",
    keyParams:
      "code_a, code_b, language_a, language_b, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_scan_cross_language",
    category: "Polyglot",
    summary: "Detects cross-language semantic clone pairs across language barriers",
    keyParams: "directory, threshold, min_tokens, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_extract_shared_module",
    category: "Extraction",
    summary: "Synthesizes a new standalone shared crate/package from clone clusters",
    keyParams: "cluster_id, pkg_name, pkg_type, target_dir",
  },
  {
    name: "cddm_detect_overlap",
    category: "Overlap",
    summary: "Detects reimplemented standard and third-party library algorithms",
    keyParams: "directory, threshold, detail, top_k, fields, max_bytes, file_glob, rule_id",
  },
  {
    name: "cddm_scan_hub",
    category: "Federation",
    summary: "Scans multi-repository Organization Federation Hub for cross-repo clones",
    keyParams:
      "config_path, repositories, min_tokens, detail, top_k, fields, max_bytes, file_glob, cluster_id",
  },
  {
    name: "cddm_extract_hub_package",
    category: "Federation",
    summary: "Extracts cross-repository duplicate clusters into federated packages",
    keyParams:
      "cluster_id, package_name, package_type, target_dir, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_sync_hub",
    category: "Federation",
    summary: "Synchronizes blind fingerprints and distributed cache with remote peer",
    keyParams:
      "repo_name, remote_endpoint, org_salt, dry_run, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_correlate_coverage",
    category: "Coverage",
    summary: "Correlates code clones with runtime test execution hit counts",
    keyParams:
      "coverage_report, directory, min_tokens, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_detect_dead_clones",
    category: "Coverage",
    summary: "Filters duplicate clones with 0 runtime hits across all sites",
    keyParams: "coverage_report, directory, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_detect_dead_code",
    category: "Dead Code",
    summary: "Detects unreferenced functions, dead blocks, and orphan clones",
    keyParams:
      "directory, min_tokens, static_only, ignore_patterns, cddmignore, fail_on_findings, max_items, detail, top_k, fields, max_bytes, file_glob, rule_id",
  },
  {
    name: "cddm_prune_dead_clones",
    category: "Dead Code",
    summary: "Safely prunes unreachable dead clone clusters and unreferenced code",
    keyParams:
      "directory, min_tokens, dry_run, safe_only, threshold, item_ids, detail, top_k, fields, max_bytes, file_glob, rule_id",
  },
  {
    name: "cddm_trace_reachability",
    category: "Dead Code",
    summary: "Computes cross-package call-graph reachability for polyglot monorepos",
    keyParams: "directory, min_tokens, detail, top_k, fields, max_bytes, file_glob, rule_id",
  },
  {
    name: "cddm_semantic_neural_scan",
    category: "Neural",
    summary: "Dense subword embedding scan for algorithmic equivalence clones",
    keyParams: "directory, threshold, code_a, code_b, detail, top_k, fields, max_bytes, file_glob",
  },
  {
    name: "cddm_diff_matrix",
    category: "Differential",
    summary: "Evaluates multi-branch and worktree clone drift matrix",
    keyParams: "branches, directory, min_tokens, detail, top_k, fields, max_bytes, file_glob",
  },
];

export const MCP_RESOURCES_CATALOG: McpResourceDef[] = [
  {
    uri: "cddm://workspace/health",
    name: "Workspace DRY Health Score",
    summary: "Real-time DRY Health Index, file metrics, and language statistics",
  },
  {
    uri: "cddm://workspace/clones",
    name: "Workspace Code Clones",
    summary: "Registry of active duplicate code clones across repository files",
  },
  {
    uri: "cddm://workspace/clusters",
    name: "Workspace Code Clone Clusters",
    summary: "N-way equivalence classes of duplicated logic across repository files",
  },
  {
    uri: "cddm://workspace/timeline",
    name: "Workspace Duplication Trend",
    summary: "Historical DRY Health trajectories and commit snapshots across Git history",
  },
  {
    uri: "cddm://workspace/suppressions",
    name: "Workspace Suppression Rules",
    summary: "Active .cddmignore suppression rules and filter directives",
  },
  {
    uri: "cddm://workspace/policies",
    name: "Workspace Policy Rules",
    summary:
      "Active .cddmrules.toml policies: boundaries, prohibited patterns, token budgets, and zero-emoji rules",
  },
  {
    uri: "cddm://workspace/semantic-graph",
    name: "Workspace Semantic Graph",
    summary: "Control Flow and Program Dependence Graph metadata",
  },
  {
    uri: "cddm://workspace/cross-language-clones",
    name: "Workspace Cross-Language Clones",
    summary: "Cross-language semantic clone pairs detected via WL graph kernels",
  },
  {
    uri: "cddm://workspace/watch-status",
    name: "Workspace Live Watch Status",
    summary: "Real-time status of directory watcher daemon and incremental delta metrics",
  },
  {
    uri: "cddm://workspace/overlap",
    name: "Workspace Ecosystem Overlap",
    summary: "Reimplemented standard and community package utilities detected",
  },
  {
    uri: "cddm://workspace/hub",
    name: "Organization Federation Hub",
    summary: "Multi-repository organization duplication metrics and cross-repo clusters",
  },
  {
    uri: "cddm://workspace/coverage",
    name: "Workspace Coverage Correlation",
    summary: "Runtime execution hit counts, dead duplicates, and hot-path risk analysis",
  },
  {
    uri: "cddm://workspace/dead-code",
    name: "Workspace Dead Code Inventory",
    summary: "Detected unreferenced functions, unreachable blocks, and dead clones",
  },
  {
    uri: "cddm://workspace/neural-embeddings",
    name: "Workspace Neural Embeddings",
    summary: "Dense subword embedding vectors and algorithmic equivalence pairs",
  },
  {
    uri: "cddm://agent-guide",
    name: "Agent-First Tooling Guide",
    summary:
      "Compact-by-default projections, max_bytes budgets, pinpoint filters, and _meta telemetry",
  },
];
