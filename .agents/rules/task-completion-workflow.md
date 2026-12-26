---
trigger: model_decision
description: Mandatory 6-step post-task verification, browser UI check, MCP live test, doc sync, version bump, and PR merge sequence.
---

# Mandatory Task Completion Protocol

When any task is completed in this codebase, execute the following 6 steps in strict sequential order before concluding. Prior to starting any new issue or branch, ALWAYS perform Step 0.

## Step 0: Pre-Task CI Health Audit (MANDATORY)

Before starting a new issue or creating a branch, inspect recent workflow runs via `vcs_list_runs` (`limit: 10`) and `vcs_list_jobs` covering `main`, release tags, and scheduled maintenance workflows (such as Renovate). Never ignore failing runs from prior work—either remediate the failure first or file/link a tracked Gitea SSoT issue before proceeding.

## Step 1: Automated Verification Suite

Run `vp run verify` (or `bun scripts/verify.ts`). Inspect the output and confirm every dynamically discovered check passes with zero errors and zero warnings.

## Step 2: Interactive Browser UI/UX Verification

For frontend or user-facing changes, spawn a `/browser` subagent in Chrome to interactively verify the WebUI at `http://localhost:3000`. Exercise all pages, modals, buttons, keyboard shortcuts, themes, and responsive states. Confirm zero console errors and zero visual defects.

## Step 3: MCP Server Live Testing

Dynamically discover available `cddm` MCP tools from the `<mcp_servers>` context block or by listing schema files in the MCP configuration directory. Call relevant tools corresponding to modified functionality. Verify input schemas, response structures, and error codes.

## Step 4: Manual Diff and Semantic Inspection

Review `git diff` output. Verify zero hallucinated APIs, partial stubs, placeholder mocks, or broken edge cases.

## Step 5: Living Documentation & Test Matrix Synchronization

Whenever tests are added, modified, renamed, or moved, run `bun scripts/sync-feature-matrix.ts` to dynamically regenerate and synchronize [`docs/FEATURE_MATRIX.md`](../../docs/FEATURE_MATRIX.md).
Then run `bun scripts/check-docs.ts` to validate full documentation integrity, link resolution, and zero-drift verification across all markdown files. Update all relevant documentation in `docs/` and root to reflect the exact state of the codebase.

## Step 6: Version Sync, Conventional Commit, Gitea Push, PR & Merge

1. **Version Bump & Manifest Sync**: Run `bun scripts/version.ts` (or `vp run version:bump`) to idempotently bump the workspace SemVer from Conventional Commits since the latest tag and synchronize all workspace manifests + `CHANGELOG.md`. Verify with `bun scripts/version.ts --check-pr`.
2. **Conventional Commit**: Commit using strict Conventional Commits referencing the primary Gitea issue (`Fixes #<gitea-id>`).
3. **Gitea Push (Sole Push Target)**: Push to `origin` (Gitea: `https://git.gt-web-dev.com/gt-dev/cddm.git`) without bypassing Git hooks (`--no-verify` is forbidden), using strictly ONE canonical branch name (`feat/issue-<num>-<desc>`). Do NOT push manually to `github`—Gitea automatically replicates all branches, commits, and tags to GitHub via server-side push mirror (`sync_on_commit: true`).
4. **Issue Acceptance Criteria Checklist Audit & Primary PR**: Before opening or merging any PR, inspect every linked closing issue via `vcs_get_issue` (`detail: "full"`) and check off genuinely satisfied `- [ ]` items (`- [x]`) via `vcs_update_issue`. Open the primary Pull Request via `vcs-mcp` (`vcs_create_pr` or `forge-client pr create`) merging into `main`, including `Fixes #<id>` (milestones are optional).
5. **Verify CI Quality Gate**: Monitor and verify CI gate status using `vcs-mcp` (`vcs_watch` bounded `<= 150s` MCP / `<= 300s` CLI, plus `vcs_list_jobs`). Never bypass CI gates (`--no-verify` or manual fast-forwards are strictly prohibited).
6. **API-Driven Merge & Automated Tag Release**: Conclude the PR merge via `vcs-mcp` (`vcs_merge_pr` with `delete_branch: true` or `forge-client pr merge <id> --delete-branch`) to register the PR as `merged: true`, auto-delete the remote branch, and automatically close the linked issue. Upon merge to `main`, Gitea Actions (`auto-tag-release` in `.gitea/workflows/auto-tag-release.yaml`) automatically tags `vX.Y.Z` and triggers the release build pipeline.
7. **Post-Merge Release Pipeline Verification (MANDATORY)**: A release-bumping issue or PR is NOT complete at PR merge. Monitor `auto-tag-release` AND `Gitea Release & Distribution Publishing` (`release.yaml`) using bounded `vcs_watch` (`<= 300s`) windows and `vcs_list_jobs` until all release jobs settle green (`conclusion: "success"`) and verify the Gitea + GitHub release assets are live. If any post-merge release job fails, diagnose and remediate it immediately before closing or starting the next task.
8. **Release Asset Whitelist, Dynamic Variables & Multi-App Distribution**: In release workflows, release download assets are strictly compiled binaries (`.tar.gz`, `.zip`, `.vsix`) and `SHA256SUMS.txt`. All publishers, repository targets, and secrets are resolved dynamically from VCS variable/secret stores (`vars.*`, `secrets.*`) with `.env` or `git remote origin` as fallback. Package manager manifests (`.rb`, `.json`, WinGet v1.9.0 multi-file `.yaml`) are dynamically pruned to built targets in `SHA256SUMS.txt`, verified for non-zero SHA-256 digests and HTTP 200 reachability, and dispatched to central, multi-app repositories (`homebrew-tap`, `scoop-bucket`, `winget-pkgs`) via least-privilege SSH deploy keys. All secrets must be injected strictly via `env:` mapping with universal log masking (never `--token` CLI flags).
