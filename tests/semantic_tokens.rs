#[test]
fn semantic_tokens_classify_keywords_types_builtins_comments_and_numbers() {
    let source = "const x: u32 = @mov32(1); // note";
    let tokens = csl_lsp::lexer::semantic_tokens(source);

    assert!(tokens
        .iter()
        .any(|t| t.lexeme == "const" && t.kind == "keyword"));
    assert!(tokens.iter().any(|t| t.lexeme == "u32" && t.kind == "type"));
    assert!(tokens
        .iter()
        .any(|t| t.lexeme == "@mov32" && t.kind == "function"));
    assert!(tokens.iter().any(|t| t.lexeme == "1" && t.kind == "number"));
    assert!(tokens
        .iter()
        .any(|t| t.lexeme.starts_with("//") && t.kind == "comment"));
}
