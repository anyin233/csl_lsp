use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::RwLock;
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::{
    CompletionItem, CompletionItemKind, CompletionOptions, CompletionParams, CompletionResponse,
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
    InitializeParams, InitializeResult, MessageType, Position, SemanticToken, SemanticTokenType,
    SemanticTokens, SemanticTokensFullOptions, SemanticTokensLegend, SemanticTokensOptions,
    SemanticTokensParams, SemanticTokensResult, ServerCapabilities, TextDocumentSyncCapability,
    TextDocumentSyncKind, Url,
};
use tower_lsp::{Client, LanguageServer};

use crate::completion::{self, CompletionCategory};
use crate::lexer;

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
                    trigger_characters: Some(vec!["@".to_string(), "_".to_string()]),
                    ..CompletionOptions::default()
                }),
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
        let prefix = prefix_at_position(&source, position);
        let items = completion_items_for_prefix(&prefix);

        Ok(Some(CompletionResponse::Array(items)))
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

fn completion_items_for_prefix(prefix: &str) -> Vec<CompletionItem> {
    let specs = if prefix.is_empty() {
        completion::catalog()
    } else {
        completion::specs_for_prefix(prefix)
    };

    specs
        .into_iter()
        .map(|spec| CompletionItem {
            label: spec.label,
            kind: Some(category_to_kind(spec.category)),
            ..CompletionItem::default()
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
