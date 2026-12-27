#![forbid(unsafe_code)]

use super::directives::{is_generated_header, is_mock_path, is_test_path, parse_inline_directives};
use super::ignore_filter::strip_root_prefix;
use super::parser::{format_rules_to_raw, parse_cddmignore_content};
use crate::cache::find_workspace_root;
use crate::types::{CloneType, SignatureFilterMode, SuppressionConfig, SuppressionDirective};
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Engine managing `.cddmignore` rule parsing, inline code directives, and AST-aware suppression.
#[derive(Clone, Debug)]
pub struct SuppressionEngine {
    /// Active suppression configuration
    config: SuppressionConfig,
    /// Directory containing the loaded `.cddmignore` file, when loaded from disk
    base_dir: Option<PathBuf>,
    /// Compiled gitignore matcher for ignored paths
    gitignore: Gitignore,
    /// Threshold overrides by pattern: matcher -> min_tokens
    threshold_overrides: Vec<(Gitignore, usize)>,
    /// Clone type exclusions by pattern: matcher -> Vec<CloneType>
    type_filters: Vec<(Gitignore, Vec<CloneType>)>,
    /// Signature filtering mode overrides by pattern: matcher -> SignatureFilterMode
    signature_filters: Vec<(Gitignore, SignatureFilterMode)>,
    /// Cache of parsed inline directives per file: path -> Vec<SuppressionDirective>
    inline_directives_cache: HashMap<String, Vec<SuppressionDirective>>,
}

impl SuppressionEngine {
    /// Constructs a new SuppressionEngine with the given configuration.
    pub fn new(mut config: SuppressionConfig) -> Result<Self, String> {
        let mut builder = GitignoreBuilder::new("");
        let mut threshold_overrides = Vec::new();
        let mut type_filters = Vec::new();
        let mut signature_filters = Vec::new();

        for rule in &config.rules {
            if rule.rule_type == "ignore" {
                let _ = builder.add_line(None, &rule.pattern);
            } else if rule.rule_type == "threshold" {
                if let Some(tokens) = rule.min_tokens {
                    let mut b = GitignoreBuilder::new("");
                    if b.add_line(None, &rule.pattern).is_ok()
                        && let Ok(gi) = b.build()
                    {
                        threshold_overrides.push((gi, tokens));
                    }
                }
            } else if rule.rule_type == "type_filter" && !rule.ignored_clone_types.is_empty() {
                let mut b = GitignoreBuilder::new("");
                if b.add_line(None, &rule.pattern).is_ok()
                    && let Ok(gi) = b.build()
                {
                    type_filters.push((gi, rule.ignored_clone_types.clone()));
                }
            } else if rule.rule_type == "signature_filter"
                && let Some(mode) = rule.signature_filter_mode
            {
                let mut b = GitignoreBuilder::new("");
                if b.add_line(None, &rule.pattern).is_ok()
                    && let Ok(gi) = b.build()
                {
                    signature_filters.push((gi, mode));
                }
            }
        }

        let gitignore = builder
            .build()
            .map_err(|e| format!("Failed to compile .cddmignore pattern set: {e}"))?;

        // Normalize raw content
        if config.raw_cddmignore.is_none() {
            config.raw_cddmignore = Some(format_rules_to_raw(&config.rules));
        }

        Ok(Self {
            config,
            base_dir: None,
            gitignore,
            threshold_overrides,
            type_filters,
            signature_filters,
            inline_directives_cache: HashMap::new(),
        })
    }

    /// Creates a default suppression engine with standard defaults.
    pub fn default_engine() -> Self {
        Self::with_options(false, false, true)
    }

    /// Creates a suppression engine with specified category flags.
    pub fn with_options(ignore_tests: bool, ignore_mocks: bool, ignore_generated: bool) -> Self {
        Self::new(SuppressionConfig {
            rules: Vec::new(),
            ignore_tests,
            ignore_mocks,
            ignore_generated,
            raw_cddmignore: None,
        })
        .unwrap_or_else(|_| Self {
            config: SuppressionConfig {
                rules: Vec::new(),
                ignore_tests,
                ignore_mocks,
                ignore_generated,
                raw_cddmignore: None,
            },
            base_dir: None,
            gitignore: GitignoreBuilder::new("").build().unwrap(),
            threshold_overrides: Vec::new(),
            type_filters: Vec::new(),
            signature_filters: Vec::new(),
            inline_directives_cache: HashMap::new(),
        })
    }

