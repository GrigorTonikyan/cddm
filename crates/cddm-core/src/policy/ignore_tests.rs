#![forbid(unsafe_code)]

use crate::detector::run_scan;
use crate::policy::{PolicyEngine, evaluate_dead_code_policy_with_options};
use crate::types::{PolicyEvaluationOptions, ScanConfig, ScanResult};
use std::fs;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use tempfile::tempdir;
use tokio::sync::mpsc;

#[test]
fn test_forbidden_files_honor_cddmignore_and_ignore_patterns() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();

    let backup_lock =
        root.join("backup/local-replica/html/wp-content/plugins/foo/package-lock.json");
    fs::create_dir_all(backup_lock.parent().unwrap()).expect("mkdir backup");
    fs::write(&backup_lock, "{}").expect("write backup lock");

    let root_lock = root.join("package-lock.json");
    fs::write(&root_lock, "{}").expect("write root lock");

    let rules_toml = r#"
[[forbidden_files]]
name = "banned-legacy-tooling"
patterns = ["package-lock.json"]
severity = "error"
"#;
    let engine = rules_toml.parse::<PolicyEngine>().expect("parse rules");
    let scan_result = ScanResult {
        scan_id: "issue-370".to_string(),
        target_directory: Some(root.to_string_lossy().to_string()),
        ..Default::default()
    };

    // 1. Without ignore rules, both root and backup lockfiles are reported.
    let all_eval = engine.evaluate_with_options(&scan_result, &PolicyEvaluationOptions::default());
    assert_eq!(all_eval.error_count, 2);

    // 2. With `.cddmignore` containing `backup/**`, only root lockfile is reported.
    fs::write(root.join(".cddmignore"), "backup/**\n").expect("write .cddmignore");
    let cddmignore_eval =
        engine.evaluate_with_options(&scan_result, &PolicyEvaluationOptions::default());
    assert_eq!(cddmignore_eval.error_count, 1);
    assert_eq!(cddmignore_eval.violations[0].file_a, "package-lock.json");

    // 3. With explicit `ignore_patterns: ["backup/**"]` and no `.cddmignore`.
    fs::remove_file(root.join(".cddmignore")).expect("remove .cddmignore");
    let opts = PolicyEvaluationOptions {
        ignore_patterns: vec!["backup/**".to_string()],
        ..Default::default()
    };
    let glob_eval = engine.evaluate_with_options(&scan_result, &opts);
    assert_eq!(glob_eval.error_count, 1);
    assert_eq!(glob_eval.violations[0].file_a, "package-lock.json");

    // 4. With custom `cddmignore_path`.
    let custom_ignore = root.join("custom.cddmignore");
    fs::write(&custom_ignore, "backup/\n").expect("write custom ignore");
    let custom_opts = PolicyEvaluationOptions {
        cddmignore_path: Some(custom_ignore.to_string_lossy().to_string()),
        ..Default::default()
    };
    let custom_eval = engine.evaluate_with_options(&scan_result, &custom_opts);
    assert_eq!(custom_eval.error_count, 1);
    assert_eq!(custom_eval.violations[0].file_a, "package-lock.json");
}

#[test]
fn test_all_disk_policy_evaluators_honor_cddmignore() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();

    fs::create_dir_all(root.join("backup/app/ignored")).expect("mkdir backup");
    fs::create_dir_all(root.join("src")).expect("mkdir src");
    fs::write(root.join(".cddmignore"), "backup/**\n").expect("write .cddmignore");

    // Prohibited pattern, emoji, and oversized line count inside backup/
    let backup_file = root.join("backup/app/ignored/page.tsx");
    fs::write(
        &backup_file,
        "NODE_TLS_REJECT_UNAUTHORIZED=0\n// \u{1F600}\nline3\nline4\nline5\nline6\n",
    )
    .expect("write backup file");

    // Clean README for route docs check
    fs::write(root.join("README.md"), "# App\n").expect("write readme");
    fs::write(root.join("src/ok.ts"), "export const ok = 1;\n").expect("write src");

    let rules_toml = r#"
zero_emojis = true

[[prohibited_patterns]]
name = "no-tls-bypass"
pattern = "NODE_TLS_REJECT_UNAUTHORIZED=0"
pattern_type = "regex"
severity = "error"

[[line_budgets]]
name = "max-3-lines"
pattern = "**/*.tsx"
max_file_lines = 3
severity = "error"

