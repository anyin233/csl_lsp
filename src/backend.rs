use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::RwLock;
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::{
    CompletionItem, CompletionItemKind, CompletionOptions, CompletionParams, CompletionResponse,
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
    Documentation, Hover, HoverContents, HoverParams, HoverProviderCapability, InitializeParams,
    InitializeResult, MarkupContent, MarkupKind, MessageType, Position, SemanticToken,
    SemanticTokenType, SemanticTokens, SemanticTokensFullOptions, SemanticTokensLegend,
    SemanticTokensOptions, SemanticTokensParams, SemanticTokensResult, ServerCapabilities,
    TextDocumentSyncCapability, TextDocumentSyncKind, Url,
};
use tower_lsp::{Client, LanguageServer};

use crate::completion::{self, CompletionCategory};
use crate::lexer;
use crate::module_catalog;

const TOKEN_TYPES: &[SemanticTokenType] = &[
    SemanticTokenType::KEYWORD,
    SemanticTokenType::TYPE,
    SemanticTokenType::FUNCTION,
    SemanticTokenType::VARIABLE,
    SemanticTokenType::STRING,
    SemanticTokenType::NUMBER,
    SemanticTokenType::COMMENT,
    SemanticTokenType::MACRO,
];

pub struct Backend {
    client: Client,
    documents: Arc<RwLock<HashMap<Url, String>>>,
}

#[derive(Debug, Clone)]
struct ModuleMemberSpec {
    label: String,
    kind: CompletionItemKind,
    detail: String,
}

impl Backend {
    pub fn new(client: Client) -> Self {
        Self {
            client,
            documents: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn semantic_legend() -> SemanticTokensLegend {
        SemanticTokensLegend {
            token_types: TOKEN_TYPES.to_vec(),
            token_modifiers: vec![],
        }
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            server_info: None,
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                completion_provider: Some(CompletionOptions {
                    trigger_characters: Some(vec![
                        "@".to_string(),
                        "_".to_string(),
                        ".".to_string(),
                        "\"".to_string(),
                        "/".to_string(),
                        "<".to_string(),
                    ]),
                    ..CompletionOptions::default()
                }),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                semantic_tokens_provider: Some(
                    SemanticTokensOptions {
                        legend: Self::semantic_legend(),
                        range: None,
                        full: Some(SemanticTokensFullOptions::Bool(true)),
                        ..SemanticTokensOptions::default()
                    }
                    .into(),
                ),
                ..ServerCapabilities::default()
            },
        })
    }

    async fn initialized(&self, _: tower_lsp::lsp_types::InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "csl-lsp initialized")
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        self.documents
            .write()
            .await
            .insert(params.text_document.uri, params.text_document.text);
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        if let Some(change) = params.content_changes.into_iter().last() {
            self.documents
                .write()
                .await
                .insert(params.text_document.uri, change.text);
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        self.documents
            .write()
            .await
            .remove(&params.text_document.uri);
    }

    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let position = params.text_document_position.position;
        let uri = params.text_document_position.text_document.uri;

        let source = self
            .documents
            .read()
            .await
            .get(&uri)
            .cloned()
            .unwrap_or_default();
        let items = completion_items_for_position(&source, Some(&uri), position);

        Ok(Some(CompletionResponse::Array(items)))
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let position = params.text_document_position_params.position;
        let uri = params.text_document_position_params.text_document.uri;

        let source = self
            .documents
            .read()
            .await
            .get(&uri)
            .cloned()
            .unwrap_or_default();
        let Some(markdown) = hover_markdown_at(&source, position) else {
            return Ok(None);
        };

        Ok(Some(Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: markdown,
            }),
            range: None,
        }))
    }

    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> Result<Option<SemanticTokensResult>> {
        let uri = params.text_document.uri;
        let source = self
            .documents
            .read()
            .await
            .get(&uri)
            .cloned()
            .unwrap_or_default();
        let data = semantic_token_data(&source);

        Ok(Some(SemanticTokensResult::Tokens(SemanticTokens {
            result_id: None,
            data,
        })))
    }
}

