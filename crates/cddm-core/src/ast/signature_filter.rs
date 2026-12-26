#![forbid(unsafe_code)]

use crate::ast::parser::parse_ast_tree;
use crate::types::{CloneType, SignatureFilterMode};
use regex::Regex;
use tree_sitter::Node;

/// Minimum executable tokens required in a span before signature dominance filtering stops applying.
pub const MIN_EXECUTABLE_BODY_TOKENS: usize = 8;

/// Ratio by which signature/type-hint tokens must exceed small executable token counts.
pub const SIGNATURE_DOMINANCE_RATIO: usize = 3;

/// Classification of a source line span relative to executable logic vs. declarations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureSpanKind {
    /// Contains meaningful executable statements or expressions.
    ExecutableCode,
    /// Predominantly a function/method parameter list, header, return annotation, or decorator.
    FunctionSignature,
    /// Predominantly type annotations, aliases, interfaces, or typed field declarations.
    TypeHintBoilerplate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpanContext {
    Executable,
    FunctionSignature,
    TypeHint,
    TrivialStub,
}

#[derive(Default)]
struct SpanTokenCounts {
    fn_sig: usize,
    type_hint: usize,
    trivial_stub: usize,
    executable: usize,
}

fn is_function_node(kind: &str) -> bool {
    matches!(
        kind,
        "function_definition"
            | "function_item"
            | "function_declaration"
            | "method_definition"
            | "method_declaration"
            | "func_declaration"
            | "constructor_declaration"
            | "arrow_function"
            | "function_expression"
    )
}

fn is_signature_node(kind: &str) -> bool {
    matches!(
        kind,
        "parameters"
            | "formal_parameters"
            | "parameter_list"
            | "typed_parameter"
            | "typed_default_parameter"
            | "default_parameter"
            | "required_parameter"
            | "optional_parameter"
            | "parameter_declaration"
            | "variadic_parameter_declaration"
            | "self_parameter"
            | "list_splat_pattern"
            | "dictionary_splat_pattern"
            | "keyword_separator"
            | "positional_separator"
            | "function_signature_item"
            | "function_signature"
            | "method_signature"
            | "abstract_method_signature"
            | "decorator"
            | "attribute_item"
    )
}

fn is_type_hint_node(kind: &str) -> bool {
    matches!(
        kind,
        "type"
            | "type_annotation"
            | "type_alias_statement"
            | "type_alias_declaration"
            | "type_item"
            | "interface_declaration"
            | "type_parameters"
            | "type_parameter_list"
            | "generic_type"
            | "union_type"
            | "where_clause"
    )
}

fn is_trivial_literal(node: Node) -> bool {
    match node.kind() {
        "none" | "true" | "false" | "integer" | "float" | "string" | "ellipsis" => true,
        "list" | "dictionary" | "tuple" => node.named_child_count() == 0,
        _ => false,
    }
}

fn is_python_typed_field_decl(node: Node) -> bool {
    if node.kind() != "assignment" {
        return false;
    }
    if node.child_by_field_name("type").is_none() {
        return false;
    }
    match node.child_by_field_name("right") {
        None => true,
        Some(rhs) => is_trivial_literal(rhs),
    }
}

fn is_python_docstring(node: Node) -> bool {
    if node.kind() != "expression_statement" {
        return false;
    }
    if node.named_child_count() != 1 {
        return false;
    }
    let Some(parent) = node.parent() else {
        return false;
    };
    if !matches!(parent.kind(), "block" | "module") {
        return false;
    }
    node.named_child(0)
        .is_some_and(|c| matches!(c.kind(), "string" | "ellipsis"))
}

fn walk_classify(
    node: Node,
    ctx: SpanContext,
    start_line: usize,
    end_line: usize,
    counts: &mut SpanTokenCounts,
) {
    let node_start = node.start_position().row + 1;
    let node_end = node.end_position().row + 1;
    if node_end < start_line || node_start > end_line {
        return;
    }

    let kind = node.kind();

    let next_ctx = if kind.contains("comment")
        || matches!(kind, "pass_statement" | "ellipsis")
        || is_python_docstring(node)
    {
        SpanContext::TrivialStub
    } else if is_function_node(kind) {
        let body_id = node.child_by_field_name("body").map(|b| b.id());
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            let child_ctx = if body_id == Some(child.id()) {
                SpanContext::Executable
            } else {
                SpanContext::FunctionSignature
            };
            walk_classify(child, child_ctx, start_line, end_line, counts);
        }
        return;
    } else if is_signature_node(kind) {
        SpanContext::FunctionSignature
    } else if is_type_hint_node(kind) || is_python_typed_field_decl(node) {
        if ctx == SpanContext::FunctionSignature {
            SpanContext::FunctionSignature
        } else {
            SpanContext::TypeHint
        }
    } else {
        ctx
    };

    if node.child_count() == 0 {
        match next_ctx {
            SpanContext::FunctionSignature => counts.fn_sig += 1,
            SpanContext::TypeHint => counts.type_hint += 1,
            SpanContext::TrivialStub => counts.trivial_stub += 1,
            SpanContext::Executable => counts.executable += 1,
        }
        return;
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_classify(child, next_ctx, start_line, end_line, counts);
    }
}

