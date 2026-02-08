use crate::completion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticTokenSpec {
    pub lexeme: String,
    pub kind: &'static str,
    pub line: u32,
    pub start: u32,
    pub length: u32,
}

pub fn semantic_tokens(source: &str) -> Vec<SemanticTokenSpec> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    let mut line = 0u32;
    let mut col = 0u32;

    while index < bytes.len() {
        let byte = bytes[index];

        if byte == b'\n' {
            index += 1;
            line += 1;
            col = 0;
            continue;
        }

        if byte.is_ascii_whitespace() {
            index += 1;
            col += 1;
            continue;
        }

        if byte == b'/' && peek(bytes, index + 1) == Some(b'/') {
            let start_idx = index;
            let start_col = col;
            index += 2;
            col += 2;

            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
                col += 1;
            }

            push_token(
                &mut tokens,
                &source[start_idx..index],
                "comment",
                line,
                start_col,
            );
            continue;
        }

        if byte == b'/' && peek(bytes, index + 1) == Some(b'*') {
            let start_idx = index;
            let start_line = line;
            let start_col = col;
            index += 2;
            col += 2;

            while index + 1 < bytes.len() && !(bytes[index] == b'*' && bytes[index + 1] == b'/') {
                if bytes[index] == b'\n' {
                    index += 1;
                    line += 1;
                    col = 0;
                } else {
                    index += 1;
                    col += 1;
                }
            }

            if index + 1 < bytes.len() {
                index += 2;
                col += 2;
            }

            push_multiline_token(
                &mut tokens,
                &source[start_idx..index],
                "comment",
                start_line,
                start_col,
            );
            continue;
        }

        if byte == b'"' {
            let start_idx = index;
            let start_line = line;
            let start_col = col;
            index += 1;
            col += 1;

            while index < bytes.len() {
                if bytes[index] == b'\\' && peek(bytes, index + 1).is_some() {
                    index += 2;
                    col += 2;
                    continue;
                }

                if bytes[index] == b'"' {
                    index += 1;
                    col += 1;
                    break;
                }

                if bytes[index] == b'\n' {
                    index += 1;
                    line += 1;
                    col = 0;
                } else {
                    index += 1;
                    col += 1;
                }
            }

            push_multiline_token(
                &mut tokens,
                &source[start_idx..index],
                "string",
                start_line,
                start_col,
            );
            continue;
        }

        if byte.is_ascii_digit() {
            let start_idx = index;
            let start_col = col;
            index += 1;
            col += 1;

            while index < bytes.len() && (bytes[index].is_ascii_digit() || bytes[index] == b'_') {
                index += 1;
                col += 1;
            }

            push_token(
                &mut tokens,
                &source[start_idx..index],
                "number",
                line,
                start_col,
            );
            continue;
        }

        if byte == b'@' {
            let start_idx = index;
            let start_col = col;
            index += 1;
            col += 1;

            while index < bytes.len() && is_ident_continue(bytes[index]) {
                index += 1;
                col += 1;
            }

            let lexeme = &source[start_idx..index];
            let kind = if completion::is_builtin(lexeme) {
                "function"
            } else {
                "macro"
            };

            push_token(&mut tokens, lexeme, kind, line, start_col);
            continue;
        }

        if is_ident_start(byte) {
            let start_idx = index;
            let start_col = col;
            index += 1;
            col += 1;

            while index < bytes.len() && is_ident_continue(bytes[index]) {
                index += 1;
                col += 1;
            }

            let ident = &source[start_idx..index];
            let kind = if completion::is_keyword(ident) {
                "keyword"
            } else if completion::is_type(ident) {
                "type"
            } else {
                "variable"
            };

            push_token(&mut tokens, ident, kind, line, start_col);
            continue;
        }

        index += 1;
        col += 1;
    }

    tokens
}

fn push_token(
    tokens: &mut Vec<SemanticTokenSpec>,
    lexeme: &str,
    kind: &'static str,
    line: u32,
    start: u32,
) {
    let length = lexeme.chars().count() as u32;
    if length == 0 {
        return;
    }

    tokens.push(SemanticTokenSpec {
        lexeme: lexeme.to_string(),
        kind,
        line,
        start,
        length,
    });
}

fn push_multiline_token(
    tokens: &mut Vec<SemanticTokenSpec>,
    lexeme: &str,
    kind: &'static str,
    start_line: u32,
    start_col: u32,
) {
    for (offset, segment) in lexeme.split('\n').enumerate() {
        if segment.is_empty() {
            continue;
        }

        let line = start_line + offset as u32;
        let col = if offset == 0 { start_col } else { 0 };
        push_token(tokens, segment, kind, line, col);
    }
}

fn peek(bytes: &[u8], index: usize) -> Option<u8> {
    bytes.get(index).copied()
}

fn is_ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn is_ident_continue(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}
