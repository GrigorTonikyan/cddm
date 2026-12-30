#![forbid(unsafe_code)]

use super::*;

#[test]
fn test_cross_package_reachability_classification() {
    let files = vec![
        (
            "crates/core/src/lib.rs".to_string(),
            "rs".to_string(),
            "pub fn shared_utility() -> bool { true }\nfn internal_helper() { let _ = 1; }"
                .to_string(),
        ),
        (
            "crates/cli/src/main.rs".to_string(),
            "rs".to_string(),
            "fn main() { let _ = shared_utility(); }".to_string(),
        ),
    ];

    let (dead_items, summary) = trace_cross_package_reachability(&files, ".", 1);

    assert!(summary.live_cross_package_symbols >= 1);
    let shared_trace = summary
        .symbol_traces
        .iter()
        .find(|t| t.symbol_name == "shared_utility");
    assert!(shared_trace.is_some());
    let trace = shared_trace.unwrap();
    assert_eq!(trace.status, ReachabilityStatus::LiveCrossPackage);

    let internal_dead = dead_items
        .iter()
        .find(|d| d.symbol_name == "internal_helper");
    assert!(internal_dead.is_some());
}

#[test]
fn test_unused_export_detection() {
    let files = vec![
        (
            "crates/core/src/codec.rs".to_string(),
            "rs".to_string(),
            "pub fn unused_exported_codec() -> usize { 42 }".to_string(),
        ),
        (
            "crates/cli/src/main.rs".to_string(),
            "rs".to_string(),
            "fn main() { let _ = 100; }".to_string(),
        ),
    ];

    let (dead_items, summary) = trace_cross_package_reachability(&files, ".", 1);

    assert_eq!(summary.unused_exported_symbols, 1);
    let codec_dead = dead_items
        .iter()
        .find(|d| d.symbol_name == "unused_exported_codec");
    assert!(codec_dead.is_some());
    let item = codec_dead.unwrap();
    assert!(item.is_exported);
    assert_eq!(item.confidence, 0.90);
}

#[test]
fn test_closing_brace_not_flagged_as_unreachable_statement() {
    // Reproducer from Gitea Issue #144
    let ts_code = r#"
function resolveWorkspacePath(moduleDir: string, moduleName: string): string | null {
  const workspacePaths = [
    resolve(moduleDir, '../../../../packages', moduleName),
    resolve(moduleDir, '../../../../apps', moduleName),
  ];

  for (const wsPath of workspacePaths) {
    if (existsSync(wsPath) && statSync(wsPath).isDirectory()) {
      return wsPath;
    }
  }

  return null;
}
"#;

    let files = vec![(
        "apps/cdn/src/manifest.ts".to_string(),
        "ts".to_string(),
        ts_code.to_string(),
    )];

    let (dead_items, _summary) = trace_cross_package_reachability(&files, ".", 1);

    let unreachable_blocks: Vec<_> = dead_items
        .iter()
        .filter(|d| d.kind == DeadCodeKind::UnreachableBlock)
        .collect();

    assert!(
        unreachable_blocks.is_empty(),
        "Expected zero unreachable blocks for valid TypeScript return statements, but found: {:?}",
        unreachable_blocks
    );
}

#[test]
fn test_actual_unreachable_statement_detected_in_typescript() {
    let ts_code = r#"
function calculate(n: number): number {
    return n * 2;
    const deadValue = 42;
}
"#;

    let files = vec![(
        "src/calc.ts".to_string(),
        "ts".to_string(),
        ts_code.to_string(),
    )];

    let (dead_items, _summary) = trace_cross_package_reachability(&files, ".", 1);

    let unreachable_blocks: Vec<_> = dead_items
        .iter()
        .filter(|d| d.kind == DeadCodeKind::UnreachableBlock)
        .collect();

    assert_eq!(
        unreachable_blocks.len(),
        1,
        "Expected exactly 1 unreachable block for deadValue statement, found: {:?}",
        unreachable_blocks
    );
    let dead_stmt = unreachable_blocks[0];
    assert_eq!(dead_stmt.symbol_name, "<unreachable_statement>");
    assert_eq!(dead_stmt.line_start, 4);
    assert_eq!(dead_stmt.line_end, 4);
}

#[test]
fn test_rust_return_closing_brace_not_flagged() {
    let rs_code = r#"
fn compute_total(a: i32, b: i32) -> i32 {
    return a + b;
}
"#;

    let files = vec![(
        "src/compute.rs".to_string(),
        "rs".to_string(),
        rs_code.to_string(),
    )];

    let (dead_items, _summary) = trace_cross_package_reachability(&files, ".", 1);

    let unreachable_blocks: Vec<_> = dead_items
        .iter()
        .filter(|d| d.kind == DeadCodeKind::UnreachableBlock)
        .collect();

    assert!(
        unreachable_blocks.is_empty(),
        "Expected no unreachable blocks for Rust return statement, found: {:?}",
        unreachable_blocks
    );
}

