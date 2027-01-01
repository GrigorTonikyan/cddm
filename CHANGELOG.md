# Changelog

All notable changes to **CDDM** (_Code De-Duplication Meister_) will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [4.16.15] - 2027-01-01

### Bug Fixes

- **deps**: align tests/e2e Bun 1.5.0, release Node 26 LTS, and refresh lockfiles (Fixes #394) (`a2e5908`)

## [4.16.14] - 2027-01-01

### Bug Fixes

- **deps**: execute full dependency upgrade wave and harden Renovate config (Fixes #392) (`22c88b4`)

## [4.16.13] - 2027-01-01

### Bug Fixes

- **ci**: resolve Renovate Docker registry auth and Cargo.lock update warnings (Fixes #388) (`c21105d`)

## [4.16.12] - 2027-01-01

### Bug Fixes

- **ci**: eliminate Renovate lookup failures and invalid setup-toolchains inputs (Fixes #384) (`d0c42ec`)

## [4.16.11] - 2027-01-01

### Bug Fixes

- **ci**: run publish-container on DinD-enabled ubuntu-latest-12-cores runner (Fixes #382) (`e1cf2fb`)

## [4.16.10] - 2027-01-01

### Bug Fixes

- **ci**: reuse prebuilt Linux binaries in container release and harden Cargo publish (Fixes #379) (`7d03c57`)

## [4.16.9] - 2026-12-30

### Bug Fixes

- **dead-code**: recognize TS/JS export default and Next.js framework entrypoints (Fixes #355) (`83db486`)

### Tooling & Maintenance

- **deps**: update node.js to 91800df (`b08db64`)
- **deps**: update git.gt-web-dev.com/gt-dev/playwright-runner:v1.66.1 docker digest to 1440ce7 (`8b5d45b`)
- **ci**: retire bun-node-alpine-ci workaround and pre-#77 mirror step (Fixes #374) (`7f29ca8`)

## [4.16.8] - 2026-12-27

## [4.16.7] - 2026-12-26

## [4.16.6] - 2026-12-26

## [4.16.5] - 2026-12-26

### Performance Improvements

- **release**: enable ThinLTO/strip, stabilize xwin cache, unblock runners (`f972fad`)

### Tooling & Maintenance

- **deps**: update github/codeql-action digest to 107d1be (`e8f5169`)
- **deps**: update debian:bookworm-slim docker digest to 8fc2319 (`025d9f5`)

## [4.16.4] - 2026-12-19

### Tooling & Maintenance

- **deps**: update debian:bookworm-slim docker digest to e67eeea (`bf98ecb`)
- **deps**: update dtolnay/rust-toolchain digest (`bf7bae2`)
- **deps**: update actions/setup-node digest to 49933ea (`866f352`)
- **deps**: pin dependencies (`cb524a0`)

## [4.16.3] - 2026-12-19

## [4.16.2] - 2026-12-18

## [4.16.1] - 2026-12-18

## [4.16.0] - 2026-12-09

### Features

- **release**: mirror Gitea releases and existing artifacts to GitHub (Fixes #346) (`c984eb9`)

### Bug Fixes

- **registry**: remove strict-ssl=false and add TLS bypass CDDM rule (`f3e5e05`)

### Tooling & Maintenance

- **release**: bump version to 4.15.1 and sync manifests (`d581d84`)
- **docs**: sync stale docs and optimize .agents rule triggers (`7b879f5`)

## [4.15.1] - 2026-12-08

### Bug Fixes

- **registry**: remove strict-ssl=false and add TLS bypass CDDM rule (`f3e5e05`)

### Tooling & Maintenance

- **docs**: sync stale docs and optimize .agents rule triggers (`7b879f5`)

## [4.15.0] - 2026-12-08

### Features

- **projection**: enforce agent-first compact projections and byte budgets (`d5c0383`)

### Tooling & Maintenance

- **workflow**: migrate workspace rules and CLI refs to forge-client and infra (`ad76b5b`)

## [4.14.0] - 2026-11-27

### Features

- **policy**: add native quality gates, dead-code fail gates, scan policy, and anchored globs (`67da59b`)

## [4.13.1] - 2026-11-26

### Bug Fixes

- **policy**: traverse hidden dot-directories in prohibited pattern and zero-emoji checks (`b6548fc`)

## [4.13.0] - 2026-11-26

### Features

- **policy**: add native max_file_lines budgets and test-inclusion flags (Fixes #328) (`3500918`)

### Bug Fixes

- **workflow**: align init gitea template and add --output to scan/diff (Fixes #329) (`22719c0`)

### Tooling & Maintenance

- **release**: bump version to v4.12.2 (`a947409`)

## [4.12.2] - 2026-11-23

### Bug Fixes

- **workflow**: align init gitea template and add --output to scan/diff (Fixes #329) (`22719c0`)

## [4.12.1] - 2026-11-22

### Bug Fixes

- **core**: remove test patterns from DEFAULT_IGNORE_PATTERNS and honor --no-ignore-tests (`448e009`)

### Tooling & Maintenance

- **ci**: migrate builtin:checkout to self:gt-dev/actions/checkout@v1 (`1899087`)

## [4.12.0] - 2026-11-16

### Features

- **ecosystem**: add benchmarks, demos, MCP manifests, and adoption docs (`cc29674`)

## [4.11.0] - 2026-11-16

### Features

- **distribution**: verify Windows package manager consumption and MCP turnkey setup (`f1e954f`)

## [4.10.5] - 2026-11-16

### Tooling & Maintenance

- **security**: add Renovate, cargo-deny policy, CODEOWNERS, and signed tags (`b8917b5`)

## [4.10.4] - 2026-11-16

### Bug Fixes

- **ci**: isolate gt-dev/actions#47 YAML parse failure in release.yaml (`aaebb46`)
- **release**: verify release channels, harden installers & npm, add OIDC (`bdaf6ec`)

### Tooling & Maintenance

- **release**: bump version to v4.10.4 (`4fd8c3b`)

## [4.10.3] - 2026-11-16

### Bug Fixes

- **packaging**: prune unbuilt targets and enforce WinGet v1.9.0 (`56d2df1`)

## [4.10.2] - 2026-11-16

### Bug Fixes

- **docker,ci**: use inline BuildKit cache-mode on native DinD driver (`5a51ef6`)

## [4.10.1] - 2026-11-16

### Performance Improvements

- **ci**: optimize CI/CD pipelines, container builds, and runner caching (`940b58c`)

## [4.10.0] - 2026-11-12

### Features

- **ci**: automate Gitea Cargo Registry and crates.io OIDC publishing (`872552b`)

## [4.9.3] - 2026-11-12

### Bug Fixes

- **release,packaging**: build Windows MSVC binaries and publish Gitea Cargo crates (Fixes #316) (`124c496`)

## [4.9.2] - 2026-11-10

### Tooling & Maintenance

- **governance**: enforce dynamic VCS variables, multi-app repos, and Forge SSoT (`e42986f`)

## [4.9.1] - 2026-11-10

## [4.9.0] - 2026-11-09

### Features

- **release**: unify lockstep SemVer engine and automate tag releases (Fixes #301) (`569db35`)
- **policy**: forbidden files, SSoT sync, and route docs rules (Fixes #298) (`0e6009a`)
- **policy**: prohibited patterns, token budgets & zero-emojis (Fixes #294) (`78f21b2`)

### Documentation

- **governance**: require issues for every change, make milestones optional (`de5d458`)
- **governance**: require milestones on issues only, not PRs (`c64ac69`)

### Tooling & Maintenance

- **deps-docs**: audit docs, rules, skills, and upgrade deps (Fixes #296) (`e5be78d`)
- **docs**: audit and synchronize docs, rules, skills, and deps (`958566e`)
- **webui**: mock localStorage in storage-adapter test for Node 26 compatibility (`db62b56`)
- **build**: tune cargo dev profile to reduce build artifact footprint (`6fd2ed7`)

## [4.8.0] - 2026-10-16

### Features

- **parity**: wire TUI views to live scan data and expand parity gate to 33 MCP tools (`58f0166`)

### Bug Fixes

- **webui**: resolve policy evaluate payload, suppression persistence, and editor navigation (`1d6438b`)
- **mcp**: resolve schema mismatches and heal occurrences resolution (`1065fd1`)
- **ci**: harmonize release workflow with internal composite actions and REGISTRY_TOKEN (`79507c2`)

## [4.7.0] - 2026-10-08

### Bug Fixes

- **e2e**: align cluster card sandbox button locator in navigation-coverage (#278) (`22dda3c`)
- **tooling**: ignore binary package archives and packaging directories in check-no-emojis (`0b91eb9`)

## [4.6.0] - 2026-10-08

### Features

- **e2e**: implement exhaustive top-level navigation and discoverability matrix (`4292cef`)

### Bug Fixes

- **e2e**: specify exact button matching to resolve Playwright strict mode violation (#269) (`0df426c`)
- **e2e**: align modal window titles and eliminate dismissal race conditions (#269) (`835a776`)
- **e2e**: robust live watch accessibility label and timeout for E2E acceptance (`02d20b2`)
- **tests**: mandate uninitialized default-state tests for all WebUI modals (Fixes #268) (`1be8142`)
- **tooling**: replace hardcoded WEBUI_MODALS_CATALOG with dynamic discovery (`8508df1`)
- **tooling**: enforce real React component and navigation verification (`094164a`)
- **webui**: elevate dead code detection into first-class studio mode (`61791d5`)
- **engine**: deduplicate AST symbol extraction and file metadata handlers (Fixes #264) (`5b83307`)
- **webui**: unify scan parameters, engine tuning, and hooks into centralized configurations studio (`030c6ec`)
- **webui**: elevate refactor sandbox to studio mode (`3cce082`)
- **webui**: implement integrated code editor mode with split diff viewer and workspace file editing (`bf42534`)

## [4.5.0] - 2026-10-05

### Features

- **ci**: separate mcp and e2e jobs, configure playwright, and ban suppression (`9da94af`)
- **tooling**: add branch protection inspection and status context sync to CI monitor (`eae50c0`)

### Bug Fixes

- **tests**: gracefully skip mcp live audit when cddm-mcp binary is absent (`d5b6dae`)
- **ci**: use modern internal artifact actions and increase e2e timeout (`4b97b48`)
- **workspace**: exclude tests/e2e from setup-deps to avoid duplicate playwright module (`24fdf2e`)
- **workspace**: full prod build on vp run build and turnkey vp install (`9d11943`)

### Performance Improvements

- **ci**: optimize playwright e2e gate, modernize container auth, and tune runner placement (`88688f7`)
- **scripts**: optimize clean engine path size calculation and prevent test timeout (`843e5d5`)
- **ci**: modernize pipeline with parallel stages and optimize vite hooks (`a9be349`)

### Documentation

- **matrix**: synchronize feature matrix dynamic test suite counts (`e2cc037`)

### Tooling & Maintenance

- **env**: configure DEBIAN_FRONTEND=noninteractive across all CI workflow steps (`0411d04`)
- **rust**: route rust-ci to ubuntu-latest runner and enhance ci monitor with runner observability (`50a9b8d`)
- **mcp**: scope extract-shared-module cluster_id test to avoid timeout (`75f79d0`)
- **docs**: synchronize README, wiki data, and test assertions (`65a5a27`)

## [4.4.0] - 2026-09-27

### Features

- **cli**: add shell completion generator for bash, zsh, fish, and powershell via clap_complete (`330d539`)
- **telemetry**: expose Prometheus /metrics endpoint on Axum WebUI server (`43b50a6`)
- **telemetry**: add tracing-opentelemetry distributed tracing exporter (`a76eb76`)

## [4.3.0] - 2026-09-27

### Features

- **mcp**: implement MCP Apps capability for interactive UI refactoring widgets (`1126663`)
- **mcp**: upgrade protocol to 2026-07-28 and implement Tasks framework (#231) (`3345248`)

## [4.2.0] - 2026-09-27

### Features

- **ai**: support streaming SSE token diff generation for AI refactor surgeon (#229) (`510995a`)
- **ai**: update AI model catalog to Gemini 3.8 and Claude 3.7 / 4.0 (#230) (`80fcd61`)
- **ai**: replace blocking curl subprocess with async reqwest client (#228) (`05c49a6`)
- **ci**: standardize on Gitea CI/CD SSoT and runner 4.0.0 (`9696f83`)

### Bug Fixes

- **test**: guard against non-array giteaFetch response in milestone release test (`23a6564`)
- **test**: configure default token placeholder in gitea-client for offline tests (`c3dd0cc`)
- **ci**: scope container publishing to main branch and configure registry token authentication (`ea895cd`)
- **watcher**: filter inotify events to ignore file reads and access time metadata (`f5deab8`)
- **e2e**: replace networkidle with domcontentloaded and ignore test artifacts in watcher (`e9ae2fc`)
- **ci**: resolve playwright module resolution and delegate webui e2e runner to root (`696d3a4`)
- **ci**: configure node tls rejection and system ca for artifact upload (`ecce4e9`)
- **ci**: provide prebuilt cddm binary to webui e2e test runner (`3c6c8e3`)

### Refactoring

- **vcs**: migrate workspace VCS operations and governance rules to Forge MCP (`d2ce3c8`)

### Tooling & Maintenance

- **docs**: synchronize workspace documentation, rules, skills, and references (`619918a`)
- **ci**: migrate to global gitea-ci-cd SSoT skill (`7691be0`)
- **infra**: configure private package registry and boundary rules (`52dbc6b`)

## [4.1.0] - 2026-09-15

### Features

- **infra**: enforce vite-plus toolchain, modular docker registry, and quality gate (`7bdba3d`)
- **release**: enforce rich release notes with changelog and MCP highlights (`17f66b4`)

## [4.0.1] - 2026-09-08

### Bug Fixes

- **test**: resilient milestone release engine test when no open issues exist (`b96c501`)

### Tooling & Maintenance

- **toolchain**: migrate workspace to rustc 1.100.0-nightly and update deps (`dd0f4aa`)

## [4.0.0] - 2026-09-08

### Features

- **hub**: federation hub remote peering protocol and distributed cache sync (`16217ea`)

### Performance Improvements

- **simd**: implement AVX-512 acceleration and parallel clone merger (`f3efd71`)
- **neural**: implement SQ8 vector quantization and HNSW search (Fixes #8) (`04f45fe`)

## [3.5.0] - 2026-09-07

### Bug Fixes

- **ci**: prevent runner OOM during release compilation and webui vitest execution (`2518fe7`)

### Performance Improvements

- **ci**: optimize pipeline with prebuilt artifacts, happy-dom & scoped mcp (#165) (`335e600`)
- **ci**: optimize pipeline with prebuilt artifacts, happy-dom & scoped mcp (`6da0ec8`)

### Tooling & Maintenance

- **ci**: route rust and release builds to highperf runner with 4 jobs (#159) (`9c9b308`)
- **ci**: route rust and release builds to highperf runner with 4 jobs (`67660d3`)

## [3.5.0] - 2026-09-07

### Bug Fixes

- **ci**: prevent runner OOM during release compilation and webui vitest execution (`2518fe7`)

### Performance Improvements

- **ci**: optimize pipeline with prebuilt artifacts, happy-dom & scoped mcp (#165) (`335e600`)
- **ci**: optimize pipeline with prebuilt artifacts, happy-dom & scoped mcp (`6da0ec8`)

### Tooling & Maintenance

- **ci**: route rust and release builds to highperf runner with 4 jobs (#159) (`9c9b308`)
- **ci**: route rust and release builds to highperf runner with 4 jobs (`67660d3`)

## [3.4.0] - 2026-09-07

### Features

- **governance**: implement automagic milestone release engine (`1aa7ce6`)
- **core**: auto-detect Bun, pnpm, Python uv and Go monorepo ecosystems (`0accecf`)
- **tooling**: add permanent Gitea CI monitor script and governance rule (`52e0311`)

### Bug Fixes

- **core**: default cache database to OS user cache directory (`c7122da`)
- **core**: filter closing braces and punctuation from unreachable block dead code (`fe68a2f`)
- **webui**: remove high-memory typeAware from linter config (`1441ad7`)
- **ci**: resolve emoji policy failure and codify protected branch PR governance (`28dcd76`)
- **scripts**: protect source code directories from clean deletion (`61c491c`)

### Performance Improvements

- **ci**: optimize compilation memory footprint and sequence pipeline jobs (`d4a18fc`)

### Documentation

- **readme**: fix KaTeX LaTeX underscore rendering error in DRY health formula (`79e19b3`)

### Tooling & Maintenance

- **templates**: add comprehensive Gitea issue forms and enforce GitHub mirror redirection (`8e5b341`)
- **github**: configure downstream mirror routing templates and README notice (`b871b98`)

## [3.3.0] - 2026-09-02

### Features

- **dead-code**: cross-repository dead code & call-graph reachability tracer (#27) (`6ecc4d2`)
- **dead-code**: implement cross-repository reachability tracer (`1ed2e32`)
- **core**: automated dead clone cluster pruning & safe deletion synthesizer (#134) (`f1b3d6f`)
- **clean**: enhance workspace cleanup engine with Windows resilience and target discovery (`c91f0ac`)
- **ci**: implement Gitea portal content populator and complete documentation sync (`3830d9e`)
- **webui**: React 19 Feature-Sliced Studio with Monaco diff visualizer (`aeff948`)
- **mcp**: Model Context Protocol server with 27 tools and dynamic discovery (`8f08de7`)
- **ai-surgeon**: automated AST clone cluster refactoring surgeon [EP-35] (#13) (`4bdd9a4`)
- **ai-surgeon**: automated AST clone cluster refactoring surgeon [EP-35] (`2903f1d`)
- **hub**: federation hub and multi-repository clone correlation matrix [EP-36] (#14) (`65aa1c8`)
- **hub**: federation hub and multi-repository clone correlation matrix [EP-36] (`d66f5ea`)

### Bug Fixes

- **ci**: configure memory-safe Cargo build limits and add E2E quality validation (#135) (`2e9e937`)
- **ci**: ensure CLI binary is compiled before dogfooding scan (`e9929a6`)
- **ci**: configure memory-safe Cargo build limits and add E2E quality validation (`dbc66eb`)
- **webui**: resolve form field accessibility labels and id attributes (`22d4e18`)
- **engine**: fix Type-4 semantic clone detection and 4-pillar parity (`ebff82f`)

### Documentation

- integrate planning and contribution docs into Gitea SSoT lifecycle (`64c946c`)
- **rfc**: update AI refactor surgeon RFC with issue #6 and v1.11.0 milestone (`01d1a50`)
- **rfc**: update federation hub RFC with issue #7 and v1.11.0 milestone (`ac32f2b`)

### Tooling & Maintenance

- **governance**: enforce Gitea as primary SSoT and codify issue-release lifecycle (#18) (`52d2bb7`)
- **governance**: codify issue-to-release lifecycle and API merge standards (`66f8cbe`)
- **governance**: enforce Gitea as primary SSoT and GitHub as mirror (`99e382b`)
- **release**: v1.10.0 (`e4466c4`)
- **scripts**: enforce strict TS and zero bypasses for PR 15 (`649e4bd`)
- **gitea**: automated Gitea Actions CI/CD matrix and cross-compilation (`1ba81df`)

## [3.2.0] - 2026-09-01

### Features

- **clean**: enhance workspace cleanup engine with Windows resilience and target discovery (`c91f0ac`)
- **ci**: implement Gitea portal content populator and complete documentation sync (`3830d9e`)
- **webui**: React 19 Feature-Sliced Studio with Monaco diff visualizer (`aeff948`)
- **mcp**: Model Context Protocol server with 27 tools and dynamic discovery (`8f08de7`)
- **ai-surgeon**: automated AST clone cluster refactoring surgeon [EP-35] (#13) (`4bdd9a4`)
- **ai-surgeon**: automated AST clone cluster refactoring surgeon [EP-35] (`2903f1d`)
- **hub**: federation hub and multi-repository clone correlation matrix [EP-36] (#14) (`65aa1c8`)
- **hub**: federation hub and multi-repository clone correlation matrix [EP-36] (`d66f5ea`)

### Bug Fixes

- **webui**: resolve form field accessibility labels and id attributes (`22d4e18`)
- **engine**: fix Type-4 semantic clone detection and 4-pillar parity (`ebff82f`)

### Documentation

- integrate planning and contribution docs into Gitea SSoT lifecycle (`64c946c`)
- **rfc**: update AI refactor surgeon RFC with issue #6 and v1.11.0 milestone (`01d1a50`)
- **rfc**: update federation hub RFC with issue #7 and v1.11.0 milestone (`ac32f2b`)

### Tooling & Maintenance

- **governance**: enforce Gitea as primary SSoT and codify issue-release lifecycle (#18) (`52d2bb7`)
- **governance**: codify issue-to-release lifecycle and API merge standards (`66f8cbe`)
- **governance**: enforce Gitea as primary SSoT and GitHub as mirror (`99e382b`)
- **release**: v1.10.0 (`e4466c4`)
- **scripts**: enforce strict TS and zero bypasses for PR 15 (`649e4bd`)
- **gitea**: automated Gitea Actions CI/CD matrix and cross-compilation (`1ba81df`)

## [1.9.0] - 2026-08-30

### Features

- **arch**: enhance core parser pool, treemap hook, ast memo and mcp (`703f98d`)
- **architecture**: integrate unified workspace service and incremental query engine (`9959bd8`)
- **timeline**: implement multi-branch clone drift matrix and webui lazy code splitting (`6bf1fa4`)
- **engine**: complete 4-pillar parity, chrome uiux verification, mcp tests, and modular refactoring (`6c934b9`)
- **detector**: add type-3 clone detection toggle and deduplicate core engine (`4ea9daa`)
- implement federation hub, coverage correlation, and neural clones (`4c18281`)
- **overlap**: add algorithm overlap detector and benchmark synthesis (`584064c`)
- **extract**: implement polyglot unit test synthesizer with 4-pillar parity [EP-34] (`83fd783`)
- **extract**: implement polyglot AST rewriters and multi-language shared module extraction (EP-33) (`cb87923`)
- **scripts**: use 100% native Bun.file, Bun.Glob, and zero node:fs in matrix generator (`e67ab73`)
- **scripts**: use native Bun.Glob and eliminate node:path in test matrix generator (`4251eef`)
- **scripts**: enforce Bun-only runtime, native APIs, and policy (`73030f6`)
- **tests**: enforce universal test architecture, 1:1 MCP suites, and parity (`3382ee3`)
- **extract**: implement automated shared module and crate extraction (EP-31) (`0804a76`)
- **watch**: implement live watch daemon and real-time studio sync (`275d744`)
- **semantic**: cross-language semantic matching, hybrid embeddings, and polyglot explorer (`2093ab7`)
- **vscode**: add embedded webview studio, activity bar dashboard and vsix packager (`847cfd0`)
- **studio**: add semantic graph visualizer, live watch sync, and polyglot ast refactor (`19e8c61`)
- **core**: implement ai surgeon, semantic graph, and cache packs (`331c493`)
- **core**: implement architectural boundary policy engine and polyglot expansion (`5fad2ba`)
- **core**: implement AST rewrite engine and test verification (`8aae9f2`)

### Bug Fixes

- **extract**: deduplicate manifest updaters and compact parity table (`8fe942f`)

### Performance Improvements

- **core**: multithread cross-language scan, add SIMD dot products and granular progress streaming (`4260e96`)

### Refactoring

- **query**: extract get_entry helper to eliminate memoization duplication (`9a7d041`)
- **core**: eliminate codebase duplication and enforce quality gate standard (`f94e68b`)
- **arch**: decompose monolithic modules and lock zero-grandfather policy (`5571ee4`)

### Tooling & Maintenance

- **scripts**: update package-vscode test and mcp timeouts (`f701296`)
- **mcp**: add 30s timeout to export-cache-pack test to prevent CI flakiness (`0a5e8fc`)
- **scripts**: add co-located tests for scripts/lib and package-distribution (`7afe805`)
- **mcp**: add multi-tool fidelity audit test suite and update feature matrix (`08d821b`)
- **e2e**: update cross-language explorer cutoff assertion in browser workflow spec (`ae0e889`)
- **engine**: deduplicate consensus helpers and enforce inline suppression in runner (`d8b28ab`)
- **e2e**: update playwright webserver cwd and conversation screenshot directory (`f9fb92f`)
- **e2e**: complete Playwright full-stack browser suite and optimize dogfooding scan (`db036e5`)

## [1.8.0] - 2026-08-30

### Features

- **arch**: enhance core parser pool, treemap hook, ast memo and mcp (`703f98d`)
- **architecture**: integrate unified workspace service and incremental query engine (`9959bd8`)
- **timeline**: implement multi-branch clone drift matrix and webui lazy code splitting (`6bf1fa4`)
- **engine**: complete 4-pillar parity, chrome uiux verification, mcp tests, and modular refactoring (`6c934b9`)
- **detector**: add type-3 clone detection toggle and deduplicate core engine (`4ea9daa`)
- implement federation hub, coverage correlation, and neural clones (`4c18281`)
- **overlap**: add algorithm overlap detector and benchmark synthesis (`584064c`)
- **extract**: implement polyglot unit test synthesizer with 4-pillar parity [EP-34] (`83fd783`)
- **extract**: implement polyglot AST rewriters and multi-language shared module extraction (EP-33) (`cb87923`)
- **scripts**: use 100% native Bun.file, Bun.Glob, and zero node:fs in matrix generator (`e67ab73`)
- **scripts**: use native Bun.Glob and eliminate node:path in test matrix generator (`4251eef`)
- **scripts**: enforce Bun-only runtime, native APIs, and policy (`73030f6`)
- **tests**: enforce universal test architecture, 1:1 MCP suites, and parity (`3382ee3`)
- **extract**: implement automated shared module and crate extraction (EP-31) (`0804a76`)
- **watch**: implement live watch daemon and real-time studio sync (`275d744`)
- **semantic**: cross-language semantic matching, hybrid embeddings, and polyglot explorer (`2093ab7`)
- **vscode**: add embedded webview studio, activity bar dashboard and vsix packager (`847cfd0`)
- **studio**: add semantic graph visualizer, live watch sync, and polyglot ast refactor (`19e8c61`)
- **core**: implement ai surgeon, semantic graph, and cache packs (`331c493`)
- **core**: implement architectural boundary policy engine and polyglot expansion (`5fad2ba`)
- **core**: implement AST rewrite engine and test verification (`8aae9f2`)

### Bug Fixes

- **extract**: deduplicate manifest updaters and compact parity table (`8fe942f`)

### Performance Improvements

- **core**: multithread cross-language scan, add SIMD dot products and granular progress streaming (`4260e96`)

### Refactoring

- **query**: extract get_entry helper to eliminate memoization duplication (`9a7d041`)
- **core**: eliminate codebase duplication and enforce quality gate standard (`f94e68b`)
- **arch**: decompose monolithic modules and lock zero-grandfather policy (`5571ee4`)

### Tooling & Maintenance

- **scripts**: add co-located tests for scripts/lib and package-distribution (`7afe805`)
- **mcp**: add multi-tool fidelity audit test suite and update feature matrix (`08d821b`)
- **e2e**: update cross-language explorer cutoff assertion in browser workflow spec (`ae0e889`)
- **engine**: deduplicate consensus helpers and enforce inline suppression in runner (`d8b28ab`)
- **e2e**: update playwright webserver cwd and conversation screenshot directory (`f9fb92f`)
- **e2e**: complete Playwright full-stack browser suite and optimize dogfooding scan (`db036e5`)

## [1.7.0] - 2026-08-24

### Features

- **policy**: implement architectural boundary isolation, zero-duplication critical zones, and clone limit policy engine via `.cddmrules.toml` (`cddm-core::policy`)
- **polyglot**: expand native Tree-sitter AST engine to 22 languages with Kotlin, Zig, Scala, Elixir, SQL, and Dockerfile parsers (`cddm-core::ast::parser`, `cddm-core::grammar`)
- **cli**: add `cddm rules init` and `cddm rules check` subcommands, plus `--rules` and `--enforce-policies` options to `scan`, `diff`, and `rules` commands
- **sarif**: map architectural policy violations to SARIF 2.1.0 rules (`CDDM_BOUNDARY`, `CDDM_ZERO_DUP`, `CDDM_LIMIT`) with counterpart `relatedLocations`
- **api**: expose `GET/POST /api/policy/rules` and `POST /api/policy/evaluate` Axum endpoints
- **lsp**: surface real-time architectural policy violation diagnostics in IDEs (`cddm-lsp::diagnostics`)
- **mcp**: add `cddm_check_policies` tool and `cddm://workspace/policies` resource to MCP server
- **webui**: integrate `PolicyRulesModal` Studio with active policy inspector, violation cards, and live `.cddmrules.toml` TOML editor
- **ci**: add Architectural Policy Violations table to PR/MR quality gate comments (`cddm-core::pr_comment`)

## [1.6.0] - 2026-08-24

### Features

- **ast-rewrite**: implement Tree-sitter AST-native parameter type inference and concrete syntax tree replacement engine (`cddm-core::ast::type_infer`, `cddm-core::ast::rewriter`)
- **import-resolver**: implement cross-module import statement synthesizer and deduplicator across 8 polyglot languages (`cddm-core::ast::import_resolver`)
- **verification**: implement closed-loop test suite verification runner with auto-detection for Cargo, Bun, NPM, Go, and Pytest (`cddm-core::refactor::verify_refactor_test_suite`)
- **cli**: add `--ast`, `--fn-name`, `--target-module`, `--apply-branch`, `--verify`, and `--test-cmd` flags to `cddm refactor`
- **api**: expose `POST /api/refactor/ast` and `POST /api/refactor/verify` Axum endpoints
- **mcp**: add `cddm_ast_refactor` and `cddm_verify_refactor` stdio JSON-RPC 2.0 tools
- **webui**: integrate AST-Native Rewrite tab and interactive test suite verification runner into `RefactorSandboxModal`

## [1.5.0] - 2026-08-24

### Features

- **polyglot**: expand native Tree-sitter AST engine from 9 to 16 languages with Ruby, PHP, Swift, Bash, Lua, JSON, and HTML parsers
- **ai**: implement AI-augmented refactoring prompt synthesizer and context exporter (`cddm refactor --prompt`, `POST /api/refactor/ai-prompt`, MCP tool `cddm_generate_ai_prompt`, WebUI Studio "Copy AI Prompt" action)
- **ci**: implement turnkey PR/MR Markdown quality gate comment generator with threshold compliance evaluation and clone rankings (`cddm comment`)
- **webui**: integrate one-click AI prompt generation into `RefactorSandboxModal` with clipboard status feedback

## [1.4.0] - 2026-08-24

### Features

- **suppression**: implement intelligent AST-aware suppression engine with `.cddmignore` glob rules, per-path threshold overrides, inline comment directives (`// cddm:ignore`, `/* cddm:ignore-start */`), and test/mock/generated file auto-detection
- **refactor**: implement interactive auto-refactor sandbox studio with customized function signatures, destination module placement, and transactional Git branch application (`gix`)
- **cli**: add `cddm ignore init` and `cddm ignore check` subcommands, plus `--cddmignore`, `--ignore-tests`, `--ignore-mocks`, and `--ignore-generated` flags
- **mcp**: add `cddm_check_suppression` and `cddm_apply_cluster_refactor` tools, and `cddm://workspace/suppressions` resource
- **webui**: add `SuppressionRulesModal` and `RefactorSandboxModal` with live parameter customization, colorized diff preview, and one-click Git branch deployment
- **timeline**: implement git duplication trends and turnkey ci generator (`da3ed61`)
- **lsp**: implement real-time language server engine and vscode extension (`14f7bdb`)
- **core**: implement live watch SSE sync, workspace patch application, and IDE deeplinks (`b917475`)
- **core**: add N-way clone graph clustering and multi-site deduplication synthesis (`b0735f9`)
- **core**: implement high-throughput zero-copy mmap and simd rolling hash vectorization (`d582f32`)

## [0.6.0] - 2026-08-24

### Features

- **core**: expand polyglot tree-sitter grammars and integrate ast merkle clone classifier (`964aeb7`)
- **core**: implement unified diff parser and atomic workspace patch applier
- **cli**: implement real-time live watch subcommand `cddm watch` with delta reporting
- **cli**: implement Server-Sent Events `/api/events` and patch application endpoint `/api/apply-patch`
- **webui**: implement live watch push sync, IDE protocol deeplinks, and direct refactor application

### Refactoring

- **webui**: implement modular atomic UI primitives and win2x window manager (`b551fd9`)

### Documentation

- update feature matrix, roadmap, and architecture for milestone v0.5.0 (`21d9de1`)

## [0.5.0] - 2026-08-23

### Features

- **webui**: implement atomic windowing system, diff viewer, duplication treemap, and refactor modal (`6142cc8`)

## [0.4.0] - 2026-08-23

### Features

- **core**: implement redb caching, git differential scans, and refactor advisor (`0d24083`)

## [0.3.0] - 2026-08-23

### Features

- **core**: implement SARIF exporter, refactor advisor, and MCP tools (`db8517d`)

### Tooling & Maintenance

- **vscode**: replace eslint extension with vite-plus extension pack (`5d2da2f`)

## [0.2.0] - 2026-08-23

### Features

- **scripts**: sync README badges and Cargo.lock on version bump (`83f324c`)
- **scripts**: add workspace clean and reset runners with full verification (`47ad3ee`)
- **tooling**: enforce zero-emoji policy and eradicate emojis across codebase (`c499090`)

### Bug Fixes

- **vscode**: remove duplicate flags from rust-analyzer extraArgs (`cdaf76f`)
- **ci**: enforce workspace-wide formatting in CI and configure markdownlint MD024 (`f300cab`)

### Documentation

- **agents**: add zero-downgrade dependency policy to prime directives (`e345352`)
- add comprehensive strategic roadmap, enhancement proposals, and active todo tracker (`27d108f`)

### Tooling & Maintenance

- **deps**: upgrade rust dependencies to latest versions preserving precision (`8c5f20a`)
- **cargo**: enforce missing_debug_implementations = deny workspace-wide (`37dfab5`)
- **deps**: update vitest to 4.1.11 in webui (`16d7dec`)
- **docs**: integrate doc integrity and roadmap sync into verification pipeline (`e333809`)

## [0.1.2] - 2026-08-23

### Features

- **mcp**: add `cddm-mcp` stdio JSON-RPC 2.0 server for AI coding agents
- **ast**: add Tree-sitter AST subtree hashing with Blake3 and filesystem watcher
- **webui**: embedded React 19 Studio WebUI served natively from Axum binary
- **blame**: in-process `gix` Git blame author annotation without subprocesses
- **core**: Winnowing M61 rolling hash clone detection engine in Rust 2024

### Bug Fixes

- merge overlapping clone pairs to prevent combinatorial explosion
- resolve Axum thread starvation and large DOM render freezing
- enforce strict typing in Zustand store and resolve floating promises

### Documentation

- comprehensive system architecture, API specifications, and feature matrix
- exhaustively verified requirements and performance benchmark tables

### Tooling & Maintenance

- unified workspace-wide toolchain with Vite Plus (`vp`) and TypeScript 7.0.2
- automated cross-platform Conventional Commits and Semantic Versioning engine
