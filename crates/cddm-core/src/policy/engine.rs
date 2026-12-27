#![forbid(unsafe_code)]

use super::budgets::{CompiledTokenBudget, evaluate_token_budgets_with_options};
use super::compiled::{CompiledBoundary, CompiledLimit, CompiledZeroDuplication};
use super::emoji::evaluate_zero_emoji_with_filter;
use super::eval::evaluate_scan_policies;
use super::forbidden_files::{CompiledForbiddenFile, evaluate_forbidden_files_with_filter};
use super::patterns::{CompiledProhibitedPattern, evaluate_prohibited_patterns_with_filter};
use super::quality_gates::{evaluate_quality_gates, validate_percentage};
use super::route_docs::evaluate_route_docs_policies_with_filter;
use super::sync::evaluate_sync_rules;
use crate::cache::find_workspace_root;
use crate::suppression::PathIgnoreFilter;
use crate::types::{
    DEFAULT_RULES_FILE, PolicyConfig, PolicyEvaluationOptions, PolicyEvaluationResult,
    RouteDocsPolicy, ScanResult, SyncRule, TokenBudgetRule,
};
use ignore::gitignore::GitignoreBuilder;
use std::path::Path;

/// Engine managing `.cddmrules.toml` architectural policy parsing, pattern compilation, and evaluation.
#[derive(Clone, Debug)]
pub struct PolicyEngine {
    /// Active policy configuration
    config: PolicyConfig,
    /// Compiled boundary matchers
    compiled_boundaries: Vec<CompiledBoundary>,
    /// Compiled zero duplication matchers
    compiled_zero_duplication: Vec<CompiledZeroDuplication>,
    /// Compiled limit matchers
    compiled_limits: Vec<CompiledLimit>,
    /// Compiled prohibited pattern matchers
    compiled_prohibited_patterns: Vec<CompiledProhibitedPattern>,
    /// Compiled token budget matchers
    compiled_token_budgets: Vec<CompiledTokenBudget>,
    /// Compiled forbidden file matchers
    compiled_forbidden_files: Vec<CompiledForbiddenFile>,
    /// Active SSoT constant and version synchronization rules
    sync_rules: Vec<SyncRule>,
    /// Active route documentation completeness policies
    route_docs_policies: Vec<RouteDocsPolicy>,
}

