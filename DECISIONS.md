# Architecture decisions

## ADR-001 — Rust host (2026-12-30)
Use stable Rust for a dependency-free first lexer/parser/interpreter. This **does not** mean INFINITE itself has a proven memory-safe ownership checker.

## ADR-002 — Interpreter before native codegen
Start with an executable subset to validate syntax and semantics before typed IR and codegen. LLVM versus Cranelift remains an open decision pending evaluation.

## ADR-003 — Deliberately small syntax
Support exactly one `fn main()`, `let` and `print` statements; require braces and semicolons; checked i64; strings and booleans with no coercions. Optional semicolons are proposed but not implemented.

## ADR-004 — Honest runtime parity
Native, PHP and Python runtime parity must be demonstrated by common conformance tests. No claim of shared-hosting support from the Rust prototype alone.