/// Classifies a 1-based line range using a pre-parsed Tree-sitter AST.
pub fn classify_span_signature_in_tree(
    tree: &tree_sitter::Tree,
    start_line: usize,
    end_line: usize,
) -> SignatureSpanKind {
    if start_line == 0 || end_line < start_line {
        return SignatureSpanKind::ExecutableCode;
    }

    let mut counts = SpanTokenCounts::default();
    walk_classify(
        tree.root_node(),
        SpanContext::Executable,
        start_line,
        end_line,
        &mut counts,
    );

    let sig_total = counts.fn_sig + counts.type_hint;
    if sig_total == 0 {
        return SignatureSpanKind::ExecutableCode;
    }

    let dominant_signature = counts.executable == 0
        || (counts.executable < MIN_EXECUTABLE_BODY_TOKENS
            && sig_total >= counts.executable.saturating_mul(SIGNATURE_DOMINANCE_RATIO));

    if dominant_signature {
        if counts.fn_sig >= counts.type_hint {
            SignatureSpanKind::FunctionSignature
        } else {
            SignatureSpanKind::TypeHintBoilerplate
        }
    } else {
        let _ = counts.trivial_stub;
        SignatureSpanKind::ExecutableCode
    }
}

/// Classifies a 1-based line range within full file source as executable code,
/// a function/method signature, or type-hint boilerplate.
pub fn classify_span_signature(
    source: &str,
    ext: &str,
    start_line: usize,
    end_line: usize,
) -> SignatureSpanKind {
    if start_line == 0 || end_line < start_line {
        return SignatureSpanKind::ExecutableCode;
    }

    let Some(tree) = parse_ast_tree(source, ext) else {
        return SignatureSpanKind::ExecutableCode;
    };

    classify_span_signature_in_tree(&tree, start_line, end_line)
}

/// Returns `true` when `patterns` is non-empty and every non-empty trimmed line in
/// `snippet` matches at least one compiled regex pattern.
pub fn matches_custom_signature_patterns(snippet: &str, patterns: &[Regex]) -> bool {
    if patterns.is_empty() {
        return false;
    }
    let mut saw_non_empty = false;
    for line in snippet.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        saw_non_empty = true;
        if !patterns.iter().any(|re| re.is_match(trimmed)) {
            return false;
        }
    }
    saw_non_empty
}

