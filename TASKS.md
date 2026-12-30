# INFINITE task tracker

Labels: `[x]` verified; `[~]` partial; `[ ]` not implemented; `[!]` blocked; `[?]` architectural decision needed.

- [~] Foundation docs, decisions, initial specification and CI authored, pending CI verification.
- [~] Lexer/parser/AST/interpreter with simple precheck authored, pending Rust compilation.
- [~] CLI, hello example and 13 unit tests authored, pending Rust execution.
- [!] Local Rust toolchain unavailable (`rustc`, `cargo` missing; outbound downloads blocked).
- [ ] Inspect GitHub Actions and fix any compilation, Clippy and test failures.
- [ ] Extract independent source manager, lexer, parser, AST, diagnostics and semantic modules.
- [ ] Implement real static name resolution and type checking (current check evaluates code).
- [ ] Add file/span errors, regression and fuzz tests.
- [ ] Design and implement richer language semantics, typed functions, types and scopes.
- [ ] Investigate LLVM and Cranelift native backend capabilities, then implement typed IR.
- [ ] Ownership and borrowing compile-fail conformance suite and implementation.
- [ ] Implement `inf.toml` manifest handling, package lockfile and CLI.
- [ ] Implement `inf doctor` and setup with real probes.
- [ ] Native/PHP/Python common conformance matrix and independent runtimes.
- [ ] Expand platform tooling, libraries and documentation only with verified functionality.

**NEXT:** Inspect first CI run, fix failures on the feature branch, then record checked results and exact continuation checkpoint.
