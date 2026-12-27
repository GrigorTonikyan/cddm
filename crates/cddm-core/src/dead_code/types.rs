#![forbid(unsafe_code)]

use crate::types::DeadCodeGateResult;
use serde::{Deserialize, Serialize};

/// Classification of dead code items detected in the codebase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeadCodeKind {
    /// Unreferenced private or internal function with 0 callers
    UnreferencedFunction,
    /// Code block structurally unreachable (after return, throw, exit, panic)
    UnreachableBlock,
    /// Duplicate code clone fragment with zero runtime executions or callers
    DeadClone,
    /// Function present in codebase but never exercised in test coverage
    UncoveredFunction,
    /// Dead or invariant conditional branch
    DeadBranch,
}

impl DeadCodeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeadCodeKind::UnreferencedFunction => "unreferenced_function",
            DeadCodeKind::UnreachableBlock => "unreachable_block",
            DeadCodeKind::DeadClone => "dead_clone",
            DeadCodeKind::UncoveredFunction => "uncovered_function",
            DeadCodeKind::DeadBranch => "dead_branch",
        }
    }

    pub fn display_label(&self) -> &'static str {
        match self {
            DeadCodeKind::UnreferencedFunction => "Unreferenced Function",
            DeadCodeKind::UnreachableBlock => "Unreachable Block",
            DeadCodeKind::DeadClone => "Dead Duplicate Clone",
            DeadCodeKind::UncoveredFunction => "Uncovered Function",
            DeadCodeKind::DeadBranch => "Dead Branch",
        }
    }
}

/// Cross-package reachability status for a symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ReachabilityStatus {
    /// Symbol is private/internal and unreferenced
    #[default]
    DeadInternal,
    /// Symbol is exported and called across workspace package boundaries
    LiveCrossPackage,
    /// Symbol is referenced internally within its declaring package
    LiveInternal,
    /// Symbol is exported but unreferenced across all workspace packages
    UnusedExport,
}

impl ReachabilityStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReachabilityStatus::LiveCrossPackage => "live_cross_package",
            ReachabilityStatus::LiveInternal => "live_internal",
            ReachabilityStatus::UnusedExport => "unused_export",
            ReachabilityStatus::DeadInternal => "dead_internal",
        }
    }

    pub fn display_label(&self) -> &'static str {
        match self {
            ReachabilityStatus::LiveCrossPackage => "Live (Cross-Package)",
            ReachabilityStatus::LiveInternal => "Live (Internal)",
            ReachabilityStatus::UnusedExport => "Unused Export",
            ReachabilityStatus::DeadInternal => "Dead Internal",
        }
    }
}

/// Call-graph reachability trace for an exported or internal symbol.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SymbolReachability {
    pub symbol_name: String,
    pub declaring_package: String,
    pub declaring_file: String,
    pub is_exported: bool,
    pub status: ReachabilityStatus,
    pub direct_callers: Vec<String>,
    pub transitive_callers: Vec<String>,
    pub caller_packages: Vec<String>,
    pub total_references: usize,
}

/// Aggregated cross-package call-graph reachability report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CrossPackageReachabilitySummary {
    pub total_packages: usize,
    pub packages: Vec<String>,
    pub live_cross_package_symbols: usize,
    pub live_internal_symbols: usize,
    pub unused_exported_symbols: usize,
    pub dead_internal_symbols: usize,
    pub total_cross_package_calls: usize,
    pub symbol_traces: Vec<SymbolReachability>,
}

/// A specific dead code entity detected by static analysis or coverage telemetry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeadCodeItem {
    pub id: usize,
    pub file_path: String,
    pub symbol_name: String,
    pub kind: DeadCodeKind,
    pub line_start: usize,
    pub line_end: usize,
    pub token_count: usize,
    pub estimated_lines_saved: usize,
    pub reason: String,
    pub confidence: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_name: Option<String>,
    #[serde(default)]
    pub is_exported: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cross_package_callers: Vec<String>,
}

/// High-level summary of dead code analysis across a codebase.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct DeadCodeSummary {
    pub total_dead_items: usize,
    pub dead_functions: usize,
    pub unreachable_blocks: usize,
    pub dead_clones: usize,
    pub uncovered_items: usize,
    pub total_dead_lines: usize,
    pub estimated_savings_pct: f64,
    pub items: Vec<DeadCodeItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reachability_summary: Option<CrossPackageReachabilitySummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<DeadCodeGateResult>,
}

/// Compact representation of an individual dead code item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompactDeadCodeItem {
    pub id: usize,
    pub file_path: String,
    pub symbol_name: String,
    pub kind: DeadCodeKind,
    pub line_span: String,
    pub estimated_lines_saved: usize,
    pub confidence: f64,
    pub reason: String,
}

/// Compact dead code analysis summary to preserve AI agent context tokens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompactDeadCodeSummary {
    pub summary_mode: bool,
    pub total_dead_items: usize,
    pub dead_functions: usize,
    pub unreachable_blocks: usize,
    pub dead_clones: usize,
    pub uncovered_items: usize,
    pub total_dead_lines: usize,
    pub estimated_savings_pct: f64,
    pub top_items: Vec<CompactDeadCodeItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<DeadCodeGateResult>,
}