impl PolicyEngine {
    /// Constructs a new PolicyEngine from a PolicyConfig.
    pub fn new(mut config: PolicyConfig) -> Result<Self, String> {
        let mut compiled_boundaries = Vec::new();
        for rule in &config.boundaries {
            let mut sb = GitignoreBuilder::new("");
            let _ = sb.add_line(None, &rule.source);
            let source_matcher = sb
                .build()
                .map_err(|e| format!("Failed to compile boundary source '{}': {e}", rule.source))?;

            let mut target_matchers = Vec::new();
            for target in &rule.forbidden_targets {
                let mut tb = GitignoreBuilder::new("");
                let _ = tb.add_line(None, target);
                let tm = tb
                    .build()
                    .map_err(|e| format!("Failed to compile boundary target '{target}': {e}"))?;
                target_matchers.push(tm);
            }

            compiled_boundaries.push(CompiledBoundary {
                rule: rule.clone(),
                source_matcher,
                target_matchers,
            });
        }

        let mut compiled_zero_duplication = Vec::new();
        for rule in &config.zero_duplication {
            let mut b = GitignoreBuilder::new("");
            let _ = b.add_line(None, &rule.pattern);
            let matcher = b.build().map_err(|e| {
                format!(
                    "Failed to compile zero_duplication pattern '{}': {e}",
                    rule.pattern
                )
            })?;

            compiled_zero_duplication.push(CompiledZeroDuplication {
                rule: rule.clone(),
                matcher,
            });
        }

        let mut compiled_limits = Vec::new();
        for rule in &config.limits {
            let mut b = GitignoreBuilder::new("");
            let _ = b.add_line(None, &rule.pattern);
            let matcher = b
                .build()
                .map_err(|e| format!("Failed to compile limit pattern '{}': {e}", rule.pattern))?;

            compiled_limits.push(CompiledLimit {
                rule: rule.clone(),
                matcher,
            });
        }

        let mut compiled_prohibited_patterns = Vec::new();
        for rule in &config.prohibited_patterns {
            let cp = CompiledProhibitedPattern::compile(rule)?;
            compiled_prohibited_patterns.push(cp);
        }

        let mut compiled_token_budgets = Vec::new();
        for rule in &config.token_budgets {
            let tb = CompiledTokenBudget::compile(rule)?;
            compiled_token_budgets.push(tb);
        }
        for rule in &config.line_budgets {
            let tb = CompiledTokenBudget::compile(&TokenBudgetRule::from(rule))?;
            compiled_token_budgets.push(tb);
        }

        let mut compiled_forbidden_files = Vec::new();
        for rule in &config.forbidden_files {
            let cf = CompiledForbiddenFile::compile(rule)?;
            compiled_forbidden_files.push(cf);
        }

        let sync_rules = config.sync_rules.clone();

        let mut route_docs_policies = config.route_docs.clone();
        if let Some(ref rds) = config.route_docs_sync {
            route_docs_policies.push(rds.clone());
        }

        if let Some(ref scan) = config.scan {
            if let Some(max_dup) = scan.max_duplication_pct {
                validate_percentage("scan.max_duplication_pct", max_dup)?;
            }
            if let Some(min_dry) = scan.min_dry_score {
                validate_percentage("scan.min_dry_score", min_dry)?;
            }
        }

        if config.raw_toml.is_none() {
            config.raw_toml = toml::to_string_pretty(&config).ok();
        }

        Ok(Self {
            config,
            compiled_boundaries,
            compiled_zero_duplication,
            compiled_limits,
            compiled_prohibited_patterns,
            compiled_token_budgets,
            compiled_forbidden_files,
            sync_rules,
            route_docs_policies,
        })
    }

    /// Creates an empty policy engine with no rules.
    pub fn empty() -> Self {
        Self {
            config: PolicyConfig::default(),
            compiled_boundaries: Vec::new(),
            compiled_zero_duplication: Vec::new(),
            compiled_limits: Vec::new(),
            compiled_prohibited_patterns: Vec::new(),
            compiled_token_budgets: Vec::new(),
            compiled_forbidden_files: Vec::new(),
            sync_rules: Vec::new(),
            route_docs_policies: Vec::new(),
        }
    }

    /// Returns a reference to the active policy configuration.
    pub fn config(&self) -> &PolicyConfig {
        &self.config
    }

    /// Loads policies from a `.cddmrules.toml` file on disk.
    pub fn from_file(file_path: &Path) -> Result<Self, String> {
        let content = std::fs::read_to_string(file_path).map_err(|e| {
            format!(
                "Failed to read .cddmrules.toml at '{}': {e}",
                file_path.display()
            )
        })?;
        content.parse::<Self>()
    }

    /// Discovers `.cddmrules.toml` from an explicit path, `directory`, or workspace root.
    pub fn discover(directory: &Path, explicit: Option<&Path>) -> Self {
        if let Some(p) = explicit {
            return Self::from_file(p).unwrap_or_else(|_| Self::empty());
        }
        let dir_rules = directory.join(DEFAULT_RULES_FILE);
        if dir_rules.exists() {
            return Self::from_file(&dir_rules).unwrap_or_else(|_| Self::empty());
        }
        let ws_rules = find_workspace_root(directory).join(DEFAULT_RULES_FILE);
        if ws_rules.exists() {
            return Self::from_file(&ws_rules).unwrap_or_else(|_| Self::empty());
        }
        Self::empty()
    }

    /// Parses raw TOML text into a `PolicyConfig` record.
    pub fn parse_rules_content(content: &str) -> Result<PolicyConfig, String> {
        toml::from_str::<PolicyConfig>(content)
            .map_err(|e| format!("Failed to parse .cddmrules.toml: {e}"))
    }

    /// Evaluates all active policy rules against a scan result using default evaluation options.
    pub fn evaluate(&self, scan_result: &ScanResult) -> PolicyEvaluationResult {
        self.evaluate_with_options(scan_result, &PolicyEvaluationOptions::default())
    }

