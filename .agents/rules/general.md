---
trigger: always_on
---

# CDDM General Agent Standards

1. **Zero Halfway Implementations**: Complete all features end-to-end with unit tests, strict type safety, and comprehensive error handling. No stubs, mocks in production, or half-measures.
2. **Zero Bypasses**: Never use `--no-verify`, `--skip-checks`, or disable linter/compiler warnings.
3. **Vite Plus Toolchain Standard**:
   - Always execute package scripts and toolchain operations exclusively via **`vp`** (`vp run <task>`, `vp test`, `vp check`, `vp fmt`, `vp lint`, `vp dev`, `vp build`, `vp outdated`, `vp hooks`).
   - Never use `bun run`, `npm`, `yarn`, `pnpm`, or `deno` for script execution or toolchain management.
   - **Standalone Script Invocation**: When executing standalone script files directly from disk, use **`bun <script-path>`** (e.g., `bun scripts/verify.ts`). Never run `vp <script-path>`.
4. **Vite Plus Linter & Formatter (`oxfmt` & `oxlint`)**:
   - Use `vp fmt`, `vp lint`, and `vp check` exclusively for all JS, TS, JSX, TSX, JSON, Markdown, CSS, and HTML formatting and linting.
   - Formatting and linting on staged files must be dispatched via `vp staged`.
5. **Vite Plus Native Hooks Dispatcher**:
   - Git hook dispatching must be managed via Vite Plus hooks (`.vite-hooks/` enabled via `vp hooks enable`). Third-party hook managers (Husky, simple-git-hooks) are strictly banned.
6. **Package Manager Audit Standard**:
   - Use **`vp outdated`** or **`bun outdated`** to check for package updates. Never execute `bun pm outdated`.
7. **Modular Docker Containerization & Private VCS Registry Standard**:
   - External base images in `Dockerfile`s MUST pin immutable `@sha256:` manifest digests (`FROM image:tag@sha256:...`), begin with `# syntax=docker/dockerfile:1`, configure `--mount=type=cache` for package/compiler layers, maintain a complete sibling `.dockerignore`, and build on native DinD via `self:gt-dev/actions/docker-build-push@v1` (never `docker/setup-buildx-action` or `services: docker:dind`).
   - Container image builds and publication MUST be gated strictly to authoritative release tag workflows (`.gitea/workflows/release.yaml`) rather than PR CI pipelines, eliminating redundant compilation runs and runner contention.
   - Built container images MUST be published directly into the private VCS Container Registry (`<registry-host>/<owner>/<repo>:latest` and `:vX.Y.Z`) and consumed from that same registry cleanly without hardcoded hostnames.
8. **VCS-Driven Development (Gitea SSoT)**:
   - Gitea is the authoritative Single Source of Truth for issues, milestones, branches, PRs, and releases.
   - Every change must be preceded by an issue on Gitea.
   - Canonical branches MUST be derived strictly from the issue: `feat/issue-<id>-<slug>`, `fix/issue-<id>-<slug>`.
   - Commits must adhere to Conventional Commits referencing the issue (`Fixes #<id>`).
   - Direct commits/pushes to `main` are strictly banned. All merges must proceed through Gitea PRs and be executed via forge-client MCP (`gitea_merge_pr` with `delete_branch_after_merge: true`) or `forge-client pr merge <id> --delete-branch`. CI gates must be strictly verified with zero bypasses (`gitea_wait_for_ci_gate`).
   - Every PR introducing features, fixes, or optimizations must bump workspace SemVer via `bun scripts/version.ts` before opening the PR, verified by `bun scripts/version.ts --check-pr`. Merging into `main` automatically cuts tag `vX.Y.Z` and triggers multi-platform release publishing.
9. **Strict Dogfooding Quality Gate**:
   - Every verification must run `cddm scan . --min-tokens 50 --fail-threshold 5.0` on release binaries. Loose thresholds (e.g. 15.0%) are strictly prohibited.
10. **Zero Hardcoding Enforcement**:
    - NOTHING, in NO CASE, may be hardcoded into code. All ports, paths, URLs, timeouts, retry limits, and string literals must be centralized in typed enums (`StrEnum`, Rust enums) or typed configuration structs.
11. **Strict Prohibition of Inline Scripts**:
    - AI coding agents MUST NEVER execute inline scripts (`bun -e "..."`, `node -e "..."`, or `python -c "..."`).
    - Any workflow lacking a script or CLI subcommand must be tracked as an issue and implemented as a reusable, permanent CLI tool or script under `scripts/`.
12. **Strict TypeScript & Polyglot Type Safety**:
    - Full strict type safety with zero `any` across `webui/`, `scripts/`, `crates/`, and `tests/`.
13. **Comprehensive Test Suite & Quality Gate**:
    - Full test coverage is mandatory: co-located unit tests, integration tests, MCP protocol tests, AND Playwright E2E browser tests (`vp -C webui run test:e2e`).
    - In addition to tests, the quality gate must execute: security vulnerability audits (`bun pm scan`), license compliance audits (`bun pm licenses`), 500-line modularity ceilings, zero-emoji policy, 4-pillar parity, and documentation synchronization.
14. **Cross-Interface Feature Parity**:
    - Every capability must be simultaneously available across CLI, WebUI Studio, MCP Server, and TUI Studio (governed by `.agents/rules/interface-feature-parity.md`).
15. **MCP Tool Testing Standard**:
    - Every MCP tool must have an isolated, dedicated test suite under `tests/mcp/tools/<tool-kebab-case>.test.ts` dynamically discovered and verified in `vp run verify` (governed by `.agents/rules/test.mcp.md`).
