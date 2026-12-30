# INFINITE task tracker

- [x] Initial foundation, lexer/parser/interpreter and baseline CI verified in PR run 52699663706.
- [x] Modular frontend, static checker, typed functions/control flow and source spans; cross-platform verified at 835ff42, run 52700771536.
- [x] 154 standard library functions with per-function tests, numerical/domain checks and language/CLI regressions; cross-platform verified at 835ff42.
- [x] Typed stack IR lowering and verifier with source spans, branches, calls, stack joins, initialization; seven IR tests passed on Ubuntu at a855cef (run 52700975708, job 163100037045).
- [x] Verified final formatted IR code at afb6eae on Linux, Windows and macOS (run 52701119083): strict rustfmt, Clippy, 182 tests, examples and optimized builds.
- [!] Local Rust toolchain unavailable; use GitHub-hosted CI.
- [x] Independent IR executor and AST/IR differential tests; verified on all three OS in PR run 52702822455 at 2b9c364.
- [x] Experimental host-native AOT via Rust source and rustc, direct calls and emitted blocks; 375 tests on Linux, Windows and macOS at 29cb096 (PR run 52705061615).
- [ ] Investigate direct LLVM/Cranelift backend, ownership/borrowing and generic data structures.
- [x] Bounded bigint, exact decimal and finite dense matrices; 68 new built-ins, 222 total; all 268 tests and strict CI passed on each OS in PR run 52702822455.
- [x] Conservative IR optimizer, triple-engine conformance; all three OS at 29cb096 (PR run 52705061615).
- [x] MIT LICENSE matching Cargo metadata and 81 more rational/complex/polynomial/numerical functions (303 total); all three OS at 29cb096, including a native executable exercising all 303.
- [ ] Explicit-permission IO and packages.
- [x] Implemented strict local project manifest/lockfile, nested child libraries and CLI doctor/new/lock/source-map; 400 tests passed on Linux/Windows/macOS at ee6a30f (PR 52710142609).
- [x] Explicit move flow and IR Take; 400 tests passed on Linux/Windows/macOS at ee6a30f (PR 52710142609). Full references, borrowing and lifetimes remain.
- [ ] Restricted PHP/Python runtime conformance, target SDKs, developer tools and release engineering.

- [x] 87 scientific functions (390 total), 101 additional tests (501 passed per OS), cross-engine native fixture and scientific documentation; push CI 52713228323 at bdc38de passed Linux, Windows and macOS.

- [x] Explicit generic monomorphization, 21 array intrinsics, bounded output and linked generic libraries; 525 tests passed per OS at 4d9a806 (push CI 52714996674). Nested arrays, map/record and borrowing remain.

- [ ] Verify Phase 2 general ODE/BVP/PDE, web/UI, embedding and work guard tests in strict CI.
- [ ] Expand scientific engine: general nonlinear BVP, DAE, multidimensional PDE, events, symbolic differentiation, higher-order stiff methods and numerical accuracy testing.
- [ ] Native UI toolkit plus WebView platform bridges, layout/rendering, input/events, accessibility, CSS/SCSS integration and multi-asset frontend support; current static HTML/CSS packaging is a foundation only.
- [ ] HTTP server adapters, routing, auth/session, database and transport with capability restrictions, process isolation, fuzzing, memory/time accounting. Never expose unrestricted .inf execution.
- [x] Phase 2 Ubuntu/Windows verification (542 tests per OS, Rustfmt/Clippy, native conformance, release-mode compiler; Ubuntu ODE and CSS UI example) at b59c6c6; macOS and actual Sass compiler still to verify.

- [x] Phase 2 baseline all three platforms (542 tests per OS at b59c6c6, push run 52719706909).
- [ ] Verify trusted local HTTP adapter and additional numerical methods in strict CI (malformed request, real TCP, route policies, shooting/stencil stability, native conformance).
- [ ] Extend host adapters with audited HTTP library/TLS, typed request/response schema, resource capabilities, storage/auth, native events/UI and process isolation before considering public hosting.
- [x] New continuation Ubuntu/Windows verification at 46fa3a8 (551 tests, full registry coverage across two native fixtures, real TCP, numerical tests and strict checks). macOS pending.

