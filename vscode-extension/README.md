# CSL Language Support

VS Code extension for Cerebras CSL.

## Features

- Starts the Rust `csl-lsp` language server.
- Completion for CSL keywords, types, and builtins.
- Semantic tokens for syntax highlighting.
- Basic TextMate grammar fallback for CSL files.
- If no compatible bundled server exists, the extension attempts a first-run local build
  from bundled Rust source for the current platform.

## Runtime Build Requirements

- `cargo` available in `PATH` on the machine running the extension host.
- Network access for Cargo dependency download on first build (if cache is empty).

## Packaging

From repository root:

```bash
cargo build --release
npm install --prefix vscode-extension
npm run prepare:lsp-source --prefix vscode-extension
npm run prepare:server --prefix vscode-extension
npm run package:vsix:local --prefix vscode-extension
```
