#![forbid(unsafe_code)]

use crate::cache::find_workspace_root;
use crate::grammar::get_grammar_for_path;
use crate::policy::PolicyEngine;
use crate::suppression::{PathIgnoreFilter, SuppressionEngine};
use crate::types::{DEFAULT_RULES_FILE, ScanConfig};
use ignore::WalkBuilder;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub fn init_suppression_engine(config: &ScanConfig) -> SuppressionEngine {
    SuppressionEngine::discover(
        Path::new(&config.directory),
        config.cddmignore_path.as_deref().map(Path::new),
        config.ignore_tests,
        config.ignore_mocks,
        config.ignore_generated,
    )
}

pub fn init_policy_engine(config: &ScanConfig) -> PolicyEngine {
    if let Some(path_str) = &config.rules_path {
        PolicyEngine::from_file(Path::new(path_str)).unwrap_or_else(|_| PolicyEngine::empty())
    } else {
        let dir_path = Path::new(&config.directory);
        let root_rules = dir_path.join(DEFAULT_RULES_FILE);
        let ws_rules = find_workspace_root(dir_path).join(DEFAULT_RULES_FILE);
        let rules_file = if root_rules.exists() {
            Some(root_rules)
        } else if ws_rules.exists() {
            Some(ws_rules)
        } else {
            None
        };

        if let Some(path) = rules_file {
            PolicyEngine::from_file(&path).unwrap_or_else(|_| PolicyEngine::empty())
        } else {
            PolicyEngine::empty()
        }
    }
}