pub fn completion_labels_for_prefix(prefix: &str) -> Vec<String> {
    completion_items_for_prefix(prefix)
        .into_iter()
        .map(|item| item.label)
        .collect()
}

pub fn completion_labels_at(source: &str, uri: Option<&Url>, position: Position) -> Vec<String> {
    completion_items_for_position(source, uri, position)
        .into_iter()
        .map(|item| item.label)
        .collect()
}

pub fn semantic_token_data(source: &str) -> Vec<SemanticToken> {
    let mut previous_line = 0u32;
    let mut previous_start = 0u32;

    lexer::semantic_tokens(source)
        .into_iter()
        .map(|spec| {
            let delta_line = spec.line.saturating_sub(previous_line);
            let delta_start = if delta_line == 0 {
                spec.start.saturating_sub(previous_start)
            } else {
                spec.start
            };

            previous_line = spec.line;
            previous_start = spec.start;

            SemanticToken {
                delta_line,
                delta_start,
                length: spec.length,
                token_type: semantic_token_type_index(spec.kind),
                token_modifiers_bitset: 0,
            }
        })
        .collect()
}

fn completion_items_for_position(
    source: &str,
    uri: Option<&Url>,
    position: Position,
) -> Vec<CompletionItem> {
    if let Some(prefix) = import_module_path_prefix_at_position(source, position) {
        return completion_items_for_import_module_path(uri, &prefix);
    }

    if let Some((module_alias, member_prefix)) = module_member_prefix_at_position(source, position)
    {
        let imports = parse_imported_modules(source);
        if let Some(module_path) = imports.get(&module_alias) {
            let member_items = completion_items_for_module_member(uri, module_path, &member_prefix);
            if !member_items.is_empty() {
                return member_items;
            }
        }
    }

    let prefix = prefix_at_position(source, position);
    completion_items_for_prefix(&prefix)
}

fn completion_items_for_import_module_path(uri: Option<&Url>, prefix: &str) -> Vec<CompletionItem> {
    let mut labels = BTreeSet::new();

    for module_name in module_catalog::standard_module_names() {
        if module_name.starts_with(prefix) {
            labels.insert(module_name.to_string());
        }
        if !prefix.starts_with('<')
            && module_name
                .trim_start_matches('<')
                .trim_end_matches('>')
                .starts_with(prefix)
        {
            labels.insert(module_name.to_string());
        }
    }

    if !prefix.starts_with('<') {
        for path in collect_local_module_paths(uri) {
            if path.starts_with(prefix) {
                labels.insert(path);
            }
        }
    }

    labels
        .into_iter()
        .map(|label| CompletionItem {
            label,
            kind: Some(CompletionItemKind::MODULE),
            detail: Some("module import path".to_string()),
            ..CompletionItem::default()
        })
        .collect()
}

fn completion_items_for_module_member(
    uri: Option<&Url>,
    module_path: &str,
    prefix: &str,
) -> Vec<CompletionItem> {
    let mut members = if module_path.starts_with('<') {
        standard_module_member_specs(module_path)
    } else {
        local_module_member_specs(uri, module_path)
    };

    members.retain(|spec| spec.label.starts_with(prefix));
    members.sort_by(|left, right| left.label.cmp(&right.label));
    members
        .into_iter()
        .map(|spec| CompletionItem {
            label: spec.label.clone(),
            kind: Some(spec.kind),
            detail: Some(spec.detail.clone()),
            documentation: Some(Documentation::MarkupContent(MarkupContent {
                kind: MarkupKind::Markdown,
                value: format!(
                    "### `{}`\n\nMember of module `{}`.",
                    spec.label, module_path
                ),
            })),
            ..CompletionItem::default()
        })
        .collect()
}

fn standard_module_member_specs(module_path: &str) -> Vec<ModuleMemberSpec> {
    module_catalog::standard_module_members(module_path)
        .unwrap_or(&[])
        .iter()
        .map(|member| {
            let kind = if member
                .chars()
                .all(|ch| ch.is_ascii_uppercase() || ch == '_' || ch.is_ascii_digit())
            {
                CompletionItemKind::CONSTANT
            } else {
                CompletionItemKind::FUNCTION
            };

            ModuleMemberSpec {
                label: (*member).to_string(),
                kind,
                detail: format!("module member ({module_path})"),
            }
        })
        .collect()
}

