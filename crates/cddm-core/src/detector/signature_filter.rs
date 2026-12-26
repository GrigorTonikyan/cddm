#![forbid(unsafe_code)]

use crate::ast::{
    SignatureSpanKind, classify_span_signature, matches_custom_signature_patterns,
    should_filter_signature_pair,
};
use crate::suppression::SuppressionEngine;
use crate::types::{ClonePair, ScanConfig, SignatureFilterMode};
use std::collections::HashMap;
use std::path::Path;

/// Filters out clone pairs whose spans are predominantly function/method signatures
/// or type-hint boilerplate according to `config` and `suppression_engine`.
pub fn filter_signature_boilerplate_pairs(
    merged_pairs: &mut Vec<ClonePair>,
    config: &ScanConfig,
    suppression_engine: &SuppressionEngine,
) {
    if merged_pairs.is_empty() {
        return;
    }

    let default_mode = if config.ignore_signatures {
        SignatureFilterMode::Signatures
    } else {
        SignatureFilterMode::Off
    };

    let custom_patterns: Vec<regex::Regex> = config
        .ignore_signature_patterns
        .iter()
        .filter_map(|raw| match regex::Regex::new(raw) {
            Ok(re) => Some(re),
            Err(err) => {
                tracing::warn!(pattern = %raw, error = %err, "Ignoring invalid signature pattern");
                None
            }
        })
        .collect();

    let mut source_cache: HashMap<String, Option<String>> = HashMap::new();
    for pair in merged_pairs.iter() {
        if !source_cache.contains_key(&pair.file_a) {
            let text = crate::io::read_file_source(Path::new(&pair.file_a))
                .ok()
                .map(|s| s.to_string());
            source_cache.insert(pair.file_a.clone(), text);
        }
        if !source_cache.contains_key(&pair.file_b) {
            let text = crate::io::read_file_source(Path::new(&pair.file_b))
                .ok()
                .map(|s| s.to_string());
            source_cache.insert(pair.file_b.clone(), text);
        }
    }

    merged_pairs.retain(|pair| {
        let mode_a =
            suppression_engine.get_signature_filter_mode(Path::new(&pair.file_a), default_mode);
        let mode_b =
            suppression_engine.get_signature_filter_mode(Path::new(&pair.file_b), default_mode);
        let effective_mode =
            if mode_a == SignatureFilterMode::Off || mode_b == SignatureFilterMode::Off {
                SignatureFilterMode::Off
            } else if mode_a == SignatureFilterMode::All && mode_b == SignatureFilterMode::All {
                SignatureFilterMode::All
            } else {
                SignatureFilterMode::Signatures
            };

        if effective_mode == SignatureFilterMode::Off && custom_patterns.is_empty() {
            return true;
        }

        let ext_a = Path::new(&pair.file_a)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        let ext_b = Path::new(&pair.file_b)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let mut kind_a = if effective_mode != SignatureFilterMode::Off {
            source_cache
                .get(&pair.file_a)
                .and_then(|s| s.as_deref())
                .map(|src| classify_span_signature(src, ext_a, pair.start_line_a, pair.end_line_a))
                .unwrap_or(SignatureSpanKind::ExecutableCode)
        } else {
            SignatureSpanKind::ExecutableCode
        };
        let mut kind_b = if effective_mode != SignatureFilterMode::Off {
            source_cache
                .get(&pair.file_b)
                .and_then(|s| s.as_deref())
                .map(|src| classify_span_signature(src, ext_b, pair.start_line_b, pair.end_line_b))
                .unwrap_or(SignatureSpanKind::ExecutableCode)
        } else {
            SignatureSpanKind::ExecutableCode
        };

        let mut matched_custom_a = false;
        let mut matched_custom_b = false;
        if !custom_patterns.is_empty() {
            if kind_a == SignatureSpanKind::ExecutableCode
                && let Some(src) = source_cache.get(&pair.file_a).and_then(|s| s.as_deref())
            {
                let snippet = extract_line_slice(src, pair.start_line_a, pair.end_line_a);
                if matches_custom_signature_patterns(&snippet, &custom_patterns) {
                    kind_a = SignatureSpanKind::TypeHintBoilerplate;
                    matched_custom_a = true;
                }
            }
            if kind_b == SignatureSpanKind::ExecutableCode
                && let Some(src) = source_cache.get(&pair.file_b).and_then(|s| s.as_deref())
            {
                let snippet = extract_line_slice(src, pair.start_line_b, pair.end_line_b);
                if matches_custom_signature_patterns(&snippet, &custom_patterns) {
                    kind_b = SignatureSpanKind::TypeHintBoilerplate;
                    matched_custom_b = true;
                }
            }
        }

        if matched_custom_a && matched_custom_b {
            return false;
        }

        !should_filter_signature_pair(kind_a, kind_b, &pair.clone_type, effective_mode)
    });
}

fn extract_line_slice(source: &str, start_line: usize, end_line: usize) -> String {
    let start_idx = start_line.saturating_sub(1);
    source
        .lines()
        .skip(start_idx)
        .take(end_line.saturating_sub(start_idx))
        .collect::<Vec<_>>()
        .join("\n")
}
