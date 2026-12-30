# Dependency-aware roadmap

0. **Foundation** — project docs, initial syntax specification, architecture decisions and CI. Baseline verified in CI.
1. **Minimal language** — lexer, parser, AST, simple semantic check, evaluator, diagnostics and tested CLI. Modular frontend, static checker and expanded language verified on Windows, macOS and Linux.
2. **Safety** — initial primitive/static types authored, full ownership, borrowing, lifetime inference, checked references and safe concurrency. Not started.
3. **Native engine** — typed stack IR and verifier implemented/tested; IR executor and differential testing verified on all three OS (PR CI 52702822455); optimizer and initial host-native AOT authored with partial CI verification; direct LLVM/Cranelift backend decision, machine-code generation and debug symbols remain.
4. **Portability** — native/PHP/Python runtimes, conformance, environment doctor and setup. Not started.
5. **Developer toolchain** — 222-function standard library verified; 303-function expansion authored pending CI; package manager, manifest and lockfile, build profiles remain.
6. **Deployment** — shared hosting, VPS/VDS, cloud and containers with permissions and resource isolation. Not started.
7. **Platforms** — Windows/Linux/macOS/Android/iOS/WASM with real SDK requirements. Not started.
8. **Developer experience** — LSP, VS Code, formatter, debugger, profiling and templates. Not started.
9. **Stabilization** — documentation website, specifications, security audits, cross-platform tests, benchmarks and releases. Not started.

Do not create empty directories just to claim milestones.

