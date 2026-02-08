# Task Plan: Rust CSL LSP (completion + syntax highlighting)

## Goal
Build a Rust-based Language Server Protocol implementation for CSL (Cerebras WSE) that provides auto-completion and syntax highlighting support using CSL language-guide semantics.

## Current Phase
Phase 5

## Phases
### Phase 1: Requirements & Discovery
- [x] Understand user intent
- [x] Identify constraints and requirements
- [x] Document findings in findings.md
- **Status:** complete

### Phase 2: Planning & Structure
- [x] Define technical approach
- [x] Create project structure
- [x] Document implementation plan in docs/plans/
- **Status:** complete

### Phase 3: Test-First Implementation
- [x] Write failing tests first (completion + tokens)
- [x] Implement minimal code to pass
- [x] Refactor while keeping tests green
- **Status:** complete

### Phase 4: Testing & Verification
- [x] Run full test suite
- [x] Verify requirements mapped to tests
- [x] Record test evidence in progress.md
- **Status:** complete

### Phase 5: Delivery
- [x] Summarize implementation and limitations
- [x] Provide run instructions
- [x] Include source links
- **Status:** complete

## Key Questions
1. Which CSL keywords/types/builtins should be included for completion?
2. Which semantic token classes are needed for practical syntax highlighting?

## Decisions Made
| Decision | Rationale |
|----------|-----------|
| Use `tower-lsp` with a single binary crate | Standard Rust LSP stack with straightforward async server setup |
| Use a lightweight CSL lexer for semantic tokens | Enables deterministic highlighting without needing full parser |
| Use completion list populated from CSL docs | Keeps completion aligned with official language guide |
| Use strict test-first cycles for each capability | Meets user requirement and ensures behavior-level verification |

## Errors Encountered
| Error | Attempt | Resolution |
|-------|---------|------------|
| `cargo fmt --check` initially failed | 1 | Ran `cargo fmt` and re-ran `cargo fmt --check` |

## Notes
- Implementation and verification complete.
- Remaining enhancement opportunities are optional (incremental sync, diagnostics, deeper parser).
