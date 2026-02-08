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

#[test]
fn backend_hover_returns_documentation_for_builtin_interface() {
    let markdown = csl_lsp::backend::hover_markdown_at(
        "@get_dsd(mem1d_dsd, .{ .extent = 4 });",
        tower_lsp::lsp_types::Position::new(0, 2),
    );

    let markdown = markdown.expect("expected hover markdown for @get_dsd");
    assert!(markdown.contains("`@get_dsd`"));
    assert!(markdown.contains("Reference: https://sdk.cerebras.net/csl/language_index"));
}

#[test]
fn backend_hover_returns_none_for_unknown_symbol() {
    let markdown = csl_lsp::backend::hover_markdown_at(
        "my_custom_symbol();",
        tower_lsp::lsp_types::Position::new(0, 2),
    );
    assert!(markdown.is_none());
}

#[test]
fn backend_hover_returns_documentation_for_layout_keyword() {
    let markdown = csl_lsp::backend::hover_markdown_at(
        "layout { @set_rectangle(1, 1); }",
        tower_lsp::lsp_types::Position::new(0, 1),
    );

    let markdown = markdown.expect("expected hover markdown for layout");
    assert!(markdown.contains("`layout`"));
    assert!(markdown.contains("keyword"));
}
