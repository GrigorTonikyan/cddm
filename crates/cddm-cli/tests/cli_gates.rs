#![forbid(unsafe_code)]

use std::process::Command;

fn cddm_bin() -> &'static str {
    env!("CARGO_BIN_EXE_cddm")
}

#[test]
fn test_dead_code_cli_fail_gates_and_exit_codes() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    std::fs::write(
        root.join("sample.ts"),
        "function usedHelper(x: number): number {\n  return x + 1;\n}\n\n\
         function unusedHelper(y: number): number {\n\
           const a = y * 2;\n\
           const b = a + 3;\n\
           const c = b * 4;\n\
           const d = c - 5;\n\
           const e = d + 6;\n\
           return e;\n\
         }\n\n\
         export const value = usedHelper(41);\n",
    )
    .expect("write fixture");

    // Default without fail gate exits 0 even when findings exist
    let default_out = Command::new(cddm_bin())
        .args([
            "dead-code",
            &root.to_string_lossy(),
            "--min-tokens",
            "10",
            "--static-only",
        ])
        .output()
        .expect("run cddm dead-code");
    assert!(
        default_out.status.success(),
        "default dead-code should exit 0, stderr: {}",
        String::from_utf8_lossy(&default_out.stderr)
    );

    // --fail-on-findings exits non-zero when dead functions exist
    let fail_out = Command::new(cddm_bin())
        .args([
            "dead-code",
            &root.to_string_lossy(),
            "--min-tokens",
            "10",
            "--static-only",
            "--fail-on-findings",
        ])
        .output()
        .expect("run cddm dead-code --fail-on-findings");
    assert!(
        !fail_out.status.success(),
        "expected non-zero exit with --fail-on-findings, stdout: {}",
        String::from_utf8_lossy(&fail_out.stdout)
    );

    // --max-items 1000 exits 0
    let max_out = Command::new(cddm_bin())
        .args([
            "dead-code",
            &root.to_string_lossy(),
            "--min-tokens",
            "10",
            "--static-only",
            "--max-items",
            "1000",
        ])
        .output()
        .expect("run cddm dead-code --max-items 1000");
    assert!(
        max_out.status.success(),
        "expected exit 0 with --max-items 1000, stderr: {}",
        String::from_utf8_lossy(&max_out.stderr)
    );
}

#[test]
fn test_dead_code_cli_nextjs_app_router_entrypoints_zero_false_positives() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    std::fs::create_dir_all(root.join("app")).expect("create app dir");
    std::fs::write(
        root.join(".cddmrules.toml"),
        "[dead_code]\nmax_items = 0\nmin_tokens = 5\n",
    )
    .expect("write rules");
    std::fs::write(
        root.join("app/page.tsx"),
        "export default function HomePage() {\n  return <main><h1>Welcome Home</h1></main>;\n}\n",
    )
    .expect("write page.tsx");
    std::fs::write(
        root.join("app/layout.tsx"),
        "export default function RootLayout({ children }: { children: unknown }) {\n  return <html><body>{children}</body></html>;\n}\n",
    )
    .expect("write layout.tsx");
    std::fs::write(
        root.join("app/not-found.tsx"),
        "export default function NotFound() {\n  return <section><h2>Page Not Found</h2></section>;\n}\n",
    )
    .expect("write not-found.tsx");
    std::fs::write(
        root.join("app/robots.ts"),
        "export default function robots() {\n  return { rules: { userAgent: '*', allow: '/' } };\n}\n",
    )
    .expect("write robots.ts");
    std::fs::write(
        root.join("next.config.ts"),
        "const nextConfig = {\n  async redirects() {\n    return [{ source: '/old', destination: '/new', permanent: true }];\n  },\n};\nexport default nextConfig;\n",
    )
    .expect("write next.config.ts");

    let rules_path = root.join(".cddmrules.toml");
    let pass_out = Command::new(cddm_bin())
        .args([
            "dead-code",
            &root.to_string_lossy(),
            "--rules",
            &rules_path.to_string_lossy(),
            "--format",
            "json",
            "--detail",
            "full",
        ])
        .output()
        .expect("run cddm dead-code on nextjs fixture");
    assert!(
        pass_out.status.success(),
        "expected exit 0 on Next.js entrypoints, stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&pass_out.stdout),
        String::from_utf8_lossy(&pass_out.stderr)
    );

    let json: serde_json::Value =
        serde_json::from_slice(&pass_out.stdout).expect("parse dead-code JSON");
    assert_eq!(json["total_dead_items"], 0);
    assert_eq!(json["gate"]["passed"], true);
    let traces = json["reachability_summary"]["symbol_traces"]
        .as_array()
        .expect("symbol_traces array");
    for sym in ["HomePage", "RootLayout", "NotFound", "robots", "redirects"] {
        let trace = traces
            .iter()
            .find(|t| t["symbol_name"] == sym)
            .unwrap_or_else(|| panic!("missing trace for {sym}"));
        assert_eq!(trace["is_exported"], true, "{sym} should be exported");
    }

    // Adding an unexported dead helper must trip max_items = 0
    std::fs::write(
        root.join("app/page.tsx"),
        "export default function HomePage() {\n  return <main><h1>Welcome Home</h1></main>;\n}\n\n\
         function unusedHelper(y: number): number {\n\
           const a = y * 2;\n\
           const b = a + 3;\n\
           const c = b * 4;\n\
           const d = c - 5;\n\
           return d;\n\
         }\n",
    )
    .expect("update page.tsx with dead helper");

    let fail_out = Command::new(cddm_bin())
        .args([
            "dead-code",
            &root.to_string_lossy(),
            "--rules",
            &rules_path.to_string_lossy(),
            "--format",
            "json",
            "--detail",
            "full",
        ])
        .output()
        .expect("run cddm dead-code with dead helper");
    assert!(
        !fail_out.status.success(),
        "expected non-zero exit when dead helper is present"
    );
    let fail_json: serde_json::Value =
        serde_json::from_slice(&fail_out.stdout).expect("parse fail JSON");
    assert_eq!(fail_json["total_dead_items"], 1);
    assert_eq!(fail_json["gate"]["passed"], false);
}
