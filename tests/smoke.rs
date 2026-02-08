#[test]
fn lsp_library_exports_backend_builder() {
    let server_name = csl_lsp::server_name();
    assert_eq!(server_name, "csl-lsp");
}
