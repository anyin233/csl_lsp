# csl-lsp

Rust Language Server Protocol implementation for CSL (Cerebras WSE).

## Features

- Auto-completion for CSL keywords, core types, and documented `@` builtins.
- Syntax highlighting via LSP semantic tokens for keywords, types, builtins, strings, numbers, comments, and identifiers.

## Build

```bash
cargo build
```

## Run

```bash
cargo run
```

The server uses stdio transport, so configure your editor to launch `csl-lsp` for CSL files.

## Test

```bash
cargo test
```

## Build VS Code Plugin

Prerequisites:

- Rust toolchain (`cargo`)
- Node.js + npm

This repository exposes Cargo aliases for split builds:

### Build LSP only

```bash
cargo build-lsp
```

Equivalent command:

```bash
cargo build --release
```

### Build VS Code plugin (`.vsix`)

```bash
cargo build-plugin
```

Fast path (skip `npm install`):

```bash
cargo build-plugin-fast
```

`cargo build-plugin` runs this integrated pipeline from the repository root:

```bash
npm install --prefix vscode-extension
cargo build --release
npm run prepare:lsp-source --prefix vscode-extension
npm run prepare:server --prefix vscode-extension
npm run package:vsix:local --prefix vscode-extension
```

The packaged extension is written to:

```text
vscode-extension/csl-language-support-<version>.vsix
```

Install it locally in VS Code:

```bash
code --install-extension vscode-extension/csl-language-support-*.vsix
```

Note: the plugin package is Node-based, so plugin builds still require `npm`/`vsce`
to be available even when triggered from `cargo`.

## CSL Language References

- https://sdk.cerebras.net/csl/language_index
- https://sdk.cerebras.net/csl/Language/Syntax
- https://sdk.cerebras.net/csl/Language/Builtins
