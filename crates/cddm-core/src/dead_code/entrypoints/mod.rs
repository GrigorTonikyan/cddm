#![forbid(unsafe_code)]

mod bindings;

pub use bindings::{FileExportBindings, collect_file_export_bindings};

use bindings::has_default_keyword;

/// Visibility and export role of a discovered function or method declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExportVisibility {
    pub is_exported: bool,
    pub is_default_export: bool,
    pub is_exported_config_member: bool,
}

const JS_TS_EXTENSIONS: &[&str] = &["ts", "tsx", "js", "jsx", "mts", "mjs", "cts", "cjs"];

const STANDARD_ENTRYPOINT_NAMES: &[&str] = &[
    "main",
    "default",
    "init",
    "setup",
    "teardown",
    "test",
    "new",
    "run",
    "execute",
    "render",
    "App",
    "Root",
    "handle",
    "handler",
    "start",
    "default_config",
];

const NEXTJS_APP_ROUTER_STEMS: &[&str] = &[
    "page",
    "layout",
    "template",
    "loading",
    "error",
    "global-error",
    "not-found",
    "forbidden",
    "unauthorized",
    "default",
    "route",
    "robots",
    "sitemap",
    "manifest",
    "icon",
    "apple-icon",
    "opengraph-image",
    "twitter-image",
];

const NEXTJS_APP_ROUTER_NAMED_EXPORTS: &[&str] = &[
    "generateMetadata",
    "generateViewport",
    "generateStaticParams",
    "generateSitemaps",
    "generateImageMetadata",
    "GET",
    "POST",
    "PUT",
    "PATCH",
    "DELETE",
    "HEAD",
    "OPTIONS",
];

const NEXTJS_ROOT_CONVENTIONS: &[(&str, &[&str])] = &[
    ("middleware", &["middleware"]),
    ("proxy", &["proxy"]),
    ("instrumentation", &["register", "onRequestError"]),
    ("instrumentation-client", &["register", "onRequestError"]),
    ("mdx-components", &["useMDXComponents"]),
];

const NEXTJS_PAGES_ROUTER_NAMED_EXPORTS: &[&str] = &[
    "getStaticProps",
    "getStaticPaths",
    "getServerSideProps",
    "getInitialProps",
    "handler",
];

const NEXTJS_CONFIG_HOOK_METHODS: &[&str] = &[
    "redirects",
    "rewrites",
    "headers",
    "webpack",
    "generateBuildId",
    "exportPathMap",
    "loader",
];

const FRAMEWORK_CONFIG_PREFIXES: &[&str] = &[
    "next.config.",
    "vite.config.",
    "vitest.config.",
    "playwright.config.",
    "eslint.config.",
    "tailwind.config.",
    "postcss.config.",
    "astro.config.",
    "svelte.config.",
    "nuxt.config.",
    "remix.config.",
    "webpack.config.",
    "rollup.config.",
    "jest.config.",
];

const MAX_CONFIG_ANCESTOR_DEPTH: usize = 10;

/// Classifies visibility and export status for a function/method AST node.
pub fn classify_function_visibility(
    node: tree_sitter::Node,
    source: &str,
    name: &str,
    file_path: &str,
    file_exports: &FileExportBindings,
) -> ExportVisibility {
    let mut vis = ExportVisibility::default();

    if let Some(vis_node) = node.child_by_field_name("visibility")
        && source[vis_node.byte_range()].contains("pub")
    {
        vis.is_exported = true;
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        let text = &source[child.byte_range()];
        if text == "pub" || text == "export" || text == "public" {
            vis.is_exported = true;
        }
    }

    if let Some(parent) = node.parent() {
        if parent.kind() == "export_statement" {
            vis.is_exported = true;
            if has_default_before_node(parent, node, source) {
                vis.is_default_export = true;
            }
        }

        if node.kind() == "method_definition" && parent.kind() == "object" {
            classify_object_method_visibility(parent, source, file_exports, &mut vis);
            if let Some(file_name) = normalized_file_name(file_path)
                && is_next_config_file(file_name)
                && NEXTJS_CONFIG_HOOK_METHODS.contains(&name)
            {
                vis.is_exported = true;
                vis.is_exported_config_member = true;
            }
        }
    }

    if !name.is_empty() {
        if file_exports.default_exports.contains(name) {
            vis.is_exported = true;
            vis.is_default_export = true;
        } else if file_exports.named_exports.contains(name) {
            vis.is_exported = true;
        }
    }

    vis
}

