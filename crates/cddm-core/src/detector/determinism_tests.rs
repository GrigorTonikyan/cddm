#![forbid(unsafe_code)]

use super::run_scan;
use crate::types::{ScanConfig, ScanResult};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use tempfile::tempdir;
use tokio::sync::mpsc;

const ERRORS_PY: &str = r#"
class VcsDomainError(Exception):
    def __init__(
        self,
        message: str,
        code: str | None = None,
        status_code: int | None = None,
        provider: str | None = None,
        owner: str | None = None,
        repo: str | None = None,
        details: dict | None = None,
    ) -> None:
        super().__init__(message)
        self.code = code
        self.status_code = status_code
        self.provider = provider
        self.owner = owner
        self.repo = repo
        self.details = details or {}
"#;

const ISSUES_PY: &str = r#"
def suggest_enhancement(
    title: str,
    body: str | None = None,
    code: str | None = None,
    status_code: int | None = None,
    provider: str | None = None,
    owner: str | None = None,
    repo: str | None = None,
    details: dict | None = None,
) -> dict:
    payload = {"title": title.strip()}
    if body:
        payload["body"] = body.strip()
    return {"suggested": True, "payload": payload, "owner": owner, "repo": repo}
"#;

const RULES_TOML: &str = r#"
[[zero_duplication]]
name = "domain-errors-zero-duplication"
pattern = "src/forge_client/domain/**"
severity = "error"
"#;

fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

async fn exec_scan(config: ScanConfig) -> ScanResult {
    let (tx, _rx) = mpsc::channel(100);
    run_scan(config, tx, Arc::new(AtomicBool::new(false)))
        .await
        .expect("scan should succeed")
}

fn build_issue_353_workspace() -> tempfile::TempDir {
    let dir = tempdir().unwrap();
    let root = dir.path();
    write_file(&root.join("src/forge_client/domain/errors.py"), ERRORS_PY);
    write_file(&root.join("src/forge_client/mcp/issues.py"), ISSUES_PY);
    write_file(&root.join(".cddmrules.toml"), RULES_TOML);
    dir
}

#[tokio::test]
async fn test_issue_353_python_signatures_filtered_by_default() {
    let dir = build_issue_353_workspace();
    for min_tokens in [30, 50] {
        let cfg = ScanConfig {
            directory: dir.path().to_string_lossy().to_string(),
            min_tokens,
            ignore_patterns: vec![],
            enable_cache: false,
            ignore_tests: false,
            ignore_mocks: false,
            ..Default::default()
        };
        let res = exec_scan(cfg).await;
        assert_eq!(
            res.total_clones, 0,
            "min_tokens={min_tokens} should filter pure Python signature NearMiss"
        );
        assert!(
            res.policy_violations.is_empty(),
            "zero_duplication policy should have 0 violations when signatures are filtered"
        );
    }
}

#[tokio::test]
async fn test_issue_353_deterministic_with_signature_filter_disabled() {
    let dir = build_issue_353_workspace();
    let base_cfg = ScanConfig {
        directory: dir.path().to_string_lossy().to_string(),
        min_tokens: 30,
        ignore_patterns: vec![],
        enable_cache: false,
        ignore_tests: false,
        ignore_mocks: false,
        ignore_signatures: false,
        threads: Some(1),
        ..Default::default()
    };

    let baseline = exec_scan(base_cfg.clone()).await;
    assert!(
        baseline.total_clones >= 1,
        "Expected Python signature NearMiss to be detected when ignore_signatures=false"
    );

    for run_idx in 0..20 {
        let mut cfg = base_cfg.clone();
        cfg.threads = if run_idx % 2 == 0 { Some(1) } else { Some(4) };
        let res = exec_scan(cfg).await;
        assert_eq!(
            res.clone_pairs, baseline.clone_pairs,
            "run {run_idx} clone_pairs drifted"
        );
        assert_eq!(
            res.clone_clusters, baseline.clone_clusters,
            "run {run_idx} clone_clusters drifted"
        );
        assert_eq!(
            res.duplication_percentage, baseline.duplication_percentage,
            "run {run_idx} duplication_percentage drifted"
        );
        assert_eq!(
            res.dry_health_score, baseline.dry_health_score,
            "run {run_idx} dry_health_score drifted"
        );
        assert_eq!(
            res.policy_violations, baseline.policy_violations,
            "run {run_idx} policy_violations drifted"
        );
    }
}