pub fn discover_candidate_files(
    config: &ScanConfig,
    suppression_engine: &SuppressionEngine,
    cancel_flag: &Arc<AtomicBool>,
) -> Result<Vec<PathBuf>, String> {
    let respect_ignore = !config.include_ignored;
    let dir_path = Path::new(&config.directory);
    let ignore_filter = PathIgnoreFilter::from_suppression(
        dir_path,
        suppression_engine.clone(),
        &config.ignore_patterns,
    );
    let prune_filter = ignore_filter.clone();
    let mut builder = WalkBuilder::new(&config.directory);

    builder
        .hidden(!config.include_ignored)
        .parents(true)
        .git_ignore(respect_ignore)
        .git_global(respect_ignore)
        .git_exclude(respect_ignore)
        .ignore(respect_ignore)
        .filter_entry(move |entry| {
            if entry.depth() > 0 && entry.file_type().is_some_and(|ft| ft.is_dir()) {
                return !prune_filter.can_prune_dir(entry.path());
            }
            true
        });

    if respect_ignore {
        builder.add_custom_ignore_filename(".gitignore");

        let root_ignore = dir_path.join(".gitignore");
        let ws_root = find_workspace_root(dir_path);
        let ws_ignore = ws_root.join(".gitignore");

        if root_ignore.exists() {
            let _ = builder.add_ignore(root_ignore);
        } else if ws_ignore.exists() {
            let _ = builder.add_ignore(ws_ignore);
        }
    }

    let mut files_to_process = Vec::new();

    for result in builder.build() {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err("Scan cancelled".to_string());
        }
        if let Ok(entry) = result
            && entry.path().is_file()
            && let Some(grammar) = get_grammar_for_path(entry.path())
            && (config.languages.is_empty()
                || config.languages.iter().any(|lang| lang == grammar.name))
            && !ignore_filter.is_ignored(entry.path(), false)
            && !suppression_engine.is_path_ignored_in_root(dir_path, entry.path(), None)
        {
            files_to_process.push(entry.path().to_path_buf());
        }
    }

    files_to_process.sort();
    Ok(files_to_process)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_native_gitignore_traversal_and_override() {
        let dir = tempdir().unwrap();
        let root = dir.path();

        // Create .gitignore
        fs::write(root.join(".gitignore"), "ignored.rs\nbuild_output/\n").unwrap();

        // Create files
        fs::write(root.join("main.rs"), "fn main() { println!(\"hello\"); }").unwrap();
        fs::write(
            root.join("ignored.rs"),
            "fn ignored() { println!(\"ignore\"); }",
        )
        .unwrap();

        let build_dir = root.join("build_output");
        fs::create_dir_all(&build_dir).unwrap();
        fs::write(build_dir.join("out.rs"), "fn out() { println!(\"out\"); }").unwrap();

        let cancel_flag = Arc::new(AtomicBool::new(false));
        let suppression = SuppressionEngine::default_engine();

        // 1. Default: respect .gitignore
        let default_config = ScanConfig {
            directory: root.to_string_lossy().to_string(),
            include_ignored: false,
            ignore_patterns: vec![],
            ..Default::default()
        };
        let discovered =
            discover_candidate_files(&default_config, &suppression, &cancel_flag).unwrap();
        let filenames: Vec<String> = discovered
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();

        assert!(filenames.iter().any(|name| name == "main.rs"));
        assert!(!filenames.iter().any(|name| name == "ignored.rs"));
        assert!(!filenames.iter().any(|name| name == "out.rs"));

        // 2. Override: include_ignored = true
        let include_config = ScanConfig {
            directory: root.to_string_lossy().to_string(),
            include_ignored: true,
            ignore_patterns: vec![],
            ..Default::default()
        };
        let discovered_all =
            discover_candidate_files(&include_config, &suppression, &cancel_flag).unwrap();
        let all_filenames: Vec<String> = discovered_all
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();

        assert!(all_filenames.iter().any(|name| name == "main.rs"));
        assert!(all_filenames.iter().any(|name| name == "ignored.rs"));
        assert!(all_filenames.iter().any(|name| name == "out.rs"));
    }

    #[test]
    fn test_nested_gitignore_traversal() {
        let dir = tempdir().unwrap();
        let root = dir.path();

        let sub_dir = root.join("packages").join("pkg_a");
        fs::create_dir_all(&sub_dir).unwrap();

        fs::write(root.join("root.rs"), "fn root() {}").unwrap();
        fs::write(sub_dir.join("kept.rs"), "fn kept() {}").unwrap();
        fs::write(sub_dir.join("nested_ignored.rs"), "fn nested() {}").unwrap();
        fs::write(sub_dir.join(".gitignore"), "nested_ignored.rs\n").unwrap();

        let cancel_flag = Arc::new(AtomicBool::new(false));
        let suppression = SuppressionEngine::default_engine();

        let config = ScanConfig {
            directory: root.to_string_lossy().to_string(),
            include_ignored: false,
            ignore_patterns: vec![],
            ..Default::default()
        };
        let discovered = discover_candidate_files(&config, &suppression, &cancel_flag).unwrap();
        let filenames: Vec<String> = discovered
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();

        assert!(filenames.iter().any(|name| name == "root.rs"));
        assert!(filenames.iter().any(|name| name == "kept.rs"));
        assert!(!filenames.iter().any(|name| name == "nested_ignored.rs"));
    }

    #[test]
    fn test_no_ignore_tests_includes_test_directories_and_files() {
        let dir = tempdir().unwrap();
        let root = dir.path();

        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("tests")).unwrap();
        fs::create_dir_all(root.join("mocks")).unwrap();
        fs::create_dir_all(root.join("node_modules/pkg")).unwrap();

        fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(root.join("src/app.test.ts"), "export const t = 1;").unwrap();
        fs::write(root.join("src/app.spec.ts"), "export const s = 1;").unwrap();
        fs::write(root.join("tests/integration.rs"), "fn it_works() {}").unwrap();
        fs::write(root.join("mocks/fixture.ts"), "export const m = 1;").unwrap();
        fs::write(root.join("node_modules/pkg/index.js"), "const x = 1;").unwrap();

        let cancel_flag = Arc::new(AtomicBool::new(false));

        // 1. Default ScanConfig excludes tests, mocks, and node_modules
        let default_cfg = ScanConfig {
            directory: root.to_string_lossy().to_string(),
            ..Default::default()
        };
        let default_sup = init_suppression_engine(&default_cfg);
        let default_files =
            discover_candidate_files(&default_cfg, &default_sup, &cancel_flag).unwrap();
        let default_names: Vec<String> = default_files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(default_names, vec!["main.rs"]);

        // 2. Disabling ignore_tests & ignore_mocks includes tests/, *.test.*, *.spec.*, mocks/
        //    while DEFAULT_IGNORE_PATTERNS still excludes node_modules/
        let include_tests_cfg = ScanConfig {
            directory: root.to_string_lossy().to_string(),
            ignore_tests: false,
            ignore_mocks: false,
            ..Default::default()
        };
        let include_sup = init_suppression_engine(&include_tests_cfg);
        let all_files =
            discover_candidate_files(&include_tests_cfg, &include_sup, &cancel_flag).unwrap();
        let all_names: Vec<String> = all_files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(all_names.iter().any(|n| n == "main.rs"));
        assert!(all_names.iter().any(|n| n == "app.test.ts"));
        assert!(all_names.iter().any(|n| n == "app.spec.ts"));
        assert!(all_names.iter().any(|n| n == "integration.rs"));
        assert!(all_names.iter().any(|n| n == "fixture.ts"));
        assert!(!all_names.iter().any(|n| n == "index.js"));

        // 3. Targeting tests/ directly with ignore_tests = false discovers files inside tests/
        let tests_dir_cfg = ScanConfig {
            directory: root.join("tests").to_string_lossy().to_string(),
            ignore_tests: false,
            ignore_mocks: false,
            ..Default::default()
        };
        let tests_dir_sup = init_suppression_engine(&tests_dir_cfg);
        let tests_dir_files =
            discover_candidate_files(&tests_dir_cfg, &tests_dir_sup, &cancel_flag).unwrap();
        assert_eq!(tests_dir_files.len(), 1);
        assert_eq!(
            tests_dir_files[0].file_name().unwrap().to_string_lossy(),
            "integration.rs"
        );
    }

    #[test]
    fn test_glob_ignore_patterns_and_rooted_cddmignore() {
        let dir = tempdir().unwrap();
        let root = dir.path();

        fs::create_dir_all(root.join("backup/local-replica/html")).unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("backup/local-replica/html/theme.js"),
            "export const dup = 1;",
        )
        .unwrap();
        fs::write(root.join("src/app.js"), "export const app = 2;").unwrap();

        let cancel_flag = Arc::new(AtomicBool::new(false));

        // 1. CLI/config glob `--ignore "backup/**"` excludes nested files outside CWD
        let glob_cfg = ScanConfig {
            directory: root.to_string_lossy().to_string(),
            ignore_patterns: vec!["backup/**".to_string()],
            ..Default::default()
        };
        let glob_sup = init_suppression_engine(&glob_cfg);
        let glob_files = discover_candidate_files(&glob_cfg, &glob_sup, &cancel_flag).unwrap();
        assert_eq!(glob_files.len(), 1);
        assert_eq!(glob_files[0].file_name().unwrap(), "app.js");

        // 2. `.cddmignore` with `backup/**` excludes nested files in tempdirs outside CWD
        fs::write(root.join(".cddmignore"), "backup/**\n").unwrap();
        let cddm_cfg = ScanConfig {
            directory: root.to_string_lossy().to_string(),
            ignore_patterns: vec![],
            ..Default::default()
        };
        let cddm_sup = init_suppression_engine(&cddm_cfg);
        let cddm_files = discover_candidate_files(&cddm_cfg, &cddm_sup, &cancel_flag).unwrap();
        assert_eq!(cddm_files.len(), 1);
        assert_eq!(cddm_files[0].file_name().unwrap(), "app.js");

        // 3. `.cddmignore` with `backup/` directory pattern also excludes nested files
        fs::write(root.join(".cddmignore"), "backup/\n").unwrap();
        let dir_sup = init_suppression_engine(&cddm_cfg);
        let dir_files = discover_candidate_files(&cddm_cfg, &dir_sup, &cancel_flag).unwrap();
        assert_eq!(dir_files.len(), 1);
        assert_eq!(dir_files[0].file_name().unwrap(), "app.js");
    }
}