fn local_module_member_specs(uri: Option<&Url>, module_path: &str) -> Vec<ModuleMemberSpec> {
    let Some(uri) = uri else {
        return vec![];
    };
    let Ok(importer_file) = uri.to_file_path() else {
        return vec![];
    };

    let resolved = resolve_local_import_path(module_path, &importer_file);
    let Ok(module_source) = fs::read_to_string(&resolved) else {
        return vec![];
    };

    parse_module_symbols(&module_source)
}

fn resolve_local_import_path(module_path: &str, importer_file: &Path) -> PathBuf {
    let path = Path::new(module_path);
    if path.is_absolute() {
        return path.to_path_buf();
    }

    importer_file
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .join(path)
}

fn parse_module_symbols(source: &str) -> Vec<ModuleMemberSpec> {
    let mut symbol_by_label: HashMap<String, ModuleMemberSpec> = HashMap::new();

    for line in source.lines() {
        let statement = line.split("//").next().unwrap_or("").trim();
        if statement.is_empty() {
            continue;
        }

        let mut normalized = statement;
        if let Some(rest) = normalized.strip_prefix("export ") {
            normalized = rest.trim_start();
        }
        if let Some(rest) = normalized.strip_prefix("extern ") {
            normalized = rest.trim_start();
        }

        if let Some(rest) = normalized.strip_prefix("inline ") {
            normalized = rest.trim_start();
        }

        if let Some(rest) = normalized.strip_prefix("fn ") {
            if let Some(name) = take_identifier(rest) {
                symbol_by_label.insert(
                    name.to_string(),
                    ModuleMemberSpec {
                        label: name.to_string(),
                        kind: CompletionItemKind::FUNCTION,
                        detail: "function from imported module".to_string(),
                    },
                );
            }
            continue;
        }

        if let Some(rest) = normalized.strip_prefix("task ") {
            if let Some(name) = take_identifier(rest) {
                symbol_by_label.insert(
                    name.to_string(),
                    ModuleMemberSpec {
                        label: name.to_string(),
                        kind: CompletionItemKind::FUNCTION,
                        detail: "task from imported module".to_string(),
                    },
                );
            }
            continue;
        }

        if let Some(rest) = normalized.strip_prefix("const ") {
            if let Some(name) = take_identifier(rest) {
                symbol_by_label.insert(
                    name.to_string(),
                    ModuleMemberSpec {
                        label: name.to_string(),
                        kind: CompletionItemKind::CONSTANT,
                        detail: "const from imported module".to_string(),
                    },
                );
            }
            continue;
        }

        if let Some(rest) = normalized.strip_prefix("var ") {
            if let Some(name) = take_identifier(rest) {
                symbol_by_label.insert(
                    name.to_string(),
                    ModuleMemberSpec {
                        label: name.to_string(),
                        kind: CompletionItemKind::VARIABLE,
                        detail: "variable from imported module".to_string(),
                    },
                );
            }
            continue;
        }

        if let Some(rest) = normalized.strip_prefix("param ") {
            if let Some(name) = take_identifier(rest) {
                symbol_by_label.insert(
                    name.to_string(),
                    ModuleMemberSpec {
                        label: name.to_string(),
                        kind: CompletionItemKind::VARIABLE,
                        detail: "param from imported module".to_string(),
                    },
                );
            }
        }
    }

    let mut symbols: Vec<ModuleMemberSpec> = symbol_by_label.into_values().collect();
    symbols.sort_by(|left, right| left.label.cmp(&right.label));
    symbols
}

fn take_identifier(input: &str) -> Option<&str> {
    let bytes = input.as_bytes();
    if bytes.is_empty() || !is_ident_start_byte(bytes[0]) {
        return None;
    }

    let mut end = 1usize;
    while end < bytes.len() && is_ident_continue_byte(bytes[end]) {
        end += 1;
    }

    Some(&input[..end])
}

