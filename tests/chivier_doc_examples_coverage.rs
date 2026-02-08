use std::collections::BTreeSet;

#[test]
fn chivier_documented_builtins_are_recognized_by_completion_catalog() {
    let documented = include_str!("examples/chivier_documented_builtins.txt");
    let missing: Vec<&str> = documented
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|symbol| !csl_lsp::completion::is_builtin(symbol))
        .collect();

    assert!(
        missing.is_empty(),
        "documented builtins missing from completion catalog: {:?}",
        missing
    );
}

#[test]
fn chivier_documented_builtins_have_documentation() {
    let documented = include_str!("examples/chivier_documented_builtins.txt");
    let missing_docs: Vec<&str> = documented
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|symbol| csl_lsp::completion::documentation_for(symbol).is_none())
        .collect();

    assert!(
        missing_docs.is_empty(),
        "documented builtins missing hover/completion documentation: {:?}",
        missing_docs
    );
}

#[test]
fn chivier_documented_keywords_are_recognized_by_completion_catalog() {
    let documented = include_str!("examples/chivier_documented_keywords.txt");
    let missing: Vec<&str> = documented
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|symbol| !csl_lsp::completion::is_keyword(symbol))
        .collect();

    assert!(
        missing.is_empty(),
        "documented keywords missing from completion catalog: {:?}",
        missing
    );
}

#[test]
fn chivier_documented_types_are_recognized_by_completion_catalog() {
    let documented = include_str!("examples/chivier_documented_types.txt");
    let missing: Vec<&str> = documented
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|symbol| !csl_lsp::completion::is_type(symbol))
        .collect();

    assert!(
        missing.is_empty(),
        "documented types missing from completion catalog: {:?}",
        missing
    );
}

#[test]
fn chivier_standard_modules_are_suggested_in_import_module_context() {
    let source = r#"const m = @import_module("<");"#;
    let line = source.lines().next().expect("line");
    let cursor = (line.rfind("<").expect("prefix marker") + 1) as u32;
    let position = tower_lsp::lsp_types::Position::new(0, cursor);

    let labels: BTreeSet<String> = csl_lsp::backend::completion_labels_at(source, None, position)
        .into_iter()
        .collect();

    for module_name in include_str!("examples/chivier_standard_modules.txt")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        assert!(
            labels.contains(module_name),
            "missing standard module completion for {}",
            module_name
        );
    }
}

#[test]
fn chivier_examples_fixture_is_non_trivial_and_loaded() {
    let source = include_str!("examples/chivier_csl_doc_examples.csl");
    let index = include_str!("examples/chivier_csl_doc_examples_sources.txt");

    assert!(source.lines().count() > 40_000);
    assert!(index.lines().count() > 800);

    let marker_count = source
        .lines()
        .filter(|line| line.starts_with("// ---- chivier example "))
        .count();
    assert_eq!(marker_count, index.lines().count());
}
