pub mod backend;
pub mod completion;
pub mod lexer;
pub mod symbol_docs;

pub fn server_name() -> &'static str {
    "csl-lsp"
}
