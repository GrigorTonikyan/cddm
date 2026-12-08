#![forbid(unsafe_code)]

use cddm_core::{DetailLevel, ProjectionFilter, ProjectionOptions, parse_policy_severity};
use clap::{Args, ValueEnum};

/// CLI value enum for `--detail`.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CliDetailLevel {
    Compact,
    Standard,
    Full,
}

impl From<CliDetailLevel> for DetailLevel {
    fn from(value: CliDetailLevel) -> Self {
        match value {
            CliDetailLevel::Compact => Self::Compact,
            CliDetailLevel::Standard => Self::Standard,
            CliDetailLevel::Full => Self::Full,
        }
    }
}

/// Shared agent-first projection, budget, and pinpoint filter CLI flags.
#[derive(Args, Debug, Clone, Default, PartialEq)]
pub struct CliProjectionArgs {
    /// Projection detail level (compact, standard, full)
    #[arg(long, value_enum)]
    pub detail: Option<CliDetailLevel>,

    /// Maximum number of top clusters, pairs, violations, or items to include
    #[arg(long)]
    pub top: Option<usize>,

    /// Comma-separated list of fields to project in JSON output
    #[arg(long, value_delimiter = ',')]
    pub fields: Option<Vec<String>>,

    /// Maximum serialized JSON payload size in bytes (0 = unlimited)
    #[arg(long)]
    pub max_bytes: Option<usize>,

    /// Pinpoint filter by file glob or path substring
    #[arg(long)]
    pub file_glob: Option<String>,

    /// Pinpoint filter by rule name or rule type
    #[arg(long)]
    pub rule_id: Option<String>,

    /// Pinpoint filter by minimum severity (error, warning, info)
    #[arg(long)]
    pub min_severity: Option<String>,

    /// Pinpoint filter by cluster ID
    #[arg(long)]
    pub cluster_id: Option<usize>,
}

impl CliProjectionArgs {
    /// Converts CLI flags into core `ProjectionOptions`, honoring legacy `--summary` and default detail.
    pub fn to_projection_options(
        &self,
        legacy_summary: bool,
        default_detail: DetailLevel,
    ) -> Result<ProjectionOptions, String> {
        let detail = if let Some(d) = self.detail {
            d.into()
        } else if legacy_summary {
            DetailLevel::Compact
        } else {
            default_detail
        };

        let min_severity = match self.min_severity.as_deref() {
            Some(raw) => Some(parse_policy_severity(raw)?),
            None => None,
        };

        Ok(ProjectionOptions {
            detail,
            top_k: self.top,
            fields: self.fields.clone(),
            filter: ProjectionFilter {
                file_glob: self.file_glob.clone(),
                rule_id: self.rule_id.clone(),
                min_severity,
                cluster_id: self.cluster_id,
            },
            max_bytes: self.max_bytes,
        })
    }
}
