#[test]
fn completion_filter_returns_prefix_matches_only() {
    let labels = csl_lsp::completion::labels_for_prefix("co");
    assert!(labels.contains(&"const".to_string()));
    assert!(!labels.contains(&"while".to_string()));
}

#[test]
fn completion_at_position_returns_export_name_for_at_e_prefix() {
    let source = "layout {\n  @e\n}";
    let position = tower_lsp::lsp_types::Position::new(1, 4);
    let labels = csl_lsp::backend::completion_labels_at(source, None, position);
    assert!(
        labels.iter().any(|l| l == "@export_name"),
        "expected @export_name in completions for '@e', got: {:?}",
        labels
    );
    assert!(labels.iter().any(|l| l == "@export_symbol"));
}

#[test]
fn completion_at_position_returns_field_for_at_f_prefix() {
    let source = "fn foo() void {\n  @f\n}";
    let position = tower_lsp::lsp_types::Position::new(1, 4);
    let labels = csl_lsp::backend::completion_labels_at(source, None, position);
    assert!(
        labels.iter().any(|l| l == "@field"),
        "expected @field in completions for '@f', got: {:?}",
        labels
    );
}

#[test]
fn completion_at_position_for_bare_at_sign_includes_all_builtins() {
    let source = "layout {\n  @\n}";
    let position = tower_lsp::lsp_types::Position::new(1, 3);
    let labels = csl_lsp::backend::completion_labels_at(source, None, position);
    assert!(labels.iter().any(|l| l == "@export_name"));
    assert!(labels.iter().any(|l| l == "@field"));
    assert!(labels.iter().any(|l| l == "@set_rectangle"));
    // All builtins start with @, so we should get at least 100 items
    let builtin_count = labels.iter().filter(|l| l.starts_with('@')).count();
    assert!(
        builtin_count >= 100,
        "expected at least 100 builtins for '@', got {}",
        builtin_count
    );
}