#[tokio::test]
async fn test_real_python_function_body_still_detected() {
    let dir = tempdir().unwrap();
    let body_a = r#"
def compute_invoice_total(
    subtotal: float,
    discount: float | None = None,
    tax_rate: float | None = None,
) -> float:
    base = subtotal - (discount or 0.0)
    if base < 0.0:
        base = 0.0
    rate = tax_rate if tax_rate is not None else 0.15
    tax = base * rate
    shipping = 10.0 if base < 100.0 else 0.0
    return round(base + tax + shipping, 2)
"#;
    let body_b = r#"
def calculate_order_total(
    amount: float,
    coupon: float | None = None,
    vat_rate: float | None = None,
) -> float:
    net = amount - (coupon or 0.0)
    if net < 0.0:
        net = 0.0
    rate = vat_rate if vat_rate is not None else 0.15
    vat = net * rate
    delivery = 10.0 if net < 100.0 else 0.0
    return round(net + vat + delivery, 2)
"#;
    write_file(&dir.path().join("src/billing.py"), body_a);
    write_file(&dir.path().join("src/orders.py"), body_b);

    let cfg = ScanConfig {
        directory: dir.path().to_string_lossy().to_string(),
        min_tokens: 30,
        ignore_patterns: vec![],
        enable_cache: false,
        ignore_tests: false,
        ignore_mocks: false,
        ignore_signatures: true,
        ..Default::default()
    };
    let res = exec_scan(cfg).await;
    assert!(
        res.total_clones >= 1,
        "Duplicated Python function bodies must still be detected with ignore_signatures=true"
    );
}

#[tokio::test]
async fn test_cddmignore_signature_filter_modes() {
    let dir = build_issue_353_workspace();
    write_file(
        &dir.path().join(".cddmignore"),
        "[signature-filter] **/*.py mode=off\n",
    );
    let cfg_off = ScanConfig {
        directory: dir.path().to_string_lossy().to_string(),
        min_tokens: 30,
        ignore_patterns: vec![],
        enable_cache: false,
        ignore_tests: false,
        ignore_mocks: false,
        ignore_signatures: true,
        ..Default::default()
    };
    let res_off = exec_scan(cfg_off).await;
    assert!(
        res_off.total_clones >= 1,
        "[signature-filter] mode=off should disable filtering for matching Python files"
    );

    // Verify mode=all filters exact typed-model clones too.
    let model_dir = tempdir().unwrap();
    let model_src = r#"
class PayloadModel:
    alpha: str | None = None
    beta: str | None = None
    gamma: int | None = None
    delta: int | None = None
    epsilon: bool | None = None
    zeta: list | None = None
"#;
    write_file(&model_dir.path().join("src/models/a.py"), model_src);
    write_file(&model_dir.path().join("src/models/b.py"), model_src);

    let cfg_default = ScanConfig {
        directory: model_dir.path().to_string_lossy().to_string(),
        min_tokens: 20,
        ignore_patterns: vec![],
        enable_cache: false,
        ignore_tests: false,
        ignore_mocks: false,
        ignore_signatures: true,
        ..Default::default()
    };
    let res_default = exec_scan(cfg_default.clone()).await;
    assert!(
        res_default.total_clones >= 1,
        "Default mode=signatures should keep exact typed-field clones"
    );

    write_file(
        &model_dir.path().join(".cddmignore"),
        "[signature-filter] src/models/** mode=all\n",
    );
    let res_all = exec_scan(cfg_default).await;
    assert_eq!(
        res_all.total_clones, 0,
        "[signature-filter] mode=all should filter even exact type-hint boilerplate clones"
    );
}

#[tokio::test]
async fn test_custom_signature_patterns_under_scan_policy() {
    let dir = build_issue_353_workspace();
    let cfg = ScanConfig {
        directory: dir.path().to_string_lossy().to_string(),
        min_tokens: 30,
        ignore_patterns: vec![],
        enable_cache: false,
        ignore_tests: false,
        ignore_mocks: false,
        ignore_signatures: false,
        ignore_signature_patterns: vec![
            r"^def\s+\w+\($".to_string(),
            r"^self,?$".to_string(),
            r"^\w+:\s*[\w\[\]\|\s]+=\s*None,?$".to_string(),
            r"^\w+:\s*str,?$".to_string(),
            r"^\) -> [\w\[\]\|\s]+:$".to_string(),
        ],
        ..Default::default()
    };
    let res = exec_scan(cfg).await;
    assert_eq!(
        res.total_clones, 0,
        "Custom ignore_signature_patterns should suppress matching signature boilerplate"
    );
}

#[tokio::test]
async fn test_inline_ignore_signature_directive() {
    let dir = tempdir().unwrap();
    let src_a = r#"# cddm:ignore-signature
def handler_alpha(
    message: str,
    code: str | None = None,
    status_code: int | None = None,
    provider: str | None = None,
    owner: str | None = None,
    repo: str | None = None,
) -> None:
    print("alpha")
"#;
    let src_b = r#"def handler_beta(
    title: str,
    code: str | None = None,
    status_code: int | None = None,
    provider: str | None = None,
    owner: str | None = None,
    repo: str | None = None,
) -> None:
    print("beta")
"#;
    write_file(&dir.path().join("src/a.py"), src_a);
    write_file(&dir.path().join("src/b.py"), src_b);

    let cfg = ScanConfig {
        directory: dir.path().to_string_lossy().to_string(),
        min_tokens: 25,
        ignore_patterns: vec![],
        enable_cache: false,
        ignore_tests: false,
        ignore_mocks: false,
        ignore_signatures: false,
        ..Default::default()
    };
    let res = exec_scan(cfg).await;
    assert_eq!(
        res.total_clones, 0,
        "Inline # cddm:ignore-signature directive should suppress the multi-line signature"
    );
}
