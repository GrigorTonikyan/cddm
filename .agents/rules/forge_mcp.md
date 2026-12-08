---
description: Workspace Integration Rule - Dual-MCP Topology, VCS SSoT & Troubleshooting Hierarchy
trigger: model_decision
---

# Workspace Integration Rule: Dual-MCP Topology, VCS SSoT & Troubleshooting Hierarchy

> [!IMPORTANT]
> **STANDARDIZED DUAL-MCP & 4-TIER BOUNDARY ENFORCEMENT MANDATE**:
> Never use ad-hoc SSH connections, raw `midclt`, legacy bridge scripts, or raw curl calls when managed MCP servers and CLIs apply:
>
> 1. **`gitea-mcp`** (`gt-dev/forge-client`, CLI: `forge-client gitea|issue|pr|milestone|release|label|security|version`): Multi-provider VCS, Gitea Enterprise SSoT, Actions CI/CD observability, webhooks, secrets, PRs, issues, releases, and SemVer lifecycle. (Isolated from Hypervisor).
> 2. **`forge-mcp`** (`gt-dev/infra`, CLI: `infra truenas|coolify|infisical|infra`): TrueNAS SCALE hypervisor, ZFS storage, VMs, Netdata, `p01/infra` vault backups, and Coolify infrastructure wiring. (Isolated from VCS).
> 3. **Coolify Official MCP** (`/mcp`, `infra coolify`): Staging and production application deployments and routing.

## 4-Tier Troubleshooting Boundary Hierarchy (STRICT MANDATE)

- **Tier 1 (Local Workspace)**: Debug locally first (`vp check`, `vp test`, `uv run --no-sync pytest`).
- **Tier 2 (VCS & CI/CD Observability — `gitea-mcp`)**: Inspect CI runs, merge gates, and job logs strictly via `gitea-mcp` (`gitea_list_workflow_runs`, `gitea_get_workflow_run`, `gitea_get_job_logs`, `gitea_get_workflow_run_logs`, `gitea_list_artifacts`, `gitea_download_artifact`, `gitea_runner_status`) or `forge-client gitea runs|run|jobs|job-logs|artifacts|runners`.
- **Tier 3 (PaaS Runtime — `coolify-mcp`)**: Query Coolify only for live deployed application runtime or Traefik routing issues.
- **Tier 4 (Hypervisor — `forge-mcp`)**: **STRICT ISOLATION**: Never probe TrueNAS containers (`truenas_app_*`, `truenas_vm_*`) when debugging repository or CI issues.

## Private Package Registry Access

- **NPM & Bun Registry**: `https://git.gt-web-dev.com/api/packages/gt-dev/npm/` (`@gt-dev/forge-client`, `@gt-dev/gitea-mcp`)
- **Python PyPI Registry**: `https://git.gt-web-dev.com/api/packages/gt-dev/pypi/simple` (`forge-client`, `gt-infra`)

## Standard Tool & CLI Mapping

| Target System                   | Prohibited Legacy Pattern                    | Required Server / CLI                                                                                          |
| :------------------------------ | :------------------------------------------- | :------------------------------------------------------------------------------------------------------------- |
| **TrueNAS Compose Apps**        | `ssh ... midclt call app.compose.*`          | `forge-mcp`: `truenas_app_list`, `truenas_app_status`, `truenas_app_update`, `truenas_app_upgrade`             |
| **Container / VM Exec**         | `ssh ... docker exec`, `ssh dev@<vm_ip>`     | `forge-mcp`: `truenas_app_exec`, `truenas_vm_exec` (QEMU Guest Agent, no SSH) / `infra truenas`                |
| **ZFS Storage**                 | `ssh ... zfs snapshot/list`                  | `forge-mcp`: `truenas_storage_snapshot`, `truenas_storage_datasets`                                            |
| **Coolify PaaS**                | Direct curl to Coolify API / `mcp-bridge.py` | Official Coolify MCP (`/mcp`) / `forge-mcp`: `coolify_*` / `infra coolify`                                     |
| **CI/CD Actions Observability** | Probing TrueNAS host / runner containers     | `gitea-mcp`: `gitea_list_workflow_runs`, `gitea_get_job_logs`, `gitea_wait_for_ci_gate` / `forge-client gitea` |
| **VCS Defect & Issue Tracking** | Manual curl to `git.gt-web-dev.com`          | `gitea-mcp`: `gitea_report_bug`, `gitea_create_issue`, `gitea_list_issues` / `forge-client issue`              |
| **Pull Requests & Merges**      | Manual web UI / ad-hoc scripts               | `gitea-mcp`: `gitea_create_pr`, `gitea_merge_pr`, `gitea_wait_for_ci_gate` / `forge-client pr`                 |
| **Releases, Labels, Secrets**   | Manual UI / `git` creds in URLs              | `gitea-mcp`: `gitea_*release*`, `gitea_*label*`, `gitea_*secret*`, `gitea_*mirror*` / `forge-client`           |
| **Workspace SemVer**            | Manual version edits across files            | `forge-client version get                                                                                      | bump | next | check | check-pr`/`forge-mcp`: `forge_version_*` |

## Enforcement Directives

1. **Zero Ad-Hoc Scripts**: Never create throwaway scripts for VCS, CI, TrueNAS, or Coolify automation; use `vpx ./scripts/<file>.ts` or `uv run` for permanent workspace tooling.
2. **Issue-Driven Development**: Link all changes to Gitea SSoT issues (`Fixes #<id>`) via `forge-client issue branch` and `gitea_create_pr`.
3. **Zero Plaintext Secrets or Credentials in URLs**: Never embed tokens in URLs or CLI arguments; use `Authorization` headers, `GIT_CONFIG_COUNT`, stdin/env flags, and `gitleaks`.
4. **Strict Merge Gate**: Never merge a PR until all CI checks report green `success` (`gitea_wait_for_ci_gate`).
5. **Mandatory Version Bumping**: Run `forge-client version bump` before opening a PR (`forge-client version check-pr`).
