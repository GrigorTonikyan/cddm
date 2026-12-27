# CDDM — Model Context Protocol (MCP) Server Specification

> **AI Coding Agent Stdio Protocol Specification**  
> **Interface Pillar 3 of 4**: MCP JSON-RPC 2.0 Server (`crates/cddm-mcp`)

---

## 1. Overview & Setup

The CDDM MCP Server (`cddm-mcp`) exposes the entire clone analysis, AST refactoring, policy checking, and federation engine to AI assistants (Google Antigravity, Claude Desktop, Cursor, Windsurf, Zed) over JSON-RPC 2.0 stdio.

All official package manager and installer channels (`install.ps1`, `install.sh`, Scoop, WinGet, Homebrew, Cargo, and npm) automatically install both `cddm` and `cddm-mcp` (plus `cddm-lsp`) directly onto the system `PATH`, eliminating workspace path hardcoding.

### Standard Turnkey Configuration (Claude Desktop, Cursor, Antigravity, Windsurf)

Add the following to `claude_desktop_config.json`, `.cursor/mcp.json`, or Antigravity `mcp_config.json`:

```json
{
  "mcpServers": {
    "cddm": {
      "command": "cddm-mcp"
    }
  }
}
```

### Zero-Install `npx` Configuration

```json
{
  "mcpServers": {
    "cddm": {
      "command": "npx",
      "args": ["-y", "-p", "cddm", "cddm-mcp"]
    }
  }
}
```

### Registry & Editor Auto-Discovery Manifests

- **Official MCP Registry ([`server.json`](../server.json))**: Machine-readable MCP 2025-12-11 metadata synced in lockstep by `bun scripts/version.ts`.
- **Smithery Registry ([`smithery.yaml`](../smithery.yaml))**: One-click stdio runtime descriptor for Smithery clients.
- **VS Code Copilot MCP ([`.vscode/mcp.json`](../.vscode/mcp.json))**: Automatic workspace server discovery (`"type": "stdio"`, `"command": "cddm-mcp"`).

### Installing `cddm-mcp` onto `PATH`

- **Windows (PowerShell)**: `irm https://git.gt-web-dev.com/gt-dev/cddm/raw/branch/main/packaging/install.ps1 | iex`
- **Windows (Scoop)**: `scoop bucket add gt-dev https://git.gt-web-dev.com/gt-dev/scoop-bucket && scoop install gt-dev/cddm`
- **Windows (WinGet)**: `winget install --id gt-dev.cddm` (or via manifest from `gt-dev/winget-pkgs`)
- **macOS / Linux (Homebrew)**: `brew tap gt-dev/tap https://git.gt-web-dev.com/gt-dev/homebrew-tap && brew install gt-dev/tap/cddm`
- **Cargo (Gitea Registry)**: `cargo --config 'registries.gitea.index="sparse+https://git.gt-web-dev.com/api/packages/gt-dev/cargo/"' install cddm-cli cddm-mcp --registry gitea`
- **npm Global**: `npm install -g cddm --registry https://git.gt-web-dev.com/api/packages/gt-dev/npm/`

---

## 2. Exposed MCP Tools Directory (33 Tools)

<!-- AUTOGEN:MCP_TOOLS:START -->

