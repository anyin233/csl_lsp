# VS Code Plugin Packaging Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Package the existing Rust `csl-lsp` server as an installable VS Code extension (`.vsix`) that wires CSL language activation to LSP completion and semantic-token highlighting.

**Architecture:** Create a dedicated `vscode-extension/` Node package that contributes CSL language metadata and starts the Rust LSP via `vscode-languageclient`. Bundle a release binary into `vscode-extension/server/` during packaging.

**Tech Stack:** VS Code extension manifest, Node.js (CommonJS), `vscode-languageclient`, `@vscode/vsce`, Rust release build.

---

### Task 1: Test scaffold for plugin packaging helpers

**Files:**
- Create: `vscode-extension/test/server-path.test.js`
- Create: `vscode-extension/lib/server-path.js`

**Step 1: Write the failing tests**
- Test that bundled binary path is preferred when present.
- Test that fallback command is `csl-lsp(.exe)` when bundled binary is absent.

**Step 2: Run test to verify it fails**
Run: `npm test --prefix vscode-extension`
Expected: FAIL due missing module/functions.

**Step 3: Write minimal implementation**
- Add platform-aware server path resolver.

**Step 4: Run tests to verify pass**
Run: `npm test --prefix vscode-extension`
Expected: PASS.

### Task 2: Test manifest constraints then implement extension manifest

**Files:**
- Create: `vscode-extension/test/manifest.test.js`
- Create: `vscode-extension/package.json`
- Create: `vscode-extension/language-configuration.json`
- Create: `vscode-extension/syntaxes/csl.tmLanguage.json`

**Step 1: Write failing tests**
- Manifest includes `onLanguage:csl` activation.
- `contributes.languages` includes `.csl` language id.
- Grammar contribution present.

**Step 2: Run tests to verify fail**
Run: `npm test --prefix vscode-extension`
Expected: FAIL due missing manifest/contributions.

**Step 3: Implement manifest and language assets**
- Add manifest, language config, grammar.

**Step 4: Run tests to verify pass**
Run: `npm test --prefix vscode-extension`
Expected: PASS.

### Task 3: Wire VS Code extension runtime

**Files:**
- Create: `vscode-extension/extension.js`
- Modify: `vscode-extension/package.json`

**Step 1: Write failing runtime-shape tests**
- `extension.js` exports `activate` and `deactivate`.

**Step 2: Run tests to verify fail**
Run: `npm test --prefix vscode-extension`
Expected: FAIL until runtime module exists.

**Step 3: Implement minimal runtime**
- Start `LanguageClient` for CSL files with resolved server command.

**Step 4: Re-run tests**
Run: `npm test --prefix vscode-extension`
Expected: PASS.

### Task 4: Bundle server binary and package VSIX

**Files:**
- Create: `vscode-extension/scripts/copy-server.mjs`
- Create: `vscode-extension/.vscodeignore`
- Modify: `vscode-extension/package.json`

**Step 1: Build server release binary**
Run: `cargo build --release`
Expected: Rust binary at `target/release/csl-lsp`.

**Step 2: Copy server into extension bundle**
Run: `npm run prepare:server --prefix vscode-extension`
Expected: `vscode-extension/server/csl-lsp` created.

**Step 3: Package extension**
Run: `npm run package:vsix --prefix vscode-extension`
Expected: `.vsix` artifact produced.

**Step 4: Final verification**
Run:
- `npm test --prefix vscode-extension`
- `cargo test`
Expected: all tests PASS.