- [x] Continuation verification on Linux, Windows and macOS at bf3290e (551 tests per OS, strict CI 52723637547).
- [ ] Verify downloadable host-engine archives in push CI: build release-mode CLI, compare three fixtures across all four engine paths, build static web demo, publish checksummed artifacts.

- [x] Verified host packages in push CI 52725584522 at 1ea69b7: Windows X64, Linux X64 and macOS ARM64, 551 tests per OS, four-path packaged execution matches.
- [ ] Verify complete 425-operation reference and Uzbek guide/error examples in strict CI (two new integration tests; every documented expression).
- [ ] Publish maintainer-requested 0.1.0-alpha.1 prerelease only after merged main passes strict builds and archive validation; verify tag, six assets and prerelease status.

- [x] Installer and uninstaller smoke checks on all three CI hosts (push CI 52746054561). Windows PATH changes excluded in CI.
- [x] Verify Rust preflight, generated Rust check, three bundled libraries, SHA-256 mismatch rejection and expanded numeric limits (558 tests per host in CI 52746054561).
- [ ] Exercise HTTPS against a controlled TLS server and Linux namespace sandbox
  with a supported kernel; add Windows/macOS isolation.
- [ ] Full INFINITE references/borrow lifetimes, transitive remote registry,
  package removal/update and signed installer artifacts remain.

- [ ] Verify debugger commands, editor LSP smoke, recovery, array indexing,
  actual worker computations and trusted native-library/file bridge in
  strict cross-platform CI and package verification.
- [ ] Add scope-aware project LSP, native debugger, full record/class/trait
  types, general typed errors, async runtime, and audited file/OS capabilities.

- [x] Previous developer checkpoint passed strict Windows/Linux/macOS CI and
  independent archive verification (52751967324).
- [ ] Verify nominal classes/records, typed recovery/throw and rooted new file
  creation via cross-platform CI and native differential test.
- [ ] Add interface/trait contracts, instance method syntax, nested records,
  general Result<T,E>, full borrow/lifetimes, async scheduler and audited
  OS capability implementations.

- [x] Previous nominal-type checkpoint passed CI 52755795009 on all three
  systems (579 tests each, archive verification); PR #3 merged into main.
- [ ] Verify explicit package update/remove, locked listing, exact-version
  hash-pinned registry and four new bundled libraries on all three hosts.
- [ ] Service-hosted registry, publisher signatures and remote transitive
  dependency resolution; controlled HTTPS integration test.

- [x] PR #4 merged; strict PR CI all three hosts, Linux/Windows package
  verification and real Linux HTTPS registry integration passed.
- [ ] Verify small-app VM build without rustc, full locked project snapshots,
  monochrome/custom UI, 5 MB guard and explicit Rust app mode on all hosts.
- [ ] Publish first alpha prerelease from exact verified main merge.

- [ ] Verify direct Linux x86-64 ELF generation and successful/error conformance, UI typed rollback and real loopback auth in strict CI.
- [ ] Extend native codegen to PE/COFF, Mach-O and ARM64, richer types/built-ins, register allocation, public ABI and debug information.
- [ ] Extend reactive UI with declarative component/layout tree, full events, custom trusted CSS/SCSS/JS, controlled native toolkit and WebView adapters.

## Cross-platform machine code and declarative UI checkpoint

Authored direct Windows x86-64 PE32+ and Apple Silicon AArch64 Mach-O object emitters; macOS executable linking uses platform SDK/linker, never rustc. Linux ELF retained. Added target selection, portable machine-image checks and host-execution conformance/error tests. Expanded transactional UI with bounded component tree, responsive browser widgets and explicit trusted HTML/CSS/SCSS/JS; optional tkinter/ttk and pywebview adapters use loopback only. See [Direct native and UI reference](docs/lang/DIRECT_UI.md). This checkpoint is experimental: strict CI and actual desktop interaction still need verification. Advanced allocation, wider typed machine-code IR, additional architectures, full native widget/accessibility implementation and production isolation are not represented as complete. Keep release gates unchanged.