    /// Loads suppression configuration from a `.cddmignore` file on disk.
    pub fn from_file(
        file_path: &Path,
        ignore_tests: bool,
        ignore_mocks: bool,
        ignore_generated: bool,
    ) -> Result<Self, String> {
        let content = std::fs::read_to_string(file_path).map_err(|e| {
            format!(
                "Failed to read .cddmignore at '{}': {e}",
                file_path.display()
            )
        })?;
        let mut engine = Self::from_str(&content, ignore_tests, ignore_mocks, ignore_generated)?;
        engine.base_dir = file_path.parent().and_then(|p| {
            if p.as_os_str().is_empty() {
                None
            } else {
                Some(p.to_path_buf())
            }
        });
        Ok(engine)
    }

    /// Discovers `.cddmignore` from an explicit path, `directory`, or the nearest workspace root.
    pub fn discover(
        directory: &Path,
        explicit: Option<&Path>,
        ignore_tests: bool,
        ignore_mocks: bool,
        ignore_generated: bool,
    ) -> Self {
        if let Some(p) = explicit {
            return Self::from_file(p, ignore_tests, ignore_mocks, ignore_generated)
                .unwrap_or_else(|_| {
                    Self::with_options(ignore_tests, ignore_mocks, ignore_generated)
                });
        }
        let dir_ignore = directory.join(".cddmignore");
        if dir_ignore.exists() {
            return Self::from_file(&dir_ignore, ignore_tests, ignore_mocks, ignore_generated)
                .unwrap_or_else(|_| {
                    Self::with_options(ignore_tests, ignore_mocks, ignore_generated)
                });
        }
        let ws_ignore = find_workspace_root(directory).join(".cddmignore");
        if ws_ignore.exists() {
            return Self::from_file(&ws_ignore, ignore_tests, ignore_mocks, ignore_generated)
                .unwrap_or_else(|_| {
                    Self::with_options(ignore_tests, ignore_mocks, ignore_generated)
                });
        }
        Self::with_options(ignore_tests, ignore_mocks, ignore_generated)
    }

    /// Returns `true` if any ignore rule uses a negation prefix (`!pattern`).
    pub fn has_negation_rules(&self) -> bool {
        self.config
            .rules
            .iter()
            .any(|r| r.rule_type == "ignore" && r.pattern.trim_start().starts_with('!'))
    }

    /// Parses suppression configuration from a string.
    pub fn from_str(
        content: &str,
        ignore_tests: bool,
        ignore_mocks: bool,
        ignore_generated: bool,
    ) -> Result<Self, String> {
        let rules = parse_cddmignore_content(content);
        Self::new(SuppressionConfig {
            rules,
            ignore_tests,
            ignore_mocks,
            ignore_generated,
            raw_cddmignore: Some(content.to_string()),
        })
    }

    fn matches_rel_path(gi: &Gitignore, rel: &str, is_dir: bool) -> bool {
        let trimmed = rel.trim_start_matches("./").trim_start_matches('/');
        if trimmed.is_empty() {
            return false;
        }
        let candidate = Path::new(trimmed);
        if candidate.is_absolute() {
            return false;
        }
        gi.matched_path_or_any_parents(candidate, is_dir)
            .is_ignore()
    }

    /// Returns `true` if `path` matches any `.cddmignore` path ignore rule relative to
    /// `root_dir`, the `.cddmignore` parent directory, the normalized path, or CWD.
    pub fn is_path_ignored_by_rules(
        &self,
        path: &Path,
        root_dir: Option<&Path>,
        is_dir: bool,
    ) -> bool {
        if let Some(root) = root_dir {
            let rel = strip_root_prefix(root, path);
            if Self::matches_rel_path(&self.gitignore, &rel, is_dir) {
                return true;
            }
        }

        if let Some(ref base) = self.base_dir {
            let rel = strip_root_prefix(base, path);
            if Self::matches_rel_path(&self.gitignore, &rel, is_dir) {
                return true;
            }
        }

        let norm_str = path.to_string_lossy().replace('\\', "/");
        if Self::matches_rel_path(&self.gitignore, &norm_str, is_dir) {
            return true;
        }

        if let Ok(cur) = std::env::current_dir() {
            let rel = strip_root_prefix(&cur, path);
            if Self::matches_rel_path(&self.gitignore, &rel, is_dir) {
                return true;
            }
        }

        // Handle Windows drive-prefix / unstripped absolute paths cleanly via suffix fallback
        path.is_absolute() && self.gitignore.matched(path, is_dir).is_ignore()
    }

    /// Checks if a file path is ignored by path rules (relative to `root_dir`), test/mock filters,
    /// or generated headers.
    pub fn is_path_ignored_in_root(
        &self,
        root_dir: &Path,
        path: &Path,
        content: Option<&str>,
    ) -> bool {
        if self.is_path_ignored_by_rules(path, Some(root_dir), false) {
            return true;
        }
        self.is_path_ignored_by_heuristics(path, content)
    }

