#[test]
fn completion_catalog_includes_core_csl_keywords_and_types() {
    let items = csl_lsp::completion::catalog();
    assert!(items.iter().any(|i| i.label == "const"));
    assert!(items.iter().any(|i| i.label == "fn"));
    assert!(items.iter().any(|i| i.label == "u32"));
    assert!(items.iter().any(|i| i.label == "@rpc"));
}

#[test]
fn completion_catalog_includes_extended_csl_builtins() {
    let items = csl_lsp::completion::catalog();
    assert!(items.iter().any(|i| i.label == "@activate"));
    assert!(items.iter().any(|i| i.label == "@queue_flush"));
    assert!(items.iter().any(|i| i.label == "@set_control_task_table"));
}