| Tool Name                           | Category     | Description                                                                                                   | Key Parameters                                                                                                                                                                                                                     |
| :---------------------------------- | :----------- | :------------------------------------------------------------------------------------------------------------ | :--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **`scan_codebase`**                 | Core Scan    | Runs full polyglot duplicate code clone detection & DRY scoring                                               | `directory, min_tokens, languages, ignore_patterns, cddmignore, ignore_tests, ignore_mocks, ignore_signatures, min_dry_score, max_duplication_pct, detail, top_k, fields, max_bytes, file_glob, rule_id, min_severity, cluster_id` |
| **`cddm_diff_scan`**                | Differential | Differential clone scan comparing working tree against Git revisions                                          | `base_ref, target_ref, directory, min_tokens, ignore_tests, ignore_mocks, ignore_signatures, detail, top_k, fields, max_bytes, file_glob`                                                                                          |
| **`cddm_get_clone_pair`**           | Inspection   | Retrieves localized source snippet lines, token counts, and Git blame                                         | `file_a, file_b, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                                                      |
| **`cddm_suggest_refactor`**         | Refactoring  | Performs invariant analysis and synthesizes unified .patch diffs                                              | `file_a, file_b, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                                                      |
| **`cddm_get_clone_cluster`**        | Clustering   | Retrieves all occurrences and statistics for an N-way equivalence cluster                                     | `cluster_id, directory, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                                               |
| **`cddm_suggest_cluster_refactor`** | Refactoring  | Performs multi-site consensus refactoring across an N-way cluster                                             | `cluster_id, directory, occurrences, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                                  |
| **`cddm_export_sarif`**             | CI/CD        | Generates OASIS SARIF v2.1.0 report on demand for code scanning                                               | `directory, min_tokens, detail, top_k, fields, max_bytes, file_glob, rule_id, min_severity, cluster_id`                                                                                                                            |
| **`cddm_get_timeline`**             | Git History  | Samples Git history and evaluates time-series DRY Health trajectory                                           | `directory, max_samples, min_tokens, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                                  |
| **`cddm_check_suppression`**        | Suppression  | Checks if paths or lines are suppressed by .cddmignore rules                                                  | `path, line, ignore_tests, ignore_mocks`                                                                                                                                                                                           |
| **`cddm_apply_cluster_refactor`**   | Refactoring  | Applies synthesized refactoring patch with optional Git branch creation                                       | `cluster_id, branch_name, directory`                                                                                                                                                                                               |
| **`cddm_generate_ai_prompt`**       | AI Workflows | Synthesizes structured Markdown prompts for LLM refactoring agents                                            | `pair_id, cluster_id, occurrences, function_name, target_module, detail, top_k, fields, max_bytes, file_glob`                                                                                                                      |
| **`cddm_ast_refactor`**             | AST Engine   | Synthesizes Tree-sitter AST transformations and helper signatures                                             | `cluster_id, fn_name, target_module`                                                                                                                                                                                               |
| **`cddm_verify_refactor`**          | Closed-Loop  | Executes closed-loop test suite verification on refactored branch                                             | `test_cmd, branch`                                                                                                                                                                                                                 |
| **`cddm_check_policies`**           | Policies     | Evaluates boundary policies, prohibited patterns, token/line budgets (max_file_lines), and zero-emoji sensors | `directory, rules, ignore_patterns, cddmignore, ignore_tests, ignore_mocks, ignore_signatures, include_ignored, detail, top_k, fields, max_bytes, file_glob, rule_id, min_severity, cluster_id`                                    |
| **`cddm_heal_refactor`**            | AI Surgeon   | Autonomous AI refactoring with closed-loop iterative test healing                                             | `cluster_id, provider, model, test_cmd`                                                                                                                                                                                            |
| **`cddm_export_cache_pack`**        | Caching      | Exports persistent fingerprint cache into portable .cddmpack archive                                          | `cache_dir, output_path`                                                                                                                                                                                                           |
| **`cddm_import_cache_pack`**        | Caching      | Imports .cddmpack archive into persistent fingerprint database                                                | `pack_file, target_dir`                                                                                                                                                                                                            |
| **`cddm_scan_monorepo`**            | Monorepos    | Scans multi-package workspaces and identifies cross-package clones                                            | `directory, min_tokens, detail, top_k, fields, max_bytes, file_glob, rule_id, min_severity, cluster_id`                                                                                                                            |
| **`cddm_get_semantic_graph`**       | Semantic AST | Extracts Control Flow Graphs (CFG) and Program Dependence Graphs (PDG)                                        | `file_path, code, language, detail, top_k, fields, max_bytes, file_glob, rule_id`                                                                                                                                                  |
| **`cddm_compare_semantic_graphs`**  | Semantic AST | Computes Weisfeiler-Lehman graph kernel isomorphism scores                                                    | `code_a, code_b, language_a, language_b, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                              |
| **`cddm_scan_cross_language`**      | Polyglot     | Detects cross-language semantic clone pairs across language barriers                                          | `directory, threshold, min_tokens, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                                    |
| **`cddm_extract_shared_module`**    | Extraction   | Synthesizes a new standalone shared crate/package from clone clusters                                         | `cluster_id, pkg_name, pkg_type, target_dir`                                                                                                                                                                                       |
| **`cddm_detect_overlap`**           | Overlap      | Detects reimplemented standard and third-party library algorithms                                             | `directory, threshold, detail, top_k, fields, max_bytes, file_glob, rule_id`                                                                                                                                                       |
| **`cddm_scan_hub`**                 | Federation   | Scans multi-repository Organization Federation Hub for cross-repo clones                                      | `config_path, repositories, min_tokens, detail, top_k, fields, max_bytes, file_glob, cluster_id`                                                                                                                                   |
| **`cddm_extract_hub_package`**      | Federation   | Extracts cross-repository duplicate clusters into federated packages                                          | `cluster_id, package_name, package_type, target_dir, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                  |
| **`cddm_sync_hub`**                 | Federation   | Synchronizes blind fingerprints and distributed cache with remote peer                                        | `repo_name, remote_endpoint, org_salt, dry_run, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                       |
| **`cddm_correlate_coverage`**       | Coverage     | Correlates code clones with runtime test execution hit counts                                                 | `coverage_report, directory, min_tokens, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                              |
| **`cddm_detect_dead_clones`**       | Coverage     | Filters duplicate clones with 0 runtime hits across all sites                                                 | `coverage_report, directory, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                                          |
| **`cddm_detect_dead_code`**         | Dead Code    | Detects unreferenced functions, dead blocks, and orphan clones                                                | `directory, min_tokens, static_only, ignore_patterns, cddmignore, fail_on_findings, max_items, detail, top_k, fields, max_bytes, file_glob, rule_id`                                                                               |
| **`cddm_prune_dead_clones`**        | Dead Code    | Safely prunes unreachable dead clone clusters and unreferenced code                                           | `directory, min_tokens, dry_run, safe_only, threshold, item_ids, detail, top_k, fields, max_bytes, file_glob, rule_id`                                                                                                             |
| **`cddm_trace_reachability`**       | Dead Code    | Computes cross-package call-graph reachability for polyglot monorepos                                         | `directory, min_tokens, detail, top_k, fields, max_bytes, file_glob, rule_id`                                                                                                                                                      |
| **`cddm_semantic_neural_scan`**     | Neural       | Dense subword embedding scan for algorithmic equivalence clones                                               | `directory, threshold, code_a, code_b, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                                |
| **`cddm_diff_matrix`**              | Differential | Evaluates multi-branch and worktree clone drift matrix                                                        | `branches, directory, min_tokens, detail, top_k, fields, max_bytes, file_glob`                                                                                                                                                     |

