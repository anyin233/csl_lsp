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

## CSL Language References

- https://sdk.cerebras.net/csl/language_index
- https://sdk.cerebras.net/csl/Language/Syntax
- https://sdk.cerebras.net/csl/Language/Builtins