    /// Evaluates all active policy rules against a scan result with explicit test/mock/ignore options.
    pub fn evaluate_with_options(
        &self,
        scan_result: &ScanResult,
        options: &PolicyEvaluationOptions,
    ) -> PolicyEvaluationResult {
        let mut eval = evaluate_scan_policies(
            scan_result,
            &self.compiled_boundaries,
            &self.compiled_zero_duplication,
            &self.compiled_limits,
        );

        if let Some(thresholds) = self.config.quality_gates() {
            eval.violations
                .extend(evaluate_quality_gates(scan_result, &thresholds));
        }

        let target_dir_str = scan_result.target_directory.as_deref().unwrap_or(".");
        let target_path = Path::new(target_dir_str);

        if target_path.exists() {
            let ignore_filter = PathIgnoreFilter::discover(
                target_path,
                options.cddmignore_path.as_deref().map(Path::new),
                &options.ignore_patterns,
            );

            // 4. Prohibited pattern rules
            if !self.compiled_prohibited_patterns.is_empty() {
                let pattern_violations = evaluate_prohibited_patterns_with_filter(
                    target_path,
                    &self.compiled_prohibited_patterns,
                    Some(&ignore_filter),
                );
                eval.violations.extend(pattern_violations);
            }

            // 5. Zero-emoji sensor
            if self.config.zero_emojis == Some(true) {
                let emoji_violations =
                    evaluate_zero_emoji_with_filter(target_path, Some(&ignore_filter));
                eval.violations.extend(emoji_violations);
            }

            // 6. Token & line budget rules
            if !self.compiled_token_budgets.is_empty() {
                let budget_violations = evaluate_token_budgets_with_options(
                    target_path,
                    &self.compiled_token_budgets,
                    self.config.effective_ignore_tests(),
                    self.config.effective_ignore_mocks(),
                    self.config.include_ignored,
                    options,
                );
                eval.violations.extend(budget_violations);
            }

            // 7. Forbidden file rules
            if !self.compiled_forbidden_files.is_empty() {
                let forbidden_violations = evaluate_forbidden_files_with_filter(
                    target_path,
                    &self.compiled_forbidden_files,
                    Some(&ignore_filter),
                );
                eval.violations.extend(forbidden_violations);
            }

            // 8. SSoT constant & version synchronization rules
            if !self.sync_rules.is_empty() {
                let sync_violations = evaluate_sync_rules(target_path, &self.sync_rules);
                eval.violations.extend(sync_violations);
            }

            // 9. Route documentation drift rules
            if !self.route_docs_policies.is_empty() {
                let route_violations = evaluate_route_docs_policies_with_filter(
                    target_path,
                    &self.route_docs_policies,
                    Some(&ignore_filter),
                );
                eval.violations.extend(route_violations);
            }
        }

        eval.recount();
        eval
    }

    /// Serializes the current policy configuration back to a valid TOML string.
    pub fn to_toml_string(&self) -> Result<String, String> {
        if let Some(ref raw) = self.config.raw_toml {
            Ok(raw.clone())
        } else {
            toml::to_string_pretty(&self.config).map_err(|e| e.to_string())
        }
    }

    /// Generates a starter `.cddmrules.toml` template.
    pub fn starter_rules_toml() -> &'static str {
        Self::generate_starter_template()
    }

    /// Generates a starter `.cddmrules.toml` template.
    pub fn generate_starter_template() -> &'static str {
        r#"# CDDM Architectural Rules & Boundary Policy Configuration
# Schema Reference: docs/ARCHITECTURE.md

# [[boundaries]]
# Enforces that code from a source layer or domain cannot be duplicated in target modules.
# [[boundaries]]
# name = "domain-isolation"
# description = "Domain core logic must not be duplicated into presentation or infrastructure layers"
# source = "src/domain/**"
# forbidden_targets = ["src/presentation/**", "src/infra/**"]
# severity = "error" # "error" | "warning" | "info"

# [[zero_duplication]]
# Enforces 0% clone duplication within security-critical or sensitive modules.
# [[zero_duplication]]
# name = "auth-security-zone"
# description = "Authentication and cryptography modules must have zero code duplication"
# pattern = "src/auth/**"
# severity = "error"

