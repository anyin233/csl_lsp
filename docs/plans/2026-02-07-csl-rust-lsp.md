# CSL Rust LSP Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a Rust LSP server for CSL that provides keyword/type/builtin auto-completion and semantic-token syntax highlighting.

**Architecture:** Implement a `tower-lsp` binary with pure helper modules for completion catalog and CSL lexical tokenization. Expose completion and semantic token handlers through `Backend` while keeping core logic unit-testable without spinning up an LSP transport.

**Tech Stack:** Rust stable, `tower-lsp`, `tokio`, `serde`, `serde_json` (if needed), `pretty_assertions` for tests.

---

### Task 1: Bootstrap Rust project and test harness

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs`
- Create: `src/lib.rs`
- Create: `tests/smoke.rs`

**Step 1: Write the failing smoke test**

```rust
#[test]
fn lsp_library_exports_backend_builder() {
    let server_name = csl_lsp::server_name();
    assert_eq!(server_name, "csl-lsp");
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test lsp_library_exports_backend_builder -- --exact`
Expected: FAIL with unresolved crate item `server_name`

**Step 3: Write minimal implementation**

```rust
pub fn server_name() -> &'static str {
    "csl-lsp"
}
```

**Step 4: Run test to verify it passes**

Run: `cargo test lsp_library_exports_backend_builder -- --exact`
Expected: PASS

**Step 5: Commit**

```bash
git add Cargo.toml src/lib.rs src/main.rs tests/smoke.rs
git commit -m "build: scaffold rust project for csl lsp"
```

### Task 2: Add completion catalog with TDD

**Files:**
- Create: `src/completion.rs`
- Modify: `src/lib.rs`
- Create: `tests/completion_catalog.rs`

**Step 1: Write the failing test**

```rust
#[test]
fn completion_catalog_includes_core_csl_keywords_and_types() {
    let items = csl_lsp::completion::catalog();
    assert!(items.iter().any(|i| i.label == "const"));
    assert!(items.iter().any(|i| i.label == "fn"));
    assert!(items.iter().any(|i| i.label == "u32"));
    assert!(items.iter().any(|i| i.label == "@rpc"));
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test completion_catalog_includes_core_csl_keywords_and_types -- --exact`
Expected: FAIL because module/function does not exist

**Step 3: Write minimal implementation**

```rust
pub fn catalog() -> Vec<CompletionSpec> {
    vec![
        kw("const"), kw("fn"), ty("u32"), builtin("@rpc"),
    ]
}
```

**Step 4: Run test to verify it passes**

Run: `cargo test completion_catalog_includes_core_csl_keywords_and_types -- --exact`
Expected: PASS

**Step 5: Commit**

```bash
git add src/completion.rs src/lib.rs tests/completion_catalog.rs
git commit -m "feat: add csl completion catalog primitives"
```

### Task 3: Add prefix-based completion filtering with TDD

**Files:**
- Modify: `src/completion.rs`
- Create: `tests/completion_filter.rs`

**Step 1: Write the failing test**

```rust
#[test]
fn completion_filter_returns_prefix_matches_only() {
    let labels = csl_lsp::completion::labels_for_prefix("co");
    assert!(labels.contains(&"const".to_string()));
    assert!(!labels.contains(&"while".to_string()));
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test completion_filter_returns_prefix_matches_only -- --exact`
Expected: FAIL for missing `labels_for_prefix`

**Step 3: Write minimal implementation**

```rust
pub fn labels_for_prefix(prefix: &str) -> Vec<String> {
    catalog()
        .into_iter()
        .map(|spec| spec.label)
        .filter(|label| label.starts_with(prefix))
        .collect()
}
```

**Step 4: Run test to verify it passes**

Run: `cargo test completion_filter_returns_prefix_matches_only -- --exact`
Expected: PASS

**Step 5: Commit**

```bash
git add src/completion.rs tests/completion_filter.rs
git commit -m "feat: add prefix filtering for completion items"
```

### Task 4: Build CSL lexer and semantic token mapping with TDD

**Files:**
- Create: `src/lexer.rs`
- Modify: `src/lib.rs`
- Create: `tests/semantic_tokens.rs`

**Step 1: Write the failing test**

```rust
#[test]
fn semantic_tokens_classify_keywords_types_builtins_comments_and_numbers() {
    let source = "const x: u32 = @mov32(1); // note";
    let tokens = csl_lsp::lexer::semantic_tokens(source);

    assert!(tokens.iter().any(|t| t.lexeme == "const" && t.kind == "keyword"));
    assert!(tokens.iter().any(|t| t.lexeme == "u32" && t.kind == "type"));
    assert!(tokens.iter().any(|t| t.lexeme == "@mov32" && t.kind == "function"));
    assert!(tokens.iter().any(|t| t.lexeme == "1" && t.kind == "number"));
    assert!(tokens.iter().any(|t| t.lexeme.starts_with("//") && t.kind == "comment"));
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test semantic_tokens_classify_keywords_types_builtins_comments_and_numbers -- --exact`
Expected: FAIL for missing lexer module/function

**Step 3: Write minimal implementation**

```rust
pub fn semantic_tokens(source: &str) -> Vec<SemanticTokenSpec> {
    // token scanning for comments, numbers, strings, identifiers, @builtins
}
```

**Step 4: Run test to verify it passes**

Run: `cargo test semantic_tokens_classify_keywords_types_builtins_comments_and_numbers -- --exact`
Expected: PASS

**Step 5: Commit**

```bash
git add src/lexer.rs src/lib.rs tests/semantic_tokens.rs
git commit -m "feat: add csl lexical semantic token classifier"
```

### Task 5: Connect completion and semantic tokens to LSP backend with TDD

**Files:**
- Create: `src/backend.rs`
- Modify: `src/main.rs`
- Modify: `src/lib.rs`
- Create: `tests/backend_requests.rs`

**Step 1: Write the failing tests**

```rust
#[tokio::test]
async fn backend_completion_returns_const_for_co_prefix() {
    let labels = csl_lsp::backend::completion_labels_for_source("co", "co").await;
    assert!(labels.contains(&"const".to_string()));
}

#[tokio::test]
async fn backend_semantic_tokens_encode_comment_and_builtin() {
    let encoded = csl_lsp::backend::semantic_token_data("@rpc(); // hi").await;
    assert!(!encoded.is_empty());
}
```

**Step 2: Run tests to verify they fail**

Run: `cargo test backend_ -- --nocapture`
Expected: FAIL due missing backend helpers

**Step 3: Write minimal implementation**

```rust
impl LanguageServer for Backend {
    async fn completion(...) -> Result<Option<CompletionResponse>> { ... }
    async fn semantic_tokens_full(...) -> Result<Option<SemanticTokensResult>> { ... }
}
```

**Step 4: Run tests to verify they pass**

Run: `cargo test backend_ -- --nocapture`
Expected: PASS

**Step 5: Commit**

```bash
git add src/backend.rs src/main.rs src/lib.rs tests/backend_requests.rs
git commit -m "feat: wire completion and semantic tokens into lsp backend"
```

### Task 6: End-to-end verification and usage docs

**Files:**
- Create: `README.md`
- Modify: `progress.md`
- Modify: `task_plan.md`

**Step 1: Write failing doc test expectation**

```rust
#[test]
fn readme_mentions_semantic_tokens_and_completion() {
    let readme = std::fs::read_to_string("README.md").unwrap();
    assert!(readme.contains("completion"));
    assert!(readme.contains("semantic tokens"));
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test readme_mentions_semantic_tokens_and_completion -- --exact`
Expected: FAIL because README missing text

**Step 3: Write minimal implementation**
- Add run instructions and capability list to `README.md`.

**Step 4: Run final verification suite**

Run: `cargo fmt --check && cargo test`
Expected: all tests PASS

**Step 5: Commit**

```bash
git add README.md progress.md task_plan.md
git commit -m "docs: add csl lsp usage and verification notes"
```