fn parse_imported_modules(source: &str) -> HashMap<String, String> {
    let mut imported = HashMap::new();
    let bytes = source.as_bytes();
    let mut search_from = 0usize;

    while let Some(relative_idx) = source[search_from..].find("@import_module(") {
        let import_idx = search_from + relative_idx;
        let after_call = import_idx + "@import_module(".len();

        let mut eq_idx = import_idx;
        let mut alias = None;
        while eq_idx > 0 {
            eq_idx -= 1;
            match bytes[eq_idx] {
                b'=' => {
                    alias = last_identifier(&source[..eq_idx]);
                    break;
                }
                b';' | b'{' | b'}' => break,
                _ => {}
            }
        }
        let Some(alias) = alias else {
            search_from = after_call;
            continue;
        };

        let mut cursor = after_call;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if cursor >= bytes.len() || bytes[cursor] != b'"' {
            search_from = after_call;
            continue;
        }
        cursor += 1;
        let module_start = cursor;

        while cursor < bytes.len() && bytes[cursor] != b'"' {
            cursor += 1;
        }
        if cursor >= bytes.len() {
            break;
        }

        let module_path = source[module_start..cursor].trim();
        if !module_path.is_empty() {
            imported.insert(alias, module_path.to_string());
        }

        search_from = cursor + 1;
    }

    imported
}

fn last_identifier(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut end = bytes.len();
    while end > 0 && !is_ident_continue_byte(bytes[end - 1]) {
        end -= 1;
    }
    if end == 0 {
        return None;
    }

    let mut start = end;
    while start > 0 && is_ident_continue_byte(bytes[start - 1]) {
        start -= 1;
    }

    Some(text[start..end].to_string())
}

fn collect_local_module_paths(uri: Option<&Url>) -> Vec<String> {
    let Some(uri) = uri else {
        return vec![];
    };
    let Ok(current_file) = uri.to_file_path() else {
        return vec![];
    };
    let Some(base_dir) = current_file.parent() else {
        return vec![];
    };

    let mut stack = vec![(base_dir.to_path_buf(), 0usize)];
    let mut discovered = BTreeSet::new();

    while let Some((dir, depth)) = stack.pop() {
        if depth > 6 || discovered.len() > 512 {
            continue;
        }

        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let path = entry.path();

            if file_type.is_dir() {
                if depth >= 6 {
                    continue;
                }

                let dir_name = entry.file_name();
                let dir_name = dir_name.to_string_lossy();
                if skip_dir_name(&dir_name) {
                    continue;
                }
                stack.push((path, depth + 1));
                continue;
            }

            if !file_type.is_file() {
                continue;
            }
            if path == current_file {
                continue;
            }
            if path.extension().and_then(|ext| ext.to_str()) != Some("csl") {
                continue;
            }

            let Ok(relative) = path.strip_prefix(base_dir) else {
                continue;
            };
            discovered.insert(relative.to_string_lossy().replace('\\', "/"));
        }
    }

    discovered.into_iter().collect()
}

fn skip_dir_name(name: &str) -> bool {
    matches!(
        name,
        ".git" | ".venv" | ".pytest_cache" | "target" | "node_modules"
    ) || name.starts_with('.')
}

fn import_module_path_prefix_at_position(source: &str, position: Position) -> Option<String> {
    let line = source.lines().nth(position.line as usize)?;
    let cursor = utf16_to_byte_index(line, position.character).min(line.len());
    let before_cursor = &line[..cursor];

    let import_pos = before_cursor.rfind("@import_module(")?;
    let after_import = &before_cursor[import_pos + "@import_module(".len()..];
    let quote_pos = after_import.find('"')?;
    let after_quote = &after_import[quote_pos + 1..];

    if after_quote.contains('"') {
        return None;
    }

    Some(after_quote.to_string())
}

