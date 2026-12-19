#![forbid(unsafe_code)]

pub mod analysis_projectors;
#[cfg(test)]
mod extended_tests;
pub mod hub_projectors;
pub mod projectors;
pub mod refactor_projectors;
pub mod semantic_projectors;
pub mod shaper;
#[cfg(test)]
mod tests;
pub mod workspace_projectors;

pub use analysis_projectors::*;
pub use hub_projectors::*;
pub use projectors::*;
pub use refactor_projectors::*;
pub use semantic_projectors::*;
pub use shaper::*;
pub use workspace_projectors::*;

use crate::policy::compiled::{add_glob_pattern_lines, path_matches_glob};
use crate::types::PolicySeverity;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Default maximum serialized response payload size in bytes for agent-first calls (16 KiB).
pub const DEFAULT_MAX_BYTES: usize = 16 * 1024;

/// Default maximum item count returned in `compact` projection mode.
pub const DEFAULT_COMPACT_TOP_K: usize = 5;

/// Default maximum item count returned in `standard` projection mode.
pub const DEFAULT_STANDARD_TOP_K: usize = 20;

/// Projection detail level controlling payload verbosity and token budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DetailLevel {
    #[default]
    Compact,
    Standard,
    Full,
}

impl DetailLevel {
    /// Parses a string representation (`compact`, `summary`, `standard`, `full`), case-insensitively.
    pub fn parse_str(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "compact" | "summary" => Ok(Self::Compact),
            "standard" => Ok(Self::Standard),
            "full" => Ok(Self::Full),
            other => Err(format!(
                "Invalid detail level '{other}': expected 'compact', 'standard', or 'full'"
            )),
        }
    }

    /// Returns the default top-K item limit for this detail level.
    pub fn default_top_k(self) -> usize {
        match self {
            Self::Compact => DEFAULT_COMPACT_TOP_K,
            Self::Standard => DEFAULT_STANDARD_TOP_K,
            Self::Full => usize::MAX,
        }
    }

    /// Returns the default byte budget for this detail level (`0` means unlimited unless overridden).
    pub fn default_max_bytes(self) -> usize {
        match self {
            Self::Compact | Self::Standard => DEFAULT_MAX_BYTES,
            Self::Full => 0,
        }
    }
}

impl std::fmt::Display for DetailLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_ref())
    }
}

impl AsRef<str> for DetailLevel {
    fn as_ref(&self) -> &str {
        match self {
            Self::Compact => "compact",
            Self::Standard => "standard",
            Self::Full => "full",
        }
    }
}

/// Pinpoint filter criteria applied before top-K slicing and byte-budget shaping.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectionFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_glob: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_severity: Option<PolicySeverity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster_id: Option<usize>,
}

impl ProjectionFilter {
    /// Returns true if any pinpoint filter criterion is active.
    pub fn is_active(&self) -> bool {
        self.file_glob.is_some()
            || self.rule_id.is_some()
            || self.min_severity.is_some()
            || self.cluster_id.is_some()
    }

    /// Compiles `file_glob` into a `Gitignore` matcher for fast path filtering.
    pub fn compile_glob(&self) -> Result<Option<Gitignore>, String> {
        let Some(ref raw) = self.file_glob else {
            return Ok(None);
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        let mut builder = GitignoreBuilder::new("");
        add_glob_pattern_lines(&mut builder, trimmed);
        builder
            .build()
            .map(Some)
            .map_err(|e| format!("Invalid file_glob '{trimmed}': {e}"))
    }

    /// Checks whether a candidate file path matches the compiled glob matcher (if any).
    pub fn path_matches(matcher: &Option<Gitignore>, raw_glob: Option<&str>, path: &str) -> bool {
        let Some(gi) = matcher else {
            return true;
        };
        if path_matches_glob(gi, Path::new(path)) {
            return true;
        }
        if let Some(pattern) = raw_glob {
            let trimmed = pattern.trim();
            if !trimmed.contains('*') && !trimmed.contains('?') && !trimmed.contains('[') {
                return path
                    .replace('\\', "/")
                    .to_ascii_lowercase()
                    .contains(&trimmed.replace('\\', "/").to_ascii_lowercase());
            }
        }
        false
    }

    /// Checks whether `rule_name` or `rule_type` matches the configured `rule_id` filter.
    pub fn matches_rule(&self, rule_name: &str, rule_type: &str) -> bool {
        let Some(ref target) = self.rule_id else {
            return true;
        };
        let q = target.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        rule_name.to_ascii_lowercase().contains(&q) || rule_type.to_ascii_lowercase().contains(&q)
    }

    /// Checks whether `severity` meets `min_severity` (Error >= Warning >= Info).
    pub fn matches_severity(&self, severity: PolicySeverity) -> bool {
        let Some(min_sev) = self.min_severity else {
            return true;
        };
        severity_rank(severity) >= severity_rank(min_sev)
    }
}

/// Numeric severity rank (`Error` = 3, `Warning` = 2, `Info` = 1) for ordering and threshold filters.
pub fn severity_rank(severity: PolicySeverity) -> u8 {
    match severity {
        PolicySeverity::Error => 3,
        PolicySeverity::Warning => 2,
        PolicySeverity::Info => 1,
    }
}

/// Parses a policy severity string (`error`, `warning`, `info`), case-insensitively.
pub fn parse_policy_severity(raw: &str) -> Result<PolicySeverity, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "error" | "err" => Ok(PolicySeverity::Error),
        "warning" | "warn" => Ok(PolicySeverity::Warning),
        "info" => Ok(PolicySeverity::Info),
        other => Err(format!(
            "Invalid min_severity '{other}': expected 'error', 'warning', or 'info'"
        )),
    }
}

/// Reusable projection & context-budget configuration across all 4 CDDM pillars.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectionOptions {
    pub detail: DetailLevel,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_k: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
    #[serde(default)]
    pub filter: ProjectionFilter,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<usize>,
}

impl ProjectionOptions {
    /// Creates options configured for the given detail level using its default top-K and byte budget.
    pub fn for_detail(detail: DetailLevel) -> Self {
        Self {
            detail,
            ..Default::default()
        }
    }

    /// Returns the effective top-K limit (`top_k` override or detail-level default).
    pub fn effective_top_k(&self) -> usize {
        self.top_k.unwrap_or_else(|| self.detail.default_top_k())
    }

    /// Returns the effective `max_bytes` budget (`0` means unlimited).
    pub fn effective_max_bytes(&self) -> usize {
        self.max_bytes
            .unwrap_or_else(|| self.detail.default_max_bytes())
    }
}

/// Fail-closed exact telemetry envelope computed from full untruncated analysis before shaping.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ProjectionMeta {
    pub detail: DetailLevel,
    pub total_clusters: usize,
    pub total_pairs: usize,
    pub total_violations: usize,
    pub total_items: usize,
    pub returned_count: usize,
    pub truncated: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub omitted_reasons: Vec<String>,
    pub max_bytes: usize,
    pub returned_bytes: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_step: Option<String>,
}

impl ProjectionMeta {
    /// Records a unique omission reason in insertion order.
    pub fn add_reason(&mut self, reason: &str) {
        if !self.omitted_reasons.iter().any(|r| r == reason) {
            self.omitted_reasons.push(reason.to_string());
        }
    }
}
