# INFINITE task tracker

- [x] Initial foundation, lexer/parser/interpreter and baseline CI verified in PR run 52699663706.
- [~] Modular frontend, source spans and static checker with typed functions/control flow authored; new CI verification pending.
- [~] Scientific and general standard library (154 registered functions with per-function tests) authored; verification pending.
- [~] Source, runtime and numeric-domain limits; regression and CLI tests authored; verification pending.
- [!] Local Rust toolchain unavailable.
- [ ] Verify the new Linux/Windows/macOS CI matrix and fix actual failures.
- [ ] Commit rustfmt-normalized sources and enforce formatting check; this iteration's CI currently formats before testing.
- [~] Typed stack IR lowering and verifier with source spans, calls, branches, stack joins, definite initialization and seven tests; CI pending.
- [ ] Implement independent IR executor and AST/IR differential tests.
- [ ] Investigate native backend, ownership/borrowing and generic data structures.
- [ ] Expand stdlib to exact decimal/big integers, matrices, IO and packages with explicit permissions and limits.
- [ ] Implement project manifest, lockfile and CLI doctor.
- [ ] Native/PHP/Python conformance, target SDKs, developer tools and release engineering.

