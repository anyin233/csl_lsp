#[test]
fn completion_filter_returns_prefix_matches_only() {
    let labels = csl_lsp::completion::labels_for_prefix("co");
    assert!(labels.contains(&"const".to_string()));
    assert!(!labels.contains(&"while".to_string()));
}