fn module_member_prefix_at_position(source: &str, position: Position) -> Option<(String, String)> {
    let line = source.lines().nth(position.line as usize)?;
    let cursor = utf16_to_byte_index(line, position.character).min(line.len());
    let before_cursor = &line[..cursor];
    let bytes = before_cursor.as_bytes();

    let mut prefix_start = bytes.len();
    while prefix_start > 0 && is_ident_continue_byte(bytes[prefix_start - 1]) {
        prefix_start -= 1;
    }
    if prefix_start == 0 || bytes[prefix_start - 1] != b'.' {
        return None;
    }

    let module_end = prefix_start - 1;
    let mut module_start = module_end;
    while module_start > 0 && is_ident_continue_byte(bytes[module_start - 1]) {
        module_start -= 1;
    }
    if module_start == module_end {
        return None;
    }

    Some((
        before_cursor[module_start..module_end].to_string(),
        before_cursor[prefix_start..].to_string(),
    ))
}

fn completion_items_for_prefix(prefix: &str) -> Vec<CompletionItem> {
    let specs = if prefix.is_empty() {
        completion::catalog()
    } else {
        completion::specs_for_prefix(prefix)
    };

    specs
        .into_iter()
        .map(|spec| {
            let label = spec.label;
            CompletionItem {
                label: label.clone(),
                kind: Some(category_to_kind(spec.category)),
                detail: Some(category_label(spec.category).to_string()),
                documentation: completion::documentation_for(&label).map(|value| {
                    Documentation::MarkupContent(MarkupContent {
                        kind: MarkupKind::Markdown,
                        value,
                    })
                }),
                ..CompletionItem::default()
            }
        })
        .collect()
}

fn category_to_kind(category: CompletionCategory) -> CompletionItemKind {
    match category {
        CompletionCategory::Keyword => CompletionItemKind::KEYWORD,
        CompletionCategory::Type => CompletionItemKind::TYPE_PARAMETER,
        CompletionCategory::Builtin => CompletionItemKind::FUNCTION,
    }
}

fn category_label(category: CompletionCategory) -> &'static str {
    match category {
        CompletionCategory::Keyword => "keyword",
        CompletionCategory::Type => "type",
        CompletionCategory::Builtin => "builtin interface",
    }
}

fn semantic_token_type_index(kind: &str) -> u32 {
    match kind {
        "keyword" => 0,
        "type" => 1,
        "function" => 2,
        "variable" => 3,
        "string" => 4,
        "number" => 5,
        "comment" => 6,
        "macro" => 7,
        _ => 3,
    }
}

pub fn hover_markdown_at(source: &str, position: Position) -> Option<String> {
    let symbol = symbol_at_position(source, position)?;
    completion::documentation_for(&symbol)
}

fn prefix_at_position(source: &str, position: Position) -> String {
    let Some(line) = source.lines().nth(position.line as usize) else {
        return String::new();
    };

    let cursor = utf16_to_byte_index(line, position.character);
    let before_cursor = &line[..cursor.min(line.len())];

    before_cursor
        .chars()
        .rev()
        .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '@')
        .collect::<String>()
        .chars()
        .rev()
        .collect()
}

fn symbol_at_position(source: &str, position: Position) -> Option<String> {
    let line = source.lines().nth(position.line as usize)?;
    if line.is_empty() {
        return None;
    }

    let cursor = utf16_to_byte_index(line, position.character).min(line.len());
    let before_cursor = &line[..cursor];
    let after_cursor = &line[cursor..];

    let left = before_cursor
        .chars()
        .rev()
        .take_while(|ch| is_symbol_char(*ch))
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();

    let right = after_cursor
        .chars()
        .take_while(|ch| is_symbol_char(*ch))
        .collect::<String>();

    let symbol = format!("{}{}", left, right);
    if symbol.is_empty() {
        return None;
    }

    Some(symbol)
}

fn is_symbol_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ch == '@'
}

fn is_ident_start_byte(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn is_ident_continue_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn utf16_to_byte_index(line: &str, character: u32) -> usize {
    let target = character as usize;
    let mut utf16_seen = 0usize;

    for (idx, ch) in line.char_indices() {
        if utf16_seen >= target {
            return idx;
        }
        utf16_seen += ch.len_utf16();
    }

    line.len()
}