<!-- AUTOGEN:MCP_TOOLS:END -->

---

## 3. Exposed MCP Resources & URI Templates

<!-- AUTOGEN:MCP_RESOURCES:START -->

| Resource URI                             | Name                                | Description                                                                                           |
| :--------------------------------------- | :---------------------------------- | :---------------------------------------------------------------------------------------------------- |
| `cddm://workspace/health`                | **Workspace DRY Health Score**      | Real-time DRY Health Index, file metrics, and language statistics                                     |
| `cddm://workspace/clones`                | **Workspace Code Clones**           | Registry of active duplicate code clones across repository files                                      |
| `cddm://workspace/clusters`              | **Workspace Code Clone Clusters**   | N-way equivalence classes of duplicated logic across repository files                                 |
| `cddm://workspace/timeline`              | **Workspace Duplication Trend**     | Historical DRY Health trajectories and commit snapshots across Git history                            |
| `cddm://workspace/suppressions`          | **Workspace Suppression Rules**     | Active .cddmignore suppression rules and filter directives                                            |
| `cddm://workspace/policies`              | **Workspace Policy Rules**          | Active .cddmrules.toml policies: boundaries, prohibited patterns, token budgets, and zero-emoji rules |
| `cddm://workspace/semantic-graph`        | **Workspace Semantic Graph**        | Control Flow and Program Dependence Graph metadata                                                    |
| `cddm://workspace/cross-language-clones` | **Workspace Cross-Language Clones** | Cross-language semantic clone pairs detected via WL graph kernels                                     |
| `cddm://workspace/watch-status`          | **Workspace Live Watch Status**     | Real-time status of directory watcher daemon and incremental delta metrics                            |
| `cddm://workspace/overlap`               | **Workspace Ecosystem Overlap**     | Reimplemented standard and community package utilities detected                                       |
| `cddm://workspace/hub`                   | **Organization Federation Hub**     | Multi-repository organization duplication metrics and cross-repo clusters                             |
| `cddm://workspace/coverage`              | **Workspace Coverage Correlation**  | Runtime execution hit counts, dead duplicates, and hot-path risk analysis                             |
| `cddm://workspace/dead-code`             | **Workspace Dead Code Inventory**   | Detected unreferenced functions, unreachable blocks, and dead clones                                  |
| `cddm://workspace/neural-embeddings`     | **Workspace Neural Embeddings**     | Dense subword embedding vectors and algorithmic equivalence pairs                                     |
| `cddm://agent-guide`                     | **Agent-First Tooling Guide**       | Compact-by-default projections, max_bytes budgets, pinpoint filters, and _meta telemetry              |

