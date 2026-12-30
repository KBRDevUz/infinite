# Dependency-aware roadmap

0. **Foundation** — project docs, initial syntax specification, architecture decisions and CI. Baseline verified in CI.
1. **Minimal language** — lexer, parser, AST, simple semantic check, evaluator, diagnostics and tested CLI. Modular frontend, static checker and expanded language verified on Windows, macOS and Linux.
2. **Safety** — primitive/static types and reliability checks verified; explicit move flow tested on Linux, Windows and macOS; explicit generic functions and flat arrays verified on all three OS (push CI 52714996674); full ownership, borrowing, lifetime inference, checked references and safe concurrency remain.
3. **Native engine** — typed stack IR and verifier implemented/tested; IR executor and differential testing verified on all three OS (PR CI 52702822455); optimizer and host-native AOT through Rust source/rustc verified on all three OS at 29cb096 (PR run 52705061615); direct LLVM/Cranelift lowering, cross-target builds and debug symbols remain.
4. **Portability** — AST/IR/host-native conformance verified; restricted PHP/Python runtimes, environment doctor tested on Linux, Windows and macOS, setup remains.
5. **Developer toolchain** — 390 fixed built-ins plus 21 parametric collection operations verified, 525 tests per OS in push CI 52714996674, with all built-in examples exercised in AST, IR, optimized IR and native executable; offline local manifest and lockfile tested on Linux, Windows and macOS; hash-pinned exact-version catalog and package lifecycle authored/tested; hosted registry, transitive remote resolution and profiles remain.
6. **Deployment** — shared hosting, VPS/VDS, cloud and containers with permissions and resource isolation. Local HTTP and opt-in Linux namespace wrapper exist; audited multi-tenant deployment remains.
7. **Platforms** — Windows/Linux/macOS hosted native toolchain verified; Android/iOS/WASM and platform SDKs remain.
8. **Developer experience** — LSP, VS Code and raw IR debugger implemented; scope-aware analysis, native debugger, formatter and profiling remain.
9. **Stabilization** — specification and cross-platform tests in place; documentation website, security audits, benchmarks and release stabilization remain.

Do not create empty directories just to claim milestones.


### Phase 2 application and science expansion

General IVP, adaptive stiff solver, linear BVP, 1D heat and static web UI/typed embedding implementation awaits CI. Next: additional scientific families, native and browser UI bridges, multi-asset and SCSS pipeline, safe HTTP/database integration, explicit capability permissions and audited process isolation. Native GUI, arbitrary foreign GUI language execution and public network serving are not implemented by static packaging.

Local HTTP development adapter and extra numerical methods now authored (await CI). Next: audited production HTTP adapters and resource capabilities, UI event bindings/native GUI, DAE and broader PDE/BVP numerical families.

Small-app bundles: runtime-based packaging now authored; future direct standalone native backend must replace rustc without claiming full GUI/game support.