fn classify_object_method_visibility(
    obj_node: tree_sitter::Node,
    source: &str,
    file_exports: &FileExportBindings,
    vis: &mut ExportVisibility,
) {
    let mut current = obj_node;
    for _ in 0..MAX_CONFIG_ANCESTOR_DEPTH {
        let Some(anc) = current.parent() else {
            break;
        };
        match anc.kind() {
            "export_statement" => {
                vis.is_exported = true;
                vis.is_exported_config_member = true;
                if has_default_keyword(anc, source) {
                    vis.is_default_export = true;
                }
                return;
            }
            "variable_declarator" => {
                let var_name = anc
                    .child_by_field_name("name")
                    .map(|n| source[n.byte_range()].trim())
                    .unwrap_or("");
                let directly_exported = anc
                    .parent()
                    .and_then(|p| p.parent())
                    .is_some_and(|gp| gp.kind() == "export_statement");
                if directly_exported {
                    vis.is_exported = true;
                    vis.is_exported_config_member = true;
                    return;
                }
                if file_exports.default_exports.contains(var_name) {
                    vis.is_exported = true;
                    vis.is_default_export = true;
                    vis.is_exported_config_member = true;
                    return;
                }
                if file_exports.named_exports.contains(var_name) {
                    vis.is_exported = true;
                    vis.is_exported_config_member = true;
                    return;
                }
                return;
            }
            "assignment_expression" => {
                if let Some(left) = anc.child_by_field_name("left") {
                    let left_text = source[left.byte_range()].trim();
                    if left_text == "module.exports" {
                        vis.is_exported = true;
                        vis.is_default_export = true;
                        vis.is_exported_config_member = true;
                        return;
                    }
                    if left_text.starts_with("exports.") {
                        vis.is_exported = true;
                        vis.is_exported_config_member = true;
                        return;
                    }
                }
                return;
            }
            "object"
            | "pair"
            | "array"
            | "call_expression"
            | "arguments"
            | "as_expression"
            | "satisfies_expression"
            | "type_assertion"
            | "parenthesized_expression"
            | "arrow_function"
            | "function_expression"
            | "return_statement"
            | "statement_block" => {
                current = anc;
            }
            _ => return,
        }
    }
}

fn has_default_before_node(
    export_node: tree_sitter::Node,
    target: tree_sitter::Node,
    source: &str,
) -> bool {
    let target_start = target.start_byte();
    let mut cursor = export_node.walk();
    for child in export_node.children(&mut cursor) {
        if child.start_byte() >= target_start {
            break;
        }
        if child.kind() == "default" || source[child.byte_range()].trim() == "default" {
            return true;
        }
    }
    false
}

/// Returns true for conventional cross-language entrypoint names.
pub fn is_standard_entrypoint_name(name: &str) -> bool {
    STANDARD_ENTRYPOINT_NAMES.contains(&name)
        || name.starts_with("test_")
        || name.ends_with("_test")
}

/// Returns true when a JS/TS symbol is loaded implicitly via `export default` or framework conventions.
pub fn is_framework_entrypoint(name: &str, file_path: &str, visibility: ExportVisibility) -> bool {
    let norm = file_path.replace('\\', "/");
    let Some(file_name) = norm.rsplit('/').next() else {
        return false;
    };
    let Some((stem, ext)) = file_name.rsplit_once('.') else {
        return false;
    };
    if !JS_TS_EXTENSIONS.contains(&ext.to_lowercase().as_str()) {
        return false;
    }

    if visibility.is_default_export {
        return true;
    }
    if visibility.is_exported_config_member && is_framework_config_file(file_name) {
        return true;
    }
    if is_next_config_file(file_name) && NEXTJS_CONFIG_HOOK_METHODS.contains(&name) {
        return true;
    }
    if !visibility.is_exported {
        return false;
    }

    let dir_segments: Vec<&str> = norm
        .split('/')
        .rev()
        .skip(1)
        .filter(|s| !s.is_empty() && *s != ".")
        .collect();

    if is_nextjs_app_router_file(&dir_segments, stem)
        && NEXTJS_APP_ROUTER_NAMED_EXPORTS.contains(&name)
    {
        return true;
    }
    if matches_nextjs_root_convention(stem, name) {
        return true;
    }
    if is_nextjs_pages_router_file(&dir_segments)
        && NEXTJS_PAGES_ROUTER_NAMED_EXPORTS.contains(&name)
    {
        return true;
    }

    false
}

fn normalized_file_name(file_path: &str) -> Option<&str> {
    let sep_idx = file_path.rfind(['/', '\\']);
    let name = match sep_idx {
        Some(idx) => &file_path[idx + 1..],
        None => file_path,
    };
    (!name.is_empty()).then_some(name)
}

fn is_next_config_file(file_name: &str) -> bool {
    file_name.to_lowercase().starts_with("next.config.")
}

fn is_framework_config_file(file_name: &str) -> bool {
    let lower = file_name.to_lowercase();
    FRAMEWORK_CONFIG_PREFIXES
        .iter()
        .any(|prefix| lower.starts_with(prefix))
}

fn is_nextjs_app_router_file(rev_dirs: &[&str], stem: &str) -> bool {
    NEXTJS_APP_ROUTER_STEMS.contains(&stem) && rev_dirs.contains(&"app")
}

fn is_nextjs_pages_router_file(rev_dirs: &[&str]) -> bool {
    rev_dirs.contains(&"pages")
}

fn matches_nextjs_root_convention(stem: &str, name: &str) -> bool {
    NEXTJS_ROOT_CONVENTIONS
        .iter()
        .any(|(conv_stem, exports)| *conv_stem == stem && exports.contains(&name))
}