    /// Checks if a file path is ignored by path rules, test/mock filters, or generated headers.
    pub fn is_path_ignored(&self, path: &Path, content: Option<&str>) -> bool {
        if self.is_path_ignored_by_rules(path, None, false) {
            return true;
        }
        self.is_path_ignored_by_heuristics(path, content)
    }

    fn is_path_ignored_by_heuristics(&self, path: &Path, content: Option<&str>) -> bool {
        // Check test files filter
        if self.config.ignore_tests && is_test_path(path) {
            return true;
        }

        // Check mock files filter
        if self.config.ignore_mocks && is_mock_path(path) {
            return true;
        }

        // Check auto-generated header
        if self.config.ignore_generated
            && let Some(text) = content
            && is_generated_header(text)
        {
            return true;
        }

        false
    }

    /// Determines if a file is a test file based on conventions.
    pub fn is_test_path(path: &Path) -> bool {
        is_test_path(path)
    }

    /// Determines if a file is a mock or test fixture.
    pub fn is_mock_path(path: &Path) -> bool {
        is_mock_path(path)
    }

    /// Inspects the top lines of a file to detect common automated code generation headers.
    pub fn is_generated_header(content: &str) -> bool {
        is_generated_header(content)
    }

    /// Parses raw `.cddmignore` text into a list of `SuppressionRule` records.
    pub fn parse_cddmignore_content(content: &str) -> Vec<crate::types::SuppressionRule> {
        parse_cddmignore_content(content)
    }

    /// Generates a turnkey standard `.cddmignore` template file content.
    pub fn generate_default_cddmignore() -> String {
        super::parser::generate_default_cddmignore()
    }

    /// Parses inline suppression directives from source code.
    pub fn parse_inline_directives(file_path: &str, content: &str) -> Vec<SuppressionDirective> {
        parse_inline_directives(file_path, content)
    }

    /// Caches inline directives for a file.
    pub fn register_file_directives(&mut self, file_path: &str, content: &str) {
        let directives = Self::parse_inline_directives(file_path, content);
        if !directives.is_empty() {
            self.inline_directives_cache
                .insert(file_path.to_string(), directives);
        }
    }

    /// Checks if a specific line span in a file is suppressed.
    pub fn is_span_suppressed(&self, file_path: &str, start_line: usize, end_line: usize) -> bool {
        if let Some(directives) = self.inline_directives_cache.get(file_path) {
            for d in directives {
                if start_line <= d.end_line && end_line >= d.start_line {
                    return true;
                }
            }
        }
        false
    }

    fn matches_gitignore_pattern(gi: &ignore::gitignore::Gitignore, path: &Path) -> bool {
        let norm_str = path.to_string_lossy().replace('\\', "/");
        let clean_str = norm_str.trim_start_matches("./");
        if gi.matched(path, false).is_ignore()
            || gi.matched(Path::new(&norm_str), false).is_ignore()
            || gi.matched(Path::new(clean_str), false).is_ignore()
        {
            return true;
        }
        // Also match path suffixes so patterns like `src/models/**` work against absolute paths
        let parts: Vec<&str> = clean_str.split('/').filter(|p| !p.is_empty()).collect();
        for start in 1..parts.len() {
            let suffix = parts[start..].join("/");
            if gi.matched(Path::new(&suffix), false).is_ignore() {
                return true;
            }
        }
        false
    }

    /// Gets the effective minimum token threshold for a file path, taking overrides into account.
    pub fn get_effective_min_tokens(&self, path: &Path, default_min: usize) -> usize {
        for (gi, min) in &self.threshold_overrides {
            if Self::matches_gitignore_pattern(gi, path) {
                return *min;
            }
        }
        default_min
    }

    /// Checks if a clone type is excluded for a given file path.
    pub fn is_clone_type_ignored(&self, path: &Path, clone_type: &CloneType) -> bool {
        for (gi, types) in &self.type_filters {
            if Self::matches_gitignore_pattern(gi, path) && types.contains(clone_type) {
                return true;
            }
        }
        false
    }

    /// Resolves the effective `SignatureFilterMode` for a given file path.
    pub fn get_signature_filter_mode(
        &self,
        path: &Path,
        default_mode: SignatureFilterMode,
    ) -> SignatureFilterMode {
        for (gi, mode) in &self.signature_filters {
            if Self::matches_gitignore_pattern(gi, path) {
                return *mode;
            }
        }
        default_mode
    }

    /// Returns a reference to the active configuration.
    pub fn config(&self) -> &SuppressionConfig {
        &self.config
    }
}
