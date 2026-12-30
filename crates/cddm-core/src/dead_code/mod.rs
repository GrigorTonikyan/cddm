#![forbid(unsafe_code)]

pub mod detector;
pub mod entrypoints;
pub mod pruner;
pub mod reachability;
pub mod static_analyzer;
pub mod types;

pub use detector::run_dead_code_detection;
pub use entrypoints::{
    ExportVisibility, FileExportBindings, classify_function_visibility,
    collect_file_export_bindings, is_framework_entrypoint, is_standard_entrypoint_name,
};
pub use pruner::prune_dead_clone_clusters;
pub use reachability::trace_cross_package_reachability;
pub use static_analyzer::analyze_static_dead_code;
pub use types::{
    CompactDeadCodeItem, CompactDeadCodeSummary, CrossPackageReachabilitySummary,
    DeadClonePruneConfig, DeadClonePruneResult, DeadCodeConfig, DeadCodeItem, DeadCodeKind,
    DeadCodeSummary, PruneActionStatus, PrunedItem, ReachabilityStatus, SymbolReachability,
};
