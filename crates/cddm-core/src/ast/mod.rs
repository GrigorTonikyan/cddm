pub mod hasher;
pub mod import_resolver;
pub mod parser;
pub mod rewriter;
pub mod signature_filter;
pub mod type_infer;

pub use hasher::{
    AstSubtreeHash, calculate_sequence_similarity, classify_ast_clone, compute_ast_subtree_hashes,
    extract_ast_node_kinds,
};
pub use import_resolver::{generate_import_statement, is_import_already_present};
pub use parser::{get_tree_sitter_language, parse_ast_tree};
pub use rewriter::{
    CloneSiteReplacement, rewrite_source_file, synthesize_helper_function_block,
    validate_ast_syntax,
};
pub use signature_filter::{
    MIN_EXECUTABLE_BODY_TOKENS, SIGNATURE_DOMINANCE_RATIO, SignatureSpanKind,
    classify_span_signature, classify_span_signature_in_tree, matches_custom_signature_patterns,
    should_filter_signature_pair,
};
pub use type_infer::{format_call_site, format_function_signature, infer_parameter_type};
