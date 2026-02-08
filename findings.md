# Findings & Decisions

## Requirements
- Implement an LSP in Rust for CSL.
- Read official CSL language guide first.
- Provide auto-completion.
- Provide syntax highlighting.
- Write a plan before coding.
- Follow test-driven-development during development.

## Research Findings
- CSL syntax includes variable declarations with `const`, `var`, `param` and storage classes like `extern` and `export`.
- Core control-flow tokens include `if`, `else`, `for`, `while`, `switch`, `break`, `continue`, and `return`.
- Types include scalar and comptime forms such as `bool`, `i8/i16/i32/i64`, `u8/u16/u32/u64`, `f16/f32`, `bf16`, `cb16`, `comptime_int`, and `comptime_float`.
- Builtins are `@`-prefixed and documented across builtins pages; extracted a comprehensive heading list from official `.rst` sources.
- Comments support `//` line comments and `/* ... */` block comments.

## Technical Decisions
| Decision | Rationale |
|----------|-----------|
| Model syntax highlighting via LSP semantic tokens | Directly satisfies highlighting capability from server side |
| Implement keyword/type/builtin completion from static tables | Reliable behavior and deterministic tests |
| Keep parser shallow (lexer-level) for MVP | Faster implementation with clear correctness boundaries |
| Use full text sync (`TextDocumentSyncKind::FULL`) | Simplifies correctness for initial implementation |

## Issues Encountered
| Issue | Resolution |
|-------|------------|
| CSL docs are spread across pages | Consolidated tokens from language index + syntax + builtins pages |
| Initial formatting check failed | Applied `cargo fmt` then re-checked |

## Resources
- https://sdk.cerebras.net/csl/language_index
- https://sdk.cerebras.net/csl/Language/Syntax
- https://sdk.cerebras.net/csl/Language/Builtins
- https://sdk.cerebras.net/_sources/csl/Language/Builtins.rst.txt
- https://sdk.cerebras.net/_sources/csl/Language/Builtins_wse3.rst.txt
- https://sdk.cerebras.net/_sources/csl/Language/Types.rst.txt

## Visual/Browser Findings
- Language index enumerates major syntax, type system, and builtin sections.
- Syntax page confirms declaration forms and comment styles.
- Builtins pages provide canonical `@builtin` names for completion corpus.