16. **Living Documentation & Dynamic Test Discovery**:
    - Never manually hardcode test inventories or test case counts in markdown. All test matrices and capability mappings MUST be dynamically generated via `bun scripts/sync-feature-matrix.ts` and verified in CI via `bun scripts/check-docs.ts`.
17. **Feature-Sliced Design & Public APIs**:
    - Preserve strict separation between core engine logic (pure algorithms, SIMD, AST) and interaction surfaces (CLI, WebUI, MCP, TUI). In `webui/`, enforce Feature-Sliced Design with public API boundaries (`index.ts`), atomic components, dedicated custom hooks (`hooks/use*.ts`), and pure utilities (`utils/`).
18. **Bun-Only Scripting Runtime & APIs**:
    - All automation scripts, test harnesses, and tooling in `scripts/` MUST run exclusively on the Bun runtime and use native Bun APIs (`Bun.spawn`, `Bun.spawnSync`, `Bun.$`, `Bun.file`, `Bun.write`, `Bun.Glob`, `Bun.serve`). Using Node.js child process modules (`child_process`, `execSync`) in `scripts/` is strictly prohibited.
19. **Interface Documentation Decoupling & Automated Generation**:
    - All four interaction pillars (CLI, WebUI, MCP, TUI) maintain dedicated reference guides under `docs/` (`docs/CLI.md`, `docs/MCP.md`, `docs/WEBUI.md`, `docs/TUI.md`, `docs/LSP_SETUP.md`). All matrices MUST be dynamically generated via `bun scripts/sync-docs.ts` and validated via `bun scripts/check-docs.ts`.
20. **Tightly Coupled Git Wiki Synchronization**:
    - The Gitea/Git Wiki MUST be tightly coupled to repository `docs/` and synchronized via `bun scripts/sync-wiki.ts` with zero static drift.
21. **Permanent Workspace Tooling & Reusability**:
    - Never write one-off scratch scripts in external or brain directories for workspace automation, CI polling, or API calls. All developer tooling and automation MUST reside permanently under `scripts/`, be continuously enhanced and extended with reusable CLI parameters, and maintain 100% test coverage in `scripts/tests/` (governed by `.agents/rules/workspace-tooling-reusability.md`).
22. **Protected Branch & Mandatory Pull Request Governance**:
    - AI coding agents MUST NEVER commit or push directly to default/protected branches (`main`, `master`, `release/*`) unless explicitly and unambiguously commanded by the human user in their prompt. All work must proceed through canonical issue branches, primary Gitea PRs, and API merges (governed by `.agents/rules/protected-branch-pr-enforcement.md`).
23. **Dual-MCP (`gitea-mcp` + `forge-mcp`) & VCS SSoT Mandate**:
    - All operations interacting with Gitea (issue discovery/creation, PR opening/merging, CI gate polling, runners) MUST use `gitea-mcp` tools or `forge-client` CLI (`gt-dev/forge-client`), and infrastructure (TrueNAS, Coolify) MUST use `forge-mcp` tools or `infra` CLI (`gt-dev/infra`). When tooling defects or missing capabilities are discovered in external tools, report them upstream to Gitea SSoT (e.g. `gt-dev/forge-client`, `gt-dev/infra`, `gt-dev/actions`) using `gitea_create_issue` or `forge_report_bug` / `forge_request_feature` / `forge_suggest_enhancement`. Never monkey-patch tools locally.
24. **Zero Tolerance for Warning, Error, or Deprecation Silencing**:
    - AI coding agents and engineers MUST NEVER suppress, hide, or silence compiler warnings, runtime warnings, deprecation notices, or linter errors using suppression environment variables (such as `NODE_NO_WARNINGS`, `NODE_OPTIONS=--no-deprecation`, or similar flags), blanket bypasses, or comment disables.
    - All warnings and deprecations MUST be addressed directly and permanently at the root cause by modernizing dependencies, updating APIs, refactoring code, or replacing legacy tools.
25. **Universal Secrets, Dynamic Variables & Multi-App Distribution Standard**:
    - Zero plaintext credentials, private keys, API tokens, or `.env` files in VCS.
    - SSoT store for CI/CD configuration is Gitea Actions Encrypted Secrets (`/settings/actions/secrets`) and Variables (`/settings/actions/variables`).
    - Absolute ban on hardcoding publishers, organizations, secrets, or variables in code or manifests.
    - Strict resolution precedence: VCS Actions variables/secrets (`vars.*`, `secrets.*`) -> `.env` file (as last-resort fallback for local execution) -> dynamic git remote origin inspection.
    - Secrets must strictly be injected via `env:` keys in workflow steps (`env: TOKEN: ${{ secrets.TOKEN }}`), NEVER as CLI argument flags (`--token ...`) which leak into OS process tables (`/proc/$PID/cmdline`).
    - Package manager repositories (Homebrew tap, Scoop bucket, WinGet pkgs) MUST NEVER be application-specific; they must be centralized, reusable organization-level repositories (`<owner>/homebrew-tap`, `<owner>/scoop-bucket`, `<owner>/winget-pkgs`) updated via least-privilege per-repository SSH deploy keys (`HOMEBREW_TAP_DEPLOY_KEY`, `SCOOP_BUCKET_DEPLOY_KEY`, `WINGET_DEPLOY_KEY`) after pre-flight non-zero SHA-256 and HTTP 200 reachability verification.
    - Release download assets are strictly reserved for compiled binaries (`.tar.gz`, `.zip`, `.vsix`) and checksums (`SHA256SUMS.txt`); package manager distribution manifests (`.rb`, `.json`, WinGet v1.9.0 multi-file `.yaml`) are dynamically generated strictly for built targets in `SHA256SUMS.txt` and dispatched to central package repositories, never uploaded as binary download assets.
    - All tooling scripts and log outputs must sanitize and mask tokens (`maskSecret`).
