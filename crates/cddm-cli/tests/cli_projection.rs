#![forbid(unsafe_code)]

use std::process::Command;

fn cddm_bin() -> &'static str {
    env!("CARGO_BIN_EXE_cddm")
}

#[test]
fn test_cli_scan_json_compact_by_default_and_full_opt_in() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let block = (0..12)
        .map(|i| format!("  const v{i} = n + {i};"))
        .collect::<Vec<_>>()
        .join("\n");

    std::fs::write(
        root.join("a.ts"),
        format!("export function fnA(n: number) {{\n{block}\n  return v11;\n}}\n"),
    )
    .expect("write a.ts");
    std::fs::write(
        root.join("b.ts"),
        format!("export function fnB(n: number) {{\n{block}\n  return v11;\n}}\n"),
    )
    .expect("write b.ts");

    let compact_out = Command::new(cddm_bin())
        .args([
            "scan",
            &root.to_string_lossy(),
            "--min-tokens",
            "10",
            "--format",
            "json",
            "--no-cache",
        ])
        .output()
        .expect("run cddm scan json");
    assert!(compact_out.status.success());
    let compact_json: serde_json::Value =
        serde_json::from_slice(&compact_out.stdout).expect("valid compact json");
    assert_eq!(compact_json["summary_mode"], true);
    assert!(compact_json["top_clusters"].is_array());
    assert!(compact_json.get("clone_pairs").is_none());
    assert_eq!(compact_json["_meta"]["detail"], "compact");
    assert!(
        compact_json["_meta"]["total_clusters"]
            .as_u64()
            .unwrap_or(0)
            >= 1
    );
    assert_eq!(
        compact_json["_meta"]["total_clusters"],
        compact_json["total_clusters"]
    );

    let full_out = Command::new(cddm_bin())
        .args([
            "scan",
            &root.to_string_lossy(),
            "--min-tokens",
            "10",
            "--format",
            "json",
            "--detail",
            "full",
            "--no-cache",
        ])
        .output()
        .expect("run cddm scan json --detail full");
    assert!(full_out.status.success());
    let full_json: serde_json::Value =
        serde_json::from_slice(&full_out.stdout).expect("valid full json");
    assert!(full_json["clone_pairs"].is_array());
    assert_eq!(full_json["_meta"]["detail"], "full");
}

#[test]
fn test_cli_rules_and_dead_code_projection_flags() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    let big = (0..12)
        .map(|i| format!("export const v{i} = {i};"))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(root.join("oversized.ts"), format!("{big}\n")).expect("write oversized.ts");
    let rules_path = root.join(".cddmrules.toml");
    std::fs::write(
        &rules_path,
        "[[line_budgets]]\nname = \"max-5\"\npattern = \"**/*.ts\"\nmax_file_lines = 5\nseverity = \"error\"\n",
    )
    .expect("write rules");

    let rules_out = Command::new(cddm_bin())
        .args([
            "rules",
            "check",
            &root.to_string_lossy(),
            "--rules",
            &rules_path.to_string_lossy(),
            "--format",
            "json",
            "--detail",
            "compact",
            "--top",
            "2",
            "--fields",
            "passed,total_violations,top_violations,rule_name",
            "--max-bytes",
            "4096",
        ])
        .output()
        .expect("run cddm rules check json");
    assert!(rules_out.status.success());
    let rules_json: serde_json::Value =
        serde_json::from_slice(&rules_out.stdout).expect("valid rules json");
    assert_eq!(rules_json["passed"], false);
    assert_eq!(rules_json["_meta"]["total_violations"], 1);
    assert_eq!(rules_json["top_violations"][0]["rule_name"], "max-5");

    let dc_out = Command::new(cddm_bin())
        .args([
            "dead-code",
            &root.to_string_lossy(),
            "--min-tokens",
            "5",
            "--static-only",
            "--format",
            "json",
            "--detail",
            "compact",
            "--max-bytes",
            "4096",
        ])
        .output()
        .expect("run cddm dead-code json");
    assert!(dc_out.status.success());
    let dc_json: serde_json::Value =
        serde_json::from_slice(&dc_out.stdout).expect("valid dead-code json");
    assert_eq!(dc_json["summary_mode"], true);
    assert_eq!(dc_json["_meta"]["detail"], "compact");
}