<!-- AUTOGEN:MCP_RESOURCES:END -->

### Dynamic URI Templates

- `cddm://file/{path}/clones`: Filter duplicate clones involving a specific file.
- `cddm://cluster/{cluster_id}/details`: Detailed occurrences and consensus refactoring recommendation for cluster.
- `cddm://file/{path}/tokens`: Token boundaries and token spans for syntax inspection.

---

## 4. MCP Prompts

1. `audit_dry_health`: Audits codebase DRY health and prioritizes duplication hotspots.
2. `refactor_clone_pair`: Formulates extract-method prompts for duplicate code fragments.
3. `audit_cross_language`: Detects isomorphic logic across different programming languages.

---

## 5. MCP 2026-07-28 Tasks Framework & Stateless Routing

CDDM implements the **MCP Specification 2026-07-28** standard, replacing deprecated roots and sampling protocols with asynchronous task orchestration, stateless header routing, and deterministic caching annotations.

### Asynchronous Tasks Framework

For long-running operations (such as large monorepo duplicate scans and federation queries), CDDM exposes background task primitives:

- **`tasks/call`**: Spawns an asynchronous background task. Returns immediately with `{ taskId, name, status: "running", createdAt }`.
- **`tasks/list`**: Enumerates active and historical tasks.
- **`tasks/status`**: Queries the real-time progress, status (`queued`, `running`, `completed`, `failed`, `cancelled`), and final result or error payload for a given `taskId`.
- **`tasks/cancel`**: Aborts and cancels an active task by `taskId`.

### Stateless Header-Based Routing

In addition to standard JSON-RPC `method` dispatching, the MCP server supports HTTP/stateless header routing via top-level `headers` or `params._meta.headers`:

- **`Mcp-Method`**: Dispatches the request to the target MCP method (e.g., `tools/call`, `tasks/call`).
- **`Mcp-Name`**: Specifies the target tool or task name (e.g., `scan_codebase`, `scan_monorepo`).
- **`Mcp-Protocol-Version`**: Automatically attached to every server response indicating `"2026-07-28"`.

### Caching Annotations

Every tool definition registers deterministic caching metadata:

- **`ttlMs`**: Cache time-to-live in milliseconds (e.g., `30000` for read-only scans, `0` for destructive actions).
- **`cacheScope`**: Cache boundary scope (`"workspace"` or `"none"`).
- Returned on tool call responses in `_meta` and response headers (`Mcp-Cache-Ttl`, `Mcp-Cache-Scope`).

---

## 6. MCP Apps & Generative UI Refactoring Widgets

CDDM implements the **MCP Apps** capability for interactive generative UI refactoring widgets, enabling chat client hosts (Antigravity, Cursor, Claude Desktop) and web surfaces to render rich UI components directly from MCP responses.

### Advertised Capabilities

In the `initialize` handshake, CDDM advertises apps support:

```json
{
  "capabilities": {
    "apps": {
      "widgets": true,
      "render": true,
      "generativeUi": true,
      "widgetTypes": ["diff-split-view", "cluster-treemap"]
    }
  }
}
```

### Supported Widget Types

1. **`diff-split-view`**: Side-by-side or unified interactive diff comparison widget featuring syntax-colored deletions and additions, one-click "Copy Refactored", "Copy Patch", and "Accept Changes" event postMessage action hooks (`cddm:mcp-app-action`).
2. **`cluster-treemap`**: Dynamic visual duplication treemap with color-coded severity tiles (exact, renamed, gapped, semantic), instant fuzzy filter search, and interactive tile inspection.

### Discovery & On-Demand Rendering Endpoints

- **`apps/widgets/list`**: Returns the list of registered widget descriptors, titles, descriptions, and parameter schemas.
- **`apps/render`**: Renders an interactive HTML/CSS/JS widget on demand given `widgetType` and input properties.

### Tool Integration (`include_widget: true`)

Refactoring tools support the optional `include_widget: true` boolean parameter:

- **`cddm_suggest_refactor`**: Generates and attaches an interactive `diff-split-view` widget.
- **`cddm_suggest_cluster_refactor`**: Generates and attaches an interactive `diff-split-view` widget for multi-site consensus refactoring.
