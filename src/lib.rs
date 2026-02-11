pub mod backend;
pub mod completion;
pub mod lexer;
pub mod module_catalog;
pub mod symbol_docs;
pub mod vscode_build;

pub fn server_name() -> &'static str {
    "csl-lsp"
}