[route_docs_sync]
name = "route-docs"
framework = "nextjs"
routes_dir = "backup/app"
doc_file = "README.md"
severity = "error"
"#;
    let engine = rules_toml.parse::<PolicyEngine>().expect("parse rules");
    let scan_result = ScanResult {
        scan_id: "issue-370-all".to_string(),
        target_directory: Some(root.to_string_lossy().to_string()),
        ..Default::default()
    };

    let eval = engine.evaluate_with_options(&scan_result, &PolicyEvaluationOptions::default());
    assert!(
        eval.violations.is_empty(),
        "Expected zero violations for ignored backup/** files, got: {:?}",
        eval.violations
    );
}

#[tokio::test]
async fn test_run_scan_with_ignore_patterns_and_zero_source_files() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();

    let backup_lock = root.join("backup/local-replica/package-lock.json");
    fs::create_dir_all(backup_lock.parent().unwrap()).expect("mkdir");
    fs::write(&backup_lock, "{}").expect("write backup lock");

    let rules_path = root.join(".cddmrules.toml");
    fs::write(
        &rules_path,
        "[[forbidden_files]]\nname = \"banned-legacy-tooling\"\npatterns = [\"package-lock.json\"]\nseverity = \"error\"\n",
    )
    .expect("write rules");

    let (tx, _rx) = mpsc::channel(16);
    let cancel = Arc::new(AtomicBool::new(false));

    // Ignored via --ignore "backup/**" -> 0 violations even with 0 source files
    let cfg_ignored = ScanConfig {
        directory: root.to_string_lossy().to_string(),
        ignore_patterns: vec!["backup/**".to_string()],
        rules_path: Some(rules_path.to_string_lossy().to_string()),
        enforce_policies: true,
        enable_cache: false,
        ..Default::default()
    };
    let res_ignored = run_scan(cfg_ignored, tx.clone(), cancel.clone())
        .await
        .expect("run_scan ignored");
    assert_eq!(res_ignored.total_files, 0);
    assert!(res_ignored.policy_violations.is_empty());

    // Without ignore -> still evaluates [[forbidden_files]]
    let cfg_unignored = ScanConfig {
        directory: root.to_string_lossy().to_string(),
        ignore_patterns: vec![],
        rules_path: Some(rules_path.to_string_lossy().to_string()),
        enforce_policies: true,
        enable_cache: false,
        ..Default::default()
    };
    let res_unignored = run_scan(cfg_unignored, tx.clone(), cancel.clone())
        .await
        .expect("run_scan unignored");
    assert_eq!(res_unignored.policy_violations.len(), 1);
    assert_eq!(
        res_unignored.policy_violations[0].rule_name,
        "banned-legacy-tooling"
    );

    // Non-grammar forbidden file (total_files == 0) is also evaluated
    let zero_dir = tempdir().expect("zero tempdir");
    fs::write(zero_dir.path().join("yarn.lock"), "# lock").expect("write yarn.lock");
    let zero_rules = zero_dir.path().join(".cddmrules.toml");
    fs::write(
        &zero_rules,
        "[[forbidden_files]]\nname = \"banned-yarn\"\npatterns = [\"yarn.lock\"]\nseverity = \"error\"\n",
    )
    .expect("write zero rules");
    let cfg_zero = ScanConfig {
        directory: zero_dir.path().to_string_lossy().to_string(),
        ignore_patterns: vec![],
        rules_path: Some(zero_rules.to_string_lossy().to_string()),
        enforce_policies: true,
        enable_cache: false,
        ..Default::default()
    };
    let res_zero = run_scan(cfg_zero, tx, cancel)
        .await
        .expect("run_scan zero files");
    assert_eq!(res_zero.total_files, 0);
    assert_eq!(res_zero.policy_violations.len(), 1);
    assert_eq!(res_zero.policy_violations[0].rule_name, "banned-yarn");
}

#[tokio::test]
async fn test_evaluate_dead_code_policy_honors_ignore_patterns() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();

    fs::create_dir_all(root.join("backup")).expect("mkdir backup");
    fs::write(
        root.join("backup/dead.ts"),
        "export function unusedLegacyHelper(a: number, b: number) { const c = a + b; const d = c * 2; return d + a + b; }\n",
    )
    .expect("write dead.ts");

    let rules_toml = "[dead_code]\nfail_on_findings = true\nmax_items = 0\nmin_tokens = 10\nstatic_only = true\n";
    let engine = rules_toml.parse::<PolicyEngine>().expect("parse rules");
    let opts = PolicyEvaluationOptions {
        ignore_patterns: vec!["backup/**".to_string()],
        ..Default::default()
    };

    let violations =
        evaluate_dead_code_policy_with_options(&root.to_string_lossy(), engine.config(), &opts)
            .await
            .expect("dead code policy eval");
    assert!(violations.is_empty());
}
