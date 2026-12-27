#![forbid(unsafe_code)]

use super::SuppressionEngine;
use crate::policy::compiled::add_glob_pattern_lines;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use std::path::{Path, PathBuf};

/// Normalizes a path to forward slashes, strips leading `./`, and strips `root_dir` when present.
pub fn strip_root_prefix(root_dir: &Path, path: &Path) -> String {
    let mut norm = path.to_string_lossy().replace('\\', "/");
    while let Some(rest) = norm.strip_prefix("./") {
        norm = rest.to_string();
    }

    let mut root_norm = root_dir.to_string_lossy().replace('\\', "/");
    while let Some(rest) = root_norm.strip_prefix("./") {
        root_norm = rest.to_string();
    }
    let root_trimmed = root_norm.trim_end_matches('/');

    if root_trimmed.is_empty() || root_trimmed == "." {
        return norm.trim_start_matches('/').to_string();
    }

    if let Some(rest) = norm.strip_prefix(root_trimmed)
        && (rest.is_empty() || rest.starts_with('/'))
    {
        return rest.trim_start_matches('/').to_string();
    }

    #[cfg(target_os = "windows")]
    {
        let norm_lower = norm.to_lowercase();
        let root_lower = root_trimmed.to_lowercase();
        if norm_lower.starts_with(&root_lower) {
            let rest = &norm[root_trimmed.len()..];
            if rest.is_empty() || rest.starts_with('/') {
                return rest.trim_start_matches('/').to_string();
            }
        }
    }

    if let Ok(rel) = path.strip_prefix(root_dir) {
        let mut rel_norm = rel.to_string_lossy().replace('\\', "/");
        while let Some(rest) = rel_norm.strip_prefix("./") {
            rel_norm = rest.to_string();
        }
        return rel_norm.trim_start_matches('/').to_string();
    }

    norm.trim_start_matches('/').to_string()
}

/// Compiles CLI/config glob ignore patterns into a `Gitignore` matcher with brace expansion.
pub fn compile_ignore_patterns(patterns: &[String]) -> Option<Gitignore> {
    let mut builder = GitignoreBuilder::new("");
    let mut count = 0usize;
    for pat in patterns {
        let trimmed = pat.trim();
        if !trimmed.is_empty() {
            add_glob_pattern_lines(&mut builder, trimmed);
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }
    builder.build().ok()
}

/// Unified path ignore filter combining `.cddmignore` path rules and explicit `--ignore` globs.
#[derive(Clone, Debug)]
pub struct PathIgnoreFilter {
    root_dir: PathBuf,
    suppression: SuppressionEngine,
    extra_matcher: Option<Gitignore>,
    has_negation: bool,
}

impl PathIgnoreFilter {
    /// Discovers `.cddmignore` from `cddmignore_path`, `root_dir`, or workspace root and combines
    /// strictly path-based rules (not test/mock/generated heuristics) with `extra_patterns`.
    pub fn discover(
        root_dir: &Path,
        cddmignore_path: Option<&Path>,
        extra_patterns: &[String],
    ) -> Self {
        let suppression =
            SuppressionEngine::discover(root_dir, cddmignore_path, false, false, false);
        Self::from_suppression(root_dir, suppression, extra_patterns)
    }

    /// Constructs a filter from an existing `SuppressionEngine` and explicit glob patterns.
    pub fn from_suppression(
        root_dir: &Path,
        suppression: SuppressionEngine,
        extra_patterns: &[String],
    ) -> Self {
        let extra_matcher = compile_ignore_patterns(extra_patterns);
        let has_negation = suppression.has_negation_rules()
            || extra_patterns
                .iter()
                .any(|p| p.trim_start().starts_with('!'));
        Self {
            root_dir: root_dir.to_path_buf(),
            suppression,
            extra_matcher,
            has_negation,
        }
    }

    /// Returns `true` when `path` is ignored by `.cddmignore` path rules or `extra_patterns`.
    pub fn is_ignored(&self, path: &Path, is_dir: bool) -> bool {
        if path == self.root_dir {
            return false;
        }
        let rel = strip_root_prefix(&self.root_dir, path);
        if rel.is_empty() {
            return false;
        }

        if self
            .suppression
            .is_path_ignored_by_rules(path, Some(&self.root_dir), is_dir)
        {
            return true;
        }

        if let Some(ref matcher) = self.extra_matcher
            && !Path::new(&rel).is_absolute()
            && matcher
                .matched_path_or_any_parents(Path::new(&rel), is_dir)
                .is_ignore()
        {
            return true;
        }

        false
    }

    /// Returns `true` when a directory can be safely pruned during traversal (no negation rules).
    pub fn can_prune_dir(&self, path: &Path) -> bool {
        !self.has_negation && self.is_ignored(path, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_strip_root_prefix_relative_and_nested() {
        let root = Path::new("/repo/project");
        let file = Path::new("/repo/project/backup/local-replica/package-lock.json");
        assert_eq!(
            strip_root_prefix(root, file),
            "backup/local-replica/package-lock.json"
        );
        assert_eq!(
            strip_root_prefix(Path::new("."), Path::new("./src/main.rs")),
            "src/main.rs"
        );
    }

    #[test]
    fn test_path_ignore_filter_cddmignore_glob_and_dir() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path();
        std::fs::write(root.join(".cddmignore"), "backup/**\narchive/\n").expect("write");

        let filter = PathIgnoreFilter::discover(root, None, &[]);
        assert!(filter.is_ignored(
            &root.join("backup/local-replica/html/package-lock.json"),
            false
        ));
        assert!(filter.is_ignored(&root.join("archive/old.lock"), false));
        assert!(filter.can_prune_dir(&root.join("archive")));
        assert!(!filter.is_ignored(&root.join("package-lock.json"), false));
        assert!(!filter.is_ignored(&root.join("src/index.ts"), false));
    }

    #[test]
    fn test_path_ignore_filter_extra_patterns_and_braces() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path();
        let filter =
            PathIgnoreFilter::discover(root, None, &["{backup,vendor_dump}/**".to_string()]);

        assert!(filter.is_ignored(&root.join("backup/nested/file.js"), false));
        assert!(filter.is_ignored(&root.join("vendor_dump/pkg/a.js"), false));
        assert!(!filter.is_ignored(&root.join("src/backup_helper.rs"), false));
    }

    #[test]
    fn test_path_ignore_filter_negation_disables_dir_prune() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path();
        std::fs::write(root.join(".cddmignore"), "backup/**\n!backup/keep.json\n").expect("write");

        let filter = PathIgnoreFilter::discover(root, None, &[]);
        assert!(!filter.can_prune_dir(&root.join("backup")));
        assert!(filter.is_ignored(&root.join("backup/drop.json"), false));
        assert!(!filter.is_ignored(&root.join("backup/keep.json"), false));
    }
}
