# Dependency-aware roadmap

0. **Foundation** — project docs, initial syntax specification, architecture decisions and CI. Baseline verified in CI.
1. **Minimal language** — lexer, parser, AST, simple semantic check, evaluator, diagnostics and tested CLI. Modular frontend, static checker and expanded language verified on Windows, macOS and Linux.
2. **Safety** — primitive/static types and reliability checks verified; explicit move flow tested on Linux, Windows and macOS; explicit generic functions and flat arrays verified on all three OS (push CI 52714996674); full ownership, borrowing, lifetime inference, checked references and safe concurrency remain.
3. **Native engine** — typed stack IR and verifier implemented/tested; IR executor and differential testing verified on all three OS (PR CI 52702822455); optimizer and host-native AOT through Rust source/rustc verified on all three OS at 29cb096 (PR run 52705061615); direct LLVM/Cranelift lowering, cross-target builds and debug symbols remain.
4. **Portability** — AST/IR/host-native conformance verified; restricted PHP/Python runtimes, environment doctor tested on Linux, Windows and macOS, setup remains.
5. **Developer toolchain** — 390 fixed built-ins plus 21 parametric collection operations verified, 525 tests per OS in push CI 52714996674, with all built-in examples exercised in AST, IR, optimized IR and native executable; offline local manifest and lockfile tested on Linux, Windows and macOS; hash-pinned exact-version catalog and package lifecycle authored/tested; hosted registry, transitive remote resolution and profiles remain.
6. **Deployment** — shared hosting, VPS/VDS, cloud and containers with permissions and resource isolation. PHP shared-hosting and Python-hosting adapters are under development; not a supported deployment target yet. Local HTTP and opt-in Linux namespace wrapper exist; audited multi-tenant deployment remains.
7. **Platforms** — Windows/Linux/macOS hosted native toolchain verified; Android/iOS/WASM and platform SDKs remain.
8. **Developer experience** — LSP, VS Code and raw IR debugger implemented; scope-aware analysis, native debugger, formatter and profiling remain.
9. **Stabilization** — specification and cross-platform tests in place; documentation website, security audits, benchmarks and release stabilization remain.

Do not create empty directories just to claim milestones.


### Phase 2 application and science expansion

General IVP, adaptive stiff solver, linear BVP, 1D heat and static web UI/typed embedding implementation awaits CI. Next: additional scientific families, native and browser UI bridges, multi-asset and SCSS pipeline, safe HTTP/database integration, explicit capability permissions and audited process isolation. Native GUI, arbitrary foreign GUI language execution and public network serving are not implemented by static packaging.

Local HTTP development adapter and extra numerical methods now authored (await CI). Next: audited production HTTP adapters and resource capabilities, UI event bindings/native GUI, DAE and broader PDE/BVP numerical families.

Small-app bundles: runtime-based packaging now authored; future direct standalone native backend must replace rustc without claiming full GUI/game support.

## Alpha.2 large developer-state checkpoint (2026-12-30)

Previous exact 1210416fa56400f0587c209a349f6762a3ff30a6 push 52789671631 passed Windows/Linux/macOS with 605 Rust tests per host and real host installers, independent verify 163402031868 passed. PR 52789683728 Linux/Windows passed, macOS cancelled before execution. Owner requested a substantially larger alpha.2 before publication, so old head must not merge; main and alpha.1 release remain unchanged.

New implementation: private per-user state root with cache/ and crashdumps/ initialized by setup, kept after uninstall. Hash-pinned content-addressed cache integrated into HTTPS registry/manifest/source downloads, online/offline/refresh/off policies, hit validation, bounded count/size/retention, exclusive publication, corrupt repair, explicit import/verify/prune/clear. No trusted executable or IR cache; no symlink/reparse cleanup or unpinned network fallback offline. Local Rust panic redacted text reports, abnormal child exit reporting, explicit opt-in Windows MiniDumpNormal snapshots (sensitive, no telemetry), bounded pruning, CLI show/list/status. Linux/macOS native core dumps not automated and unhandled unsupervised faults may not record. Process-isolated shell, bounded UTF-8 command lines, pwd, supervise, actual optimizer inspect and AST/IR/optimized/native verify. Native UI adapts deeply nested action controls and wraps status/labels; rejects control chars in event labels. Eight new leaf math/motion/metric libraries bring total to 20: anglesx, combinx, motionx, rangesx, seriesx, scalex, metricx, vec2x. New project verify and diagnostics helper scripts and EN/UZ/RU state docs. Other locale start guides remain as before.

Acceptance: strict Rust fmt/Clippy/test on exact three-host PR and push, native image/widget, installer/locale/editor, actual state directory/retention, Windows minidump and offline cache smoke, real HTTPS with server shut down and invalid cache rejection, complete package hashes. Python syntax and shell syntax checked locally; Rust toolchain unavailable locally, so all authored Rust tests and exact installer smoke need hosted verification. No fake completion or stable/native-full-ABI/GUI-toolkit claims. Preserve explicit user merge/release gates.

## 2026-12-31 — Alpha.2 release and multilingual documentation

PR #6 merged at d1a023182641a8dc79d98e057e5dd952738891ff. Its exact main push 52895296638 passed all three hosted strict jobs and independent package verification, but skipped release because the default GitHub merge message did not equal the required release title. The tree-identical release trigger 59317ccf03fd5faeb8477ae3c26cf64b8cb2f6ac used the exact title Release INFINITE v0.1.0-alpha.2. Push 52896266465 passed Linux, Windows, macOS, verify-packages and release. Public prerelease and tag v0.1.0-alpha.2 verified at that SHA; six installer/checksum assets, no replacement of alpha.1. Existing publication gates remain intact.

Documentation follow-up: one ten-language source (docs/content.json), generated Markdown and static page/ GitHub Pages site, New-to-existing immutable rollover and localized download/checksum links. Full user guides cover setup, syntax/types, native/VM, science, packages, UI/backend, tools and limits. Canonical technical API remains in docs/lang (primarily English); preserve Japanese installer START as the eleventh locale. Alpha.2 published installers still contain the previous start guides; future installer builds include the complete generated localized guide, and additional independent package assertions require these files. Local Node generation, locale/link/rollover negative tests and Python syntax checks passed. Hosted docs/package checks and Pages deployment are required before calling the follow-up published.
