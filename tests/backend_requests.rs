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

#[test]
fn backend_completion_suggests_standard_module_name_inside_import_module() {
    let source = r#"const math = @import_module("<ma");"#;
    let line = source.lines().next().expect("line");
    let cursor = (line.rfind("<ma").expect("import prefix") + 3) as u32;
    let position = tower_lsp::lsp_types::Position::new(0, cursor);

    let labels = csl_lsp::backend::completion_labels_at(source, None, position);
    assert!(labels.iter().any(|label| label == "<math>"));
}

#[test]
fn backend_completion_suggests_member_from_imported_standard_module() {
    let source = r#"const math = @import_module("<math>");
fn foo() void {
  const x = math.sq
}"#;
    let line = source
        .lines()
        .nth(2)
        .expect("line containing module member use");
    let cursor = (line.rfind("sq").expect("member prefix") + 2) as u32;
    let position = tower_lsp::lsp_types::Position::new(2, cursor);

    let labels = csl_lsp::backend::completion_labels_at(source, None, position);
    assert!(labels.iter().any(|label| label == "sqrt"));
}

#[test]
fn backend_completion_suggests_member_from_multiline_import_declaration() {
    let source = r#"const math = @import_module(
  "<math>",
  .{}
);

fn foo() void {
  const x = math.co
}"#;
    let line = source
        .lines()
        .nth(6)
        .expect("line containing module member use");
    let cursor = (line.rfind("co").expect("member prefix") + 2) as u32;
    let position = tower_lsp::lsp_types::Position::new(6, cursor);

    let labels = csl_lsp::backend::completion_labels_at(source, None, position);
    assert!(labels.iter().any(|label| label == "cos"));
}

#[test]
fn backend_completion_suggests_symbols_from_local_imported_module_file() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    let temp_root = std::env::temp_dir().join(format!("csl-lsp-import-test-{unique}"));
    fs::create_dir_all(&temp_root).expect("create temp root");

    let module_path = temp_root.join("helper.csl");
    fs::write(
        &module_path,
        r#"var accumulator:i16 = 0;
fn multiply(arg:i16) i16 {
  return arg * 2;
}
task worker() void {}"#,
    )
    .expect("write helper module");

    let main_source = r#"const helper = @import_module("helper.csl");
fn top() void {
  const y = helper.mu
}"#;
    let main_path = temp_root.join("main.csl");
    fs::write(&main_path, main_source).expect("write main source");
    let main_uri = tower_lsp::lsp_types::Url::from_file_path(&main_path).expect("file uri");

    let line = main_source
        .lines()
        .nth(2)
        .expect("line containing member use");
    let cursor = (line.rfind("mu").expect("member prefix") + 2) as u32;
    let position = tower_lsp::lsp_types::Position::new(2, cursor);

    let labels = csl_lsp::backend::completion_labels_at(main_source, Some(&main_uri), position);
    assert!(labels.iter().any(|label| label == "multiply"));
}
