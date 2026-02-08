use std::collections::BTreeSet;

#[test]
fn all_doc_example_builtin_symbols_are_recognized_by_completion_catalog() {
    let source = include_str!("examples/csl_doc_examples.csl");
    let tokens = csl_lsp::lexer::semantic_tokens(source);

    let at_symbols_in_examples: BTreeSet<String> = tokens
        .iter()
        .filter(|token| token.lexeme.starts_with('@'))
        .map(|token| token.lexeme.clone())
        .collect();

    let missing_from_builtin_catalog: Vec<String> = at_symbols_in_examples
        .iter()
        .filter(|symbol| !csl_lsp::completion::is_builtin(symbol))
        .cloned()
        .collect();

    assert!(
        missing_from_builtin_catalog.is_empty(),
        "doc examples include @-symbols missing from builtin catalog: {:?}",
        missing_from_builtin_catalog
    );
}

#[test]
fn all_doc_example_builtin_symbols_have_documentation() {
    let source = include_str!("examples/csl_doc_examples.csl");
    let tokens = csl_lsp::lexer::semantic_tokens(source);

    let at_symbols_in_examples: BTreeSet<String> = tokens
        .iter()
        .filter(|token| token.lexeme.starts_with('@'))
        .map(|token| token.lexeme.clone())
        .collect();

    let missing_docs: Vec<String> = at_symbols_in_examples
        .iter()
        .filter(|symbol| csl_lsp::completion::documentation_for(symbol).is_none())
        .cloned()
        .collect();

    assert!(
        missing_docs.is_empty(),
        "doc examples include @-symbols without documentation: {:?}",
        missing_docs
    );
}

#[test]
fn tutorial_route_and_layout_symbols_are_classified_as_keywords() {
    let source = include_str!("examples/csl_doc_examples.csl");
    let tokens = csl_lsp::lexer::semantic_tokens(source);

    for symbol in ["layout", "RAMP", "NORTH", "SOUTH", "EAST", "WEST"] {
        assert!(
            tokens
                .iter()
                .any(|token| token.lexeme == symbol && token.kind == "keyword"),
            "expected '{}' to be tokenized as keyword in doc examples",
            symbol
        );
    }
}

#[test]
fn doc_examples_fixture_is_non_trivial_and_loaded() {
    let source = include_str!("examples/csl_doc_examples.csl");
    let index = include_str!("examples/csl_doc_examples_sources.txt");

    // Guardrail so this test keeps exercising a large real-world corpus.
    assert!(source.lines().count() > 4500);
    assert!(index.lines().count() > 400);

    let marker_count = source
        .lines()
        .filter(|line| line.starts_with("// ---- example "))
        .count();
    assert_eq!(marker_count, index.lines().count());
}