# [[limits]]
# Imposes maximum token limits and cluster occurrence counts on specific subsystems.
# [[limits]]
# name = "api-cluster-limit"
# description = "API handlers must not exceed 100 duplicate tokens or 3 multi-site occurrences"
# pattern = "src/api/**"
# max_tokens = 100
# max_occurrences = 3
# severity = "warning"

# [[prohibited_patterns]]
# Enforces prohibited code patterns via Regex or Tree-sitter AST queries.
# [[prohibited_patterns]]
# name = "no-console-log"
# description = "Disallow debugging console.log statements in production code"
# pattern = "console\\.log"
# pattern_type = "regex" # "regex" | "ast"
# include = ["src/**/*.ts", "src/**/*.tsx"]
# exclude = ["src/**/*.test.ts"]
# severity = "error"
# remediation = "Use structured logger or remove debug console statements"

# Enforce zero-emoji policy across all repository files
# zero_emojis = true

# Policy-level test/mock file inclusion toggles (override defaults during `cddm rules check`)
# ignore_tests = false
# ignore_mocks = false

# [[token_budgets]]
# Constrains maximum token counts or line counts per file and total tokens across a glob pattern.
# [[token_budgets]]
# name = "agent-rules-budget"
# description = "Agent rule files must not exceed token or line budgets to prevent LLM context bloat"
# pattern = ".agents/rules/*.md"
# max_file_tokens = 2500
# max_total_tokens = 20000
# max_file_lines = 500
# severity = "error"

# [[line_budgets]]
# Enforces strict per-file line count ceilings across source and test files.
# [[line_budgets]]
# name = "modularity-max-file-lines"
# description = "All source and test files must stay at or below 500 lines"
# patterns = ["**/*.rs", "**/*.ts", "**/*.tsx", "**/*.js", "**/*.jsx", "**/*.css"]
# max_file_lines = 500
# ignore_tests = false
# ignore_mocks = false
# severity = "error"

# [[forbidden_files]]
# Bans deprecated tooling, conflicting config files, or non-canonical lockfiles.
# [[forbidden_files]]
# name = "banned-legacy-tooling"
# description = "Disallow legacy linters and foreign lockfiles"
# patterns = [".eslintrc*", ".prettierrc*", "yarn.lock", "package-lock.json", "pnpm-lock.yaml"]
# severity = "error"
# remediation = "Use Vite+ unified toolchain with oxlint/oxfmt and canonical package manager"

# [[sync_rules]]
# Enforces that versions and constants across configuration and code stay strictly in sync.
# [[sync_rules]]
# name = "version-sync"
# description = "Ensure package.json version matches constants.ts"
# source_file = "package.json"
# source_key = "version"
# target_files = ["src/constants.ts"]
# target_regex = 'APP_VERSION\s*=\s*"([^"]+)"'
# severity = "error"
# remediation = "Update target constant to match package.json version"

# [scan]
# Enforces repository-wide duplication, DRY score thresholds, and Type-4 toggle during `cddm rules check`.
# [scan]
# max_duplication_pct = 5.0
# min_dry_score = 90.0
# detect_type4 = true
# ignore_signatures = true
# ignore_signature_patterns = ['^\w+:\s*[\w\[\]\|\s]+=\s*None,?$']

# [dead_code]
# Enforces dead-code finding limits during `cddm dead-code` and `cddm rules check`.
# [dead_code]
# fail_on_findings = true
# max_items = 0

# [route_docs_sync]
# Ensures all discovered framework routes (Next.js, Astro, etc.) are documented in Markdown.
# [route_docs_sync]
# name = "route-docs-completeness"
# framework = "nextjs"
# routes_dir = "src/app"
# doc_file = "README.md"
# ignore_routes = ["api/**", "_components/**"]
# severity = "error"
# remediation = "Document missing routes in README.md"
"#
    }
}

impl std::str::FromStr for PolicyEngine {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut config = Self::parse_rules_content(s)?;
        config.raw_toml = Some(s.to_string());
        Self::new(config)
    }
}
