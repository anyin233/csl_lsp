pub mod backend;
pub mod completion;
pub mod lexer;

pub fn server_name() -> &'static str {
    "csl-lsp"
}