#[test]
fn test_nextjs_app_router_and_config_entrypoints_are_live_exported() {
    let files = vec![
        (
            "app/page.tsx".to_string(),
            "tsx".to_string(),
            "export default function HomePage() {\n  return <main><h1>Home</h1></main>;\n}\n"
                .to_string(),
        ),
        (
            "app/layout.tsx".to_string(),
            "tsx".to_string(),
            "export default function RootLayout({ children }: { children: React.ReactNode }) {\n  return <html><body>{children}</body></html>;\n}\n"
                .to_string(),
        ),
        (
            "app/not-found.tsx".to_string(),
            "tsx".to_string(),
            "export default function NotFound() {\n  return <section><h2>Not Found</h2></section>;\n}\n"
                .to_string(),
        ),
        (
            "app/about/page.tsx".to_string(),
            "tsx".to_string(),
            "export default async function AboutPage() {\n  return <article><p>About</p></article>;\n}\n"
                .to_string(),
        ),
        (
            "app/blog/[slug]/page.tsx".to_string(),
            "tsx".to_string(),
            "export async function generateMetadata() { return { title: 'Post' }; }\n\
             export async function generateStaticParams() { return [{ slug: 'hello' }]; }\n\
             export default async function BlogPostPage() { return <div>Post</div>; }\n"
                .to_string(),
        ),
        (
            "app/api/health/route.ts".to_string(),
            "ts".to_string(),
            "export async function GET() { return Response.json({ ok: true }); }\n".to_string(),
        ),
        (
            "app/robots.ts".to_string(),
            "ts".to_string(),
            "export default function robots() { return { rules: { userAgent: '*', allow: '/' } }; }\n"
                .to_string(),
        ),
        (
            "proxy.ts".to_string(),
            "ts".to_string(),
            "export function proxy(req: Request) { return req; }\n".to_string(),
        ),
        (
            "next.config.ts".to_string(),
            "ts".to_string(),
            "const nextConfig = {\n  async redirects() {\n    return [{ source: '/a', destination: '/b', permanent: true }];\n  },\n};\n\
             export default nextConfig;\n"
                .to_string(),
        ),
        (
            "app\\donate\\page.tsx".to_string(),
            "tsx".to_string(),
            "export default function DonatePage() { return <section>Donate</section>; }\n"
                .to_string(),
        ),
    ];

    let (dead_items, summary) = trace_cross_package_reachability(&files, ".", 1);
    assert!(
        dead_items.is_empty(),
        "Expected zero dead items for Next.js entrypoints, found: {:?}",
        dead_items
    );

    for sym in [
        "HomePage",
        "RootLayout",
        "NotFound",
        "AboutPage",
        "BlogPostPage",
        "generateMetadata",
        "generateStaticParams",
        "GET",
        "robots",
        "proxy",
        "redirects",
        "DonatePage",
    ] {
        let trace = summary
            .symbol_traces
            .iter()
            .find(|t| t.symbol_name == sym)
            .unwrap_or_else(|| panic!("Missing symbol trace for {sym}"));
        assert!(trace.is_exported, "{sym} should be marked is_exported=true");
        assert_eq!(
            trace.status,
            ReachabilityStatus::LiveInternal,
            "{sym} should be classified as LiveInternal"
        );
    }
}

#[test]
fn test_separate_default_export_binding_is_live_exported() {
    let files = vec![(
        "app/template.tsx".to_string(),
        "tsx".to_string(),
        "function SeparateLayout({ children }: { children: unknown }) { return <div>{children}</div>; }\n\
         export default SeparateLayout;\n"
            .to_string(),
    )];

    let (dead_items, summary) = trace_cross_package_reachability(&files, ".", 1);
    assert!(
        dead_items.is_empty(),
        "Separate default export should not be flagged: {:?}",
        dead_items
    );
    let trace = summary
        .symbol_traces
        .iter()
        .find(|t| t.symbol_name == "SeparateLayout")
        .expect("SeparateLayout trace");
    assert!(trace.is_exported);
    assert_eq!(trace.status, ReachabilityStatus::LiveInternal);
}

#[test]
fn test_unexported_helpers_in_nextjs_files_still_flagged_and_named_export_marked_exported() {
    let files = vec![
        (
            "app/page.tsx".to_string(),
            "tsx".to_string(),
            "export default function HomePage() { return <main>Home</main>; }\n\
             function unusedPageHelper(n: number): number { return n * 3 + 7; }\n"
                .to_string(),
        ),
        (
            "next.config.ts".to_string(),
            "ts".to_string(),
            "function unusedConfigHelper(x: string): string { return x.trim().toLowerCase(); }\n\
             const nextConfig = { async redirects() { return []; } };\n\
             export default nextConfig;\n"
                .to_string(),
        ),
        (
            "src/lib/utils.ts".to_string(),
            "ts".to_string(),
            "export function unusedNamedUtil(v: number): number { return v + 42; }\n".to_string(),
        ),
    ];

    let (dead_items, summary) = trace_cross_package_reachability(&files, ".", 1);
    let page_helper = dead_items
        .iter()
        .find(|d| d.symbol_name == "unusedPageHelper")
        .expect("unusedPageHelper should be flagged");
    assert!(!page_helper.is_exported);

    let cfg_helper = dead_items
        .iter()
        .find(|d| d.symbol_name == "unusedConfigHelper")
        .expect("unusedConfigHelper should be flagged");
    assert!(!cfg_helper.is_exported);

    let named_util = dead_items
        .iter()
        .find(|d| d.symbol_name == "unusedNamedUtil")
        .expect("unusedNamedUtil should still be flagged as unused export");
    assert!(named_util.is_exported);

    let named_trace = summary
        .symbol_traces
        .iter()
        .find(|t| t.symbol_name == "unusedNamedUtil")
        .expect("unusedNamedUtil trace");
    assert_eq!(named_trace.status, ReachabilityStatus::UnusedExport);
}
