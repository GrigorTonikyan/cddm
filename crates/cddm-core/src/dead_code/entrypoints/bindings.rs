#![forbid(unsafe_code)]

use std::collections::HashSet;

/// File-level export bindings gathered in a single AST pass before classifying declarations.
#[derive(Debug, Clone, Default)]
pub struct FileExportBindings {
    pub named_exports: HashSet<String>,
    pub default_exports: HashSet<String>,
}

/// Collects file-level re-exports, default export references, and CommonJS exports.
pub fn collect_file_export_bindings(root: tree_sitter::Node, source: &str) -> FileExportBindings {
    let mut bindings = FileExportBindings::default();
    collect_bindings_rec(root, source, &mut bindings);
    bindings
}

pub(crate) fn has_default_keyword(export_node: tree_sitter::Node, source: &str) -> bool {
    let mut cursor = export_node.walk();
    for child in export_node.children(&mut cursor) {
        if child.kind() == "default" || source[child.byte_range()].trim() == "default" {
            return true;
        }
    }
    false
}

fn collect_bindings_rec(node: tree_sitter::Node, source: &str, bindings: &mut FileExportBindings) {
    match node.kind() {
        "export_statement" => {
            let is_default = has_default_keyword(node, source);
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                match child.kind() {
                    "export_clause" => collect_export_clause(child, source, bindings),
                    "function_declaration"
                    | "generator_function_declaration"
                    | "class_declaration" => {}
                    _ if is_default => {
                        collect_export_expr_identifiers(
                            child,
                            source,
                            &mut bindings.default_exports,
                        );
                    }
                    _ => {}
                }
            }
        }
        "assignment_expression" => {
            if let (Some(left), Some(right)) = (
                node.child_by_field_name("left"),
                node.child_by_field_name("right"),
            ) {
                let left_text = source[left.byte_range()].trim();
                if left_text == "module.exports" {
                    if right.kind() == "object" {
                        collect_object_shorthand_exports(
                            right,
                            source,
                            &mut bindings.named_exports,
                        );
                    } else {
                        collect_export_expr_identifiers(
                            right,
                            source,
                            &mut bindings.default_exports,
                        );
                    }
                } else if left_text.starts_with("exports.") {
                    if right.kind() == "identifier" {
                        bindings
                            .named_exports
                            .insert(source[right.byte_range()].trim().to_string());
                    }
                    if let Some(prop) = left_text.strip_prefix("exports.")
                        && !prop.is_empty()
                    {
                        bindings.named_exports.insert(prop.to_string());
                    }
                }
            }
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_bindings_rec(child, source, bindings);
    }
}

fn collect_export_clause(
    clause: tree_sitter::Node,
    source: &str,
    bindings: &mut FileExportBindings,
) {
    let mut cursor = clause.walk();
    for spec in clause.children(&mut cursor) {
        if spec.kind() != "export_specifier" {
            continue;
        }
        let Some(name_node) = spec.child_by_field_name("name") else {
            continue;
        };
        let local_name = source[name_node.byte_range()].trim();
        if local_name.is_empty() {
            continue;
        }
        let alias = spec
            .child_by_field_name("alias")
            .map(|a| source[a.byte_range()].trim());
        if alias == Some("default") {
            bindings.default_exports.insert(local_name.to_string());
        } else {
            bindings.named_exports.insert(local_name.to_string());
        }
    }
}

fn collect_export_expr_identifiers(
    node: tree_sitter::Node,
    source: &str,
    target: &mut HashSet<String>,
) {
    match node.kind() {
        "identifier" => {
            let ident = source[node.byte_range()].trim();
            if !ident.is_empty() {
                target.insert(ident.to_string());
            }
        }
        "as_expression"
        | "satisfies_expression"
        | "type_assertion"
        | "parenthesized_expression" => {
            if let Some(inner) = node.named_child(0) {
                collect_export_expr_identifiers(inner, source, target);
            }
        }
        "call_expression" => {
            if let Some(args) = node.child_by_field_name("arguments") {
                let mut cursor = args.walk();
                for arg in args.named_children(&mut cursor) {
                    collect_export_expr_identifiers(arg, source, target);
                }
            }
        }
        _ => {}
    }
}

fn collect_object_shorthand_exports(
    obj: tree_sitter::Node,
    source: &str,
    target: &mut HashSet<String>,
) {
    let mut cursor = obj.walk();
    for child in obj.named_children(&mut cursor) {
        if child.kind() == "shorthand_property_identifier" {
            let name = source[child.byte_range()].trim();
            if !name.is_empty() {
                target.insert(name.to_string());
            }
        } else if child.kind() == "pair"
            && let Some(val) = child.child_by_field_name("value")
            && val.kind() == "identifier"
        {
            let name = source[val.byte_range()].trim();
            if !name.is_empty() {
                target.insert(name.to_string());
            }
        }
    }
}
