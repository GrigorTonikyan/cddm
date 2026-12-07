---
name: cddm-task-workflow
description: >-
  Use this skill when completing any feature, refactor, or bugfix in CDDM
  to execute the mandatory 6-step post-task completion sequence.
---

# CDDM Task Completion Workflow

Execute these 6 steps in strict order after completing any task.

## Step 1: Run Automated Verification

```bash
vp run verify
```

Inspect all output. Every check must pass with zero errors and zero warnings.

## Step 2: Browser UI/UX Verification

For UI or user-facing changes:

1. Start the dev server: `vp -C webui run dev`
2. Spawn a `/browser` subagent to navigate `http://localhost:3000`
3. Exercise all pages, modals, buttons, keyboard shortcuts, themes
4. Confirm zero console errors and zero visual defects

## Step 3: MCP Server Live Testing

1. Discover available tools from the `<mcp_servers>` context block
2. Call relevant `cddm` MCP tools via `call_mcp_tool` for any modified functionality
3. Verify input schemas and response structures

## Step 4: Manual Diff Inspection

Review `git diff` output. Confirm zero hallucinated APIs, stubs, or broken edge cases.

## Step 5: Documentation Sync

```bash
bun scripts/check-docs.ts
```

Update docs in `docs/` and root as needed.

## Step 6: Version Sync, Commit, Gitea Push, PR & Merge

1. Bump and synchronize all 11 workspace manifests & `CHANGELOG.md`: `bun scripts/version.ts` (or `vp run version:bump`), and verify with `bun scripts/version.ts --check-pr`
2. Commit with Conventional Commits referencing the primary Gitea issue (`Fixes #<gitea-id>`)
3. Push to `origin` (Gitea) (never use `--no-verify`), using strictly ONE canonical branch (`feat/issue-<num>-<desc>`). Do NOT push manually to `github`—Gitea automatically replicates all branches and commits to GitHub via server-side push mirror (`sync_on_commit: true`).
4. Open primary Pull Request via forge-client MCP (`gitea_create_pr` or `forge-client pr create`), and include `Fixes #<id>` (the issue is mandatory; milestones are optional and never required).
5. Verify CI quality gate via forge-client MCP (`gitea_wait_for_ci_gate` or `gitea_get_commit_statuses`). Never bypass CI gates (`--no-verify` or manual fast-forwards are strictly prohibited).
6. Merge PR via forge-client MCP (`gitea_merge_pr` or `forge-client pr merge <id> --delete-branch`) to ensure auto-closure of issues, remote branch deletion, and clean UI state. Merging a bumped PR into `main` automatically triggers the `auto-tag-release` CI workflow on Gitea to cut tag `vX.Y.Z` and publish the release.
7. Release Asset Whitelist, Dynamic Variables & Multi-App Distribution: In release workflows, release download assets are strictly compiled binaries (`.tar.gz`, `.zip`, `.vsix`) and `SHA256SUMS.txt`. All publishers, repository targets, and secrets are resolved dynamically from VCS variable/secret stores (`vars.*`, `secrets.*`) with `.env` or `git remote origin` as fallback. Package manager manifests (`.rb`, `.json`, WinGet v1.9.0 multi-file `.yaml`) are dynamically pruned to built targets in `SHA256SUMS.txt`, verified for non-zero SHA-256 digests and HTTP 200 reachability, and dispatched to central, multi-app repositories (`homebrew-tap`, `scoop-bucket`, `winget-pkgs`) via least-privilege SSH deploy keys. All secrets must be injected strictly via `env:` mapping with universal log masking (never `--token` CLI flags).
