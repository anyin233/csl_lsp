#[test]
fn backend_completion_returns_const_for_co_prefix() {
    let labels = csl_lsp::backend::completion_labels_for_prefix("co");
    assert!(labels.contains(&"const".to_string()));
}

#[test]
fn backend_semantic_tokens_encode_comment_and_builtin() {
    let encoded = csl_lsp::backend::semantic_token_data("@rpc(); // hi");
    assert!(!encoded.is_empty());
}