impl CompactDeadCodeSummary {
    pub fn from_summary(summary: &DeadCodeSummary, top_n: usize) -> Self {
        let mut sorted_items = summary.items.clone();
        sorted_items.sort_by(|a, b| {
            b.estimated_lines_saved
                .cmp(&a.estimated_lines_saved)
                .then_with(|| b.token_count.cmp(&a.token_count))
        });

        let top_items = sorted_items
            .into_iter()
            .take(top_n)
            .map(|item| CompactDeadCodeItem {
                id: item.id,
                file_path: item.file_path,
                symbol_name: item.symbol_name,
                kind: item.kind,
                line_span: format!("{}-{}", item.line_start, item.line_end),
                estimated_lines_saved: item.estimated_lines_saved,
                confidence: item.confidence,
                reason: item.reason,
            })
            .collect();

        Self {
            summary_mode: true,
            total_dead_items: summary.total_dead_items,
            dead_functions: summary.dead_functions,
            unreachable_blocks: summary.unreachable_blocks,
            dead_clones: summary.dead_clones,
            uncovered_items: summary.uncovered_items,
            total_dead_lines: summary.total_dead_lines,
            estimated_savings_pct: summary.estimated_savings_pct,
            top_items,
            gate: summary.gate.clone(),
        }
    }
}

/// Configuration parameters for running dead code detection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeadCodeConfig {
    pub directory: String,
    pub min_tokens: usize,
    pub static_only: bool,
    pub report_path: Option<String>,
    pub report_content: Option<String>,
    pub languages: Option<Vec<String>>,
    pub ignore: Option<Vec<String>>,
    pub include_ignored: Option<bool>,
    #[serde(default)]
    pub cddmignore_path: Option<String>,
}

impl Default for DeadCodeConfig {
    fn default() -> Self {
        Self {
            directory: ".".to_string(),
            min_tokens: 30,
            static_only: false,
            report_path: None,
            report_content: None,
            languages: None,
            ignore: None,
            include_ignored: None,
            cddmignore_path: None,
        }
    }
}

/// Configuration parameters for running dead clone cluster pruning.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeadClonePruneConfig {
    pub directory: String,
    pub min_tokens: usize,
    pub dry_run: bool,
    pub safe_only: bool,
    pub confidence_threshold: f64,
    pub item_ids: Option<Vec<usize>>,
    pub languages: Option<Vec<String>>,
    pub ignore: Option<Vec<String>>,
}

impl Default for DeadClonePruneConfig {
    fn default() -> Self {
        Self {
            directory: ".".to_string(),
            min_tokens: 30,
            dry_run: false,
            safe_only: true,
            confidence_threshold: 0.90,
            item_ids: None,
            languages: None,
            ignore: None,
        }
    }
}

/// Status outcome for an individual pruned candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PruneActionStatus {
    Pruned,
    DryRunPruned,
    SkippedUnsafe,
    Failed,
}

impl PruneActionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            PruneActionStatus::Pruned => "pruned",
            PruneActionStatus::DryRunPruned => "dry_run_pruned",
            PruneActionStatus::SkippedUnsafe => "skipped_unsafe",
            PruneActionStatus::Failed => "failed",
        }
    }
}

/// Record of a specific pruned dead clone item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrunedItem {
    pub id: usize,
    pub file_path: String,
    pub symbol_name: String,
    pub line_start: usize,
    pub line_end: usize,
    pub lines_removed: usize,
    pub status: PruneActionStatus,
    pub confidence: f64,
    pub reason: String,
    pub diff_preview: Option<String>,
}

/// High-level result of executing dead clone cluster pruning.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct DeadClonePruneResult {
    pub total_candidates: usize,
    pub pruned_items: usize,
    pub skipped_items: usize,
    pub total_lines_removed: usize,
    pub dry_run: bool,
    pub files_affected: Vec<String>,
    pub items: Vec<PrunedItem>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dead_code_kind_labels() {
        assert_eq!(
            DeadCodeKind::UnreferencedFunction.as_str(),
            "unreferenced_function"
        );
        assert_eq!(
            DeadCodeKind::UnreferencedFunction.display_label(),
            "Unreferenced Function"
        );
        assert_eq!(DeadCodeKind::UnreachableBlock.as_str(), "unreachable_block");
        assert_eq!(DeadCodeKind::DeadClone.as_str(), "dead_clone");
    }

    #[test]
    fn test_dead_code_summary_default() {
        let summary = DeadCodeSummary::default();
        assert_eq!(summary.total_dead_items, 0);
        assert_eq!(summary.total_dead_lines, 0);
        assert!(summary.items.is_empty());
    }

    #[test]
    fn test_dead_clone_prune_config_default() {
        let config = DeadClonePruneConfig::default();
        assert_eq!(config.directory, ".");
        assert_eq!(config.min_tokens, 30);
        assert!(!config.dry_run);
        assert!(config.safe_only);
        assert_eq!(config.confidence_threshold, 0.90);
    }

    #[test]
    fn test_prune_action_status() {
        assert_eq!(PruneActionStatus::Pruned.as_str(), "pruned");
        assert_eq!(PruneActionStatus::DryRunPruned.as_str(), "dry_run_pruned");
        assert_eq!(PruneActionStatus::SkippedUnsafe.as_str(), "skipped_unsafe");
        assert_eq!(PruneActionStatus::Failed.as_str(), "failed");
    }
}