/// Determines whether a clone pair should be filtered out based on signature classifications
/// and the active `SignatureFilterMode`.
pub fn should_filter_signature_pair(
    kind_a: SignatureSpanKind,
    kind_b: SignatureSpanKind,
    clone_type: &CloneType,
    mode: SignatureFilterMode,
) -> bool {
    match mode {
        SignatureFilterMode::Off => false,
        SignatureFilterMode::Signatures => {
            (kind_a == SignatureSpanKind::FunctionSignature
                && kind_b == SignatureSpanKind::FunctionSignature)
                || (kind_a != SignatureSpanKind::ExecutableCode
                    && kind_b != SignatureSpanKind::ExecutableCode
                    && *clone_type != CloneType::Exact)
        }
        SignatureFilterMode::All => {
            kind_a != SignatureSpanKind::ExecutableCode
                && kind_b != SignatureSpanKind::ExecutableCode
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_python_parameter_signature_classified_as_function_signature() {
        let src = r#"
class VcsDomainError(Exception):
    def __init__(
        self,
        message: str,
        code: str | None = None,
        status_code: int | None = None,
        provider: str | None = None,
        details: dict | None = None,
    ) -> None:
        super().__init__(message)
        self.code = code
        self.status_code = status_code
"#;
        assert_eq!(
            classify_span_signature(src, "py", 3, 10),
            SignatureSpanKind::FunctionSignature
        );
        assert_eq!(
            classify_span_signature(src, "py", 5, 9),
            SignatureSpanKind::FunctionSignature
        );
        assert_eq!(
            classify_span_signature(src, "py", 11, 13),
            SignatureSpanKind::ExecutableCode
        );
    }

    #[test]
    fn test_python_function_with_body_is_executable() {
        let src = r#"
def compute_tax(income: float, is_resident: bool) -> float:
    rate = 0.15
    if is_resident:
        rate = 0.25
    tax = income * rate
    return tax
"#;
        assert_eq!(
            classify_span_signature(src, "py", 2, 7),
            SignatureSpanKind::ExecutableCode
        );
    }

    #[test]
    fn test_python_typed_field_declarations_vs_runtime_assignment() {
        let src = r#"
class IssuePayload:
    title: str
    body: str | None = None
    labels: list = []
    count: int = 0
    computed: int = calculate_score(a, b, c)
"#;
        assert_eq!(
            classify_span_signature(src, "py", 3, 6),
            SignatureSpanKind::TypeHintBoilerplate
        );
        assert_eq!(
            classify_span_signature(src, "py", 7, 7),
            SignatureSpanKind::ExecutableCode
        );
    }

    #[test]
    fn test_python_docstring_and_stub_only_signature() {
        let src = r#"
def abstract_handler(
    owner: str | None = None,
    repo: str | None = None,
    ref: str | None = None,
) -> None:
    """Docstring describing handler."""
    pass
"#;
        assert_eq!(
            classify_span_signature(src, "py", 2, 8),
            SignatureSpanKind::FunctionSignature
        );
    }

    #[test]
    fn test_typescript_and_rust_signatures() {
        let ts_src = r#"
export interface ApiRequest {
    owner: string;
    repo: string;
    page?: number;
}
export function fetchItems(
    owner: string,
    repo: string,
    page?: number,
): Promise<void> {
    const url = buildUrl(owner, repo, page);
    return executeFetch(url).then((r) => handleResponse(r));
}
"#;
        assert_eq!(
            classify_span_signature(ts_src, "ts", 2, 6),
            SignatureSpanKind::TypeHintBoilerplate
        );
        assert_eq!(
            classify_span_signature(ts_src, "ts", 7, 11),
            SignatureSpanKind::FunctionSignature
        );
        assert_eq!(
            classify_span_signature(ts_src, "ts", 7, 14),
            SignatureSpanKind::ExecutableCode
        );

        let rs_src = r#"
pub fn process_request(
    owner: &str,
    repo: &str,
    limit: Option<usize>,
) -> Result<(), String> {
    let key = format!("{}/{}", owner, repo);
    let value = lookup_cache(&key, limit)?;
    commit_response(value)
}
"#;
        assert_eq!(
            classify_span_signature(rs_src, "rs", 2, 6),
            SignatureSpanKind::FunctionSignature
        );
        assert_eq!(
            classify_span_signature(rs_src, "rs", 2, 10),
            SignatureSpanKind::ExecutableCode
        );
    }

    #[test]
    fn test_custom_signature_patterns_and_mode_matrix() {
        let patterns = vec![Regex::new(r"^\w+:\s*[\w\[\]\|\s]+=\s*None,?$").unwrap()];
        let snippet = "    foo: str | None = None,\n    bar: int | None = None,\n";
        assert!(matches_custom_signature_patterns(snippet, &patterns));
        let mixed = "    foo: str | None = None,\n    return do_work()\n";
        assert!(!matches_custom_signature_patterns(mixed, &patterns));

        assert!(!should_filter_signature_pair(
            SignatureSpanKind::FunctionSignature,
            SignatureSpanKind::FunctionSignature,
            &CloneType::NearMiss,
            SignatureFilterMode::Off
        ));
        assert!(should_filter_signature_pair(
            SignatureSpanKind::FunctionSignature,
            SignatureSpanKind::FunctionSignature,
            &CloneType::Exact,
            SignatureFilterMode::Signatures
        ));
        assert!(!should_filter_signature_pair(
            SignatureSpanKind::TypeHintBoilerplate,
            SignatureSpanKind::TypeHintBoilerplate,
            &CloneType::Exact,
            SignatureFilterMode::Signatures
        ));
        assert!(should_filter_signature_pair(
            SignatureSpanKind::TypeHintBoilerplate,
            SignatureSpanKind::TypeHintBoilerplate,
            &CloneType::NearMiss,
            SignatureFilterMode::Signatures
        ));
        assert!(should_filter_signature_pair(
            SignatureSpanKind::TypeHintBoilerplate,
            SignatureSpanKind::TypeHintBoilerplate,
            &CloneType::Exact,
            SignatureFilterMode::All
        ));
    }
}
