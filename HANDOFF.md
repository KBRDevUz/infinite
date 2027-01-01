# INFINITE — continuation handoff (2026-12-30)

## Compact UI host continuation

The owner explicitly authorizes merge only after exact hosted tests and independent package verification; do not publish a release or a release-trigger commit. Inspect latest PR #17 head. Build all binaries for local development (`cargo build --bins`), including inf-app-host. The new Mac host uses a fixed integrity-checked slot and local ad-hoc signing, not notarization. Watchdog asks about the external compiler only; no inference of temperature or proof of application freeze.


## Current alpha.2.1.3 candidate

See STATUS.md, TASKS.md, docs/lang/BUILD.md and examples/desktop/. Native apps embed verified IR with the precompiled runtime. Default build does not invoke Rust, but the implementation is not self-hosted. Verify exact hosted CI, then use the owner-authorized release commit; never replace previous tags.


## 2026-12-31 — native UI catalog extension (unreleased)

See the native catalog and docs/lang/NATIVE_UI.md. The stylesheet is preserved; AOT embeds Rust constants. 39 independent sample directories have source and config; all 50 catalog entries have support records. Continue with interactive platform testing, missing components, and parity. This is a PR candidate, not a release.


## Source migration continuation

Owner requires `.infy` and `.infinite` only. Use the new candidate branch, inspect CI, and resolve failures. No release without explicit permission. Website UI work remains in NEXT_AI_HANDOFF.md.

> **LATEST NEXT-AI TASKS (2026-12-31):** Read [NEXT_AI_HANDOFF.md](NEXT_AI_HANDOFF.md) first. It records the owner’s new screenshot bugs, scrollbar/icon/sidebar/forms/media/chat requirements, PHP/Python hosting work-in-progress messaging, and real `.infy` / `.infinite` source-extension support. All are pending. Previous verified baseline is PR #11 / main 60de7bf; do not restore the blue design or make an unapproved release.

Repository: https://github.com/KBRDevUz/infinite
Maintainer requested a real alpha release, a canonical docs/lang/ hierarchy,
and the small-app builder described here. Current Cargo version is
0.1.0-alpha.1; the v0.1.0-alpha.1 tag was absent when checked. Do not label
this stable, or claim release completion until the actual release exists.

## Where work reached

- PR #3 merged into main at 2839e321ff8fa2955457ffbeab6f246bb07453f4.
  Code head 92f7758c6bda9aa018620f4c4cb5d03e2da2930b passed strict push
  52755795009 on Linux, Windows and macOS: 579 tests per host, independent
  archive checks and native execution.
- PR #4 merged into main at c894ed018ce3666a4720af080f7eb47e7c530e19.
  Head 4999c025773f06f174bcbd65271268e146e5a4e0 passed PR 52758855341
  on Linux, Windows and macOS. Push 52758806801 passed Linux and Windows
  (583 tests per host), packaging, and a real Linux TLS registry test.
  Its macOS packaging runner was cancelled; do not count it as passing.
- The new build and documentation work started at that main merge.
  Feature branch: feat/infinite-app-build-docs-release-alpha2 (branch label
  only; actual prerelease version remains alpha.1).
  Initial code commit: 879a98a2d686c25d529070cd963e47fe927e7760.
  Initial push CI: https://github.com/KBRDevUz/infinite/actions/runs/52764902428
  (pending at recording). Query the current branch/PR head and latest CI,
  not just this checkpoint, before further work. Local Rust toolchain absent.
- Canonical docs now live at docs/lang/README.md and individual *.md files.
  Old docs/*.md paths link to the canonical documents. Root README, engineering
  docs, generated reference tool, test includes and release verifier updated.
- First prerelease must pass the exact main-commit release workflow; the
  publishing script already refuses stale commits, existing tags and incomplete
  assets. Do not bypass it merely to publish.

## Implemented language/toolchain

- Lexer, parser, checker, typed AST, checked and verified IR, optimized VM
  and host-native Rust AOT backend; explicit move-flow and generic specialization.
- 405 fixed builtins + 21 generic array operations = 426 named operations;
  seven optional source packages (mathx, statsx, textx, geomx, unitsx,
  decimalx, vectorx) with 28 exports. Numeric bounds: bigint 16384 decimal
  digits; decimal scale 4096; matrices 128x128; floats vector 4096.
- Flat nominal record/class fields, static explicit-receiver methods,
  mutable value rebinding and array index assignment, try/catch/throw.
- Debugger with raw IR frames, stdio LSP, source VS Code extension, bounded
  parallel matrix operations and independent host-export invocations.
- Strict manifests, lockfiles, pinned HTTPS catalog/leaf packages, installed
  listing, update/remove preserving previous files and graph validation.
- Explicit trusted file and unary scalar C ABI bridge; restricted loopback
  HTTP adapter and opt-in fail-closed Linux namespace wrapper.
- Setup/uninstall for Windows and Unix. Distribution contains only the
  unified runtime installer payload and sources, not built smoke examples.

## Newly authored small-app build

Files: src/app_build.rs, src/main.rs, src/project.rs, tests/app_build.rs,
tools/package_engines.py, tools/verify_release.py, docs/lang/BUILD.md.
The default selected .infapp engine is a real optimized VM bundle, not
native compilation; it copies the installed host runtime (implemented in
Rust today). No rustc needed for VM per-app build or launch. Explicit Rust
mode creates a host-native binary in the bundle; legacy standalone AOT
continues working.

    inf build main.infy -o hello.infapp
    inf build my_project -o app.infapp --engine auto
    inf build my_project -o app.infapp --engine infinite
    inf build my_project -o app-rust.infapp --engine rust
    inf app-run app.infapp --no-open

A project snapshots declared exact source/manifest/lock bytes, not .env or
arbitrary data. Aggregate input limit 5,000,000 bytes plus existing per-file,
parser, graph and runtime limits. Auto UI preserves trusted ui/index.html
and supported assets, otherwise produces monochrome browser output.
--ui monochrome forces it; --ui none provides terminal output. The launcher
runs logic and updates escaped ui/infinite-result.html; custom UI may link
to it. No live JS-to-VM bridge or native widgets. --kind game or large
is refused and recommends a dedicated Rust workflow. No reliable automatic
classification of arbitrary game code; no silent fallback of invalid source.
Input bounds do not constitute a security sandbox.

## Current validation and exact release procedure

1. Read AGENTS.md, GOAL.md, STATUS.md, ROADMAP.md, TASKS.md, DECISIONS.md,
   docs/lang/LANGUAGE.md, docs/lang/BUILD.md, and this handoff.
2. Inspect branch and strict CI. Fix rustfmt/Clippy/compiler/test errors
   before publication. Run cargo fmt --all -- --check, cargo clippy --locked
   --all-targets -- -D warnings, cargo test --locked --all-targets,
   cargo run -- run examples/hello.infy. If Rust missing, use actual GitHub
   Actions logs. Python generator/reference check and syntax locally passed.
3. Verify new app test coverage: no rustc, locked project source snapshot,
   custom and monochrome UI, rejected high-size/game policies, explicit
   native mode; packaged CLI app smoke on each OS. Confirm all three hosts
   and independent archive verification. Check docs generated reference via
   python tools/generate_reference.py --check.
4. The maintainer explicitly requested merge and release. Merge checked
   build PR into main with exact first commit-message line:
   Release INFINITE v0.1.0-alpha.1
   Do not put a different version in tag or Cargo.toml/Cargo.lock. The main
   workflow reruns strict checks, packages and verifies exact-commit artifacts
   before its contents-write job publishes the prerelease and six assets.
5. Verify published tag SHA, asset names/checksums and prerelease status.
   If cancelled runner, rerun failed jobs where authorized; if draft exists,
   inspect it before publishing. Never claim success from a pending CI.
   See docs/lang/RELEASE.md.

## Remaining work (priority)

1. Independent native compiler/backend (Rust AOT remains temporary):
   design portable codegen/ABI, independent VM payload format and verifier;
   implement conformance tests before removing Rust. First keep current
   Rust implementation working; do not promise self-hosting prematurely.
2. Full references, borrow checker and lifetime validation; defining
   ownership/aliasing/escape rules with positive/negative tests.
3. Async/await, bounded executor/task cancellation, channels and structured
   concurrency. Current parallel work is limited to independent operations.
4. Instance method syntax, interfaces/traits, inheritance policy, nested
   records/collections, first-class Result<T,E> and pattern matching.
5. Production capability-based sandbox on Linux/Windows/macOS; resource and
   process isolation, actual host kernel/namespace tests, separate public
   service security review. No public unrestricted execution.
6. Scope-aware project LSP, IntelliSense, debugger step-out/evaluate,
   formatter, profiling, native symbols; VS Code GUI integration testing.
7. Hosted package registry, transitive pinned dependencies, SemVer policy,
   signed package/installer metadata and safe update/removal recovery.
8. General native UI toolkit, responsive application layout, events,
   input and accessibility; avoid pretending static browser output is a
   full application framework. Consider controlled WebView bridge.
9. Additional file/OS APIs and safe FFI types/pointers only after ABI design;
   retain explicit capabilities and do not invoke untrusted libraries.
10. Broader scientific algorithms, accuracy verification, benchmarking,
    direct target SDKs/mobile/WASM, compatibility/version migration tests.
    Large apps and games remain outside the small-app builder.

## Non-negotiable acceptance criteria

Actual code, exact commit and test evidence; no fictitious progress or
benchmarks. Preserve previous workflows and user's source files. No stable
1.0 before stabilization. Record changes in STATUS/TASKS/CHANGELOG/DECISIONS,
maintain canonical docs/lang, and always leave an accurate handoff.

## Follow-on feature branch (not part of PR #5 release)

Direct scalar Linux x86-64 backend and transactional local UI session authored; see docs/lang/DIRECT_UI.md. Strict CI needed; local Rust toolchain unavailable. Keep PR #5's exact-release merge and publication prerequisites unchanged. Do not merge this follow-on work before its own strict checks. Next native target work: expand independent code generation beyond scalar, add PE/Mach-O and register allocator/ABI. Next UI: declarative component tree, trusted custom assets and native WebView platform adapters.

## Cross-platform machine code and declarative UI checkpoint

Authored direct Windows x86-64 PE32+ and Apple Silicon AArch64 Mach-O object emitters; macOS executable linking uses platform SDK/linker, never rustc. Linux ELF retained. Added target selection, portable machine-image checks and host-execution conformance/error tests. Expanded transactional UI with bounded component tree, responsive browser widgets and explicit trusted HTML/CSS/SCSS/JS; optional tkinter/ttk and pywebview adapters use loopback only. See [Direct native and UI reference](docs/lang/DIRECT_UI.md). This checkpoint is experimental: strict CI and actual desktop interaction still need verification. Advanced allocation, wider typed machine-code IR, additional architectures, full native widget/accessibility implementation and production isolation are not represented as complete. Keep release gates unchanged.

## Native runtime-assisted AOT and Python-independent desktop candidate

The previous 28f6cea35dd7cde25eb0be755105561e1807a31a checkpoint passed exact PR workflow 52778283881 on Linux x64, Windows x64 and macOS ARM64: 597 tests per host, zero failures, strict fmt/Clippy and release builds. The main alpha.1 release commit is 69a400ba79ef5a8ec3b973e4464f476cbaa056f9; publication is still gated on its cancelled/retried macOS archive job. Never overwrite or skip that release.

Candidate alpha.2 adds `inf build-native`: host-specific runtime-assisted AOT emits actual x86-64/AArch64 machine blocks from optimized verified concrete IR into fixed RX slots of the precompiled runtime image. A bounded serialized IR data slot is read-only; launch decodes and independently verifies the IR and canonical code bytes before entry. The block callback uses the checked value ABI for all language concrete types and builtins, including strings, floats, vectors, bigint/decimal/rational/complex/matrix, arrays and nominal records, call frames and recovery. No runtime Rust compiler, assembler, guest source or VM dispatch loop. The value operations and per-instruction semantics are intentionally shared with the VM; this is not fully unboxed native code for every operation or a public ABI. macOS uses its platform ad-hoc signing tool after patching the host executable. Bare scalar `build-direct` and legacy Rust AOT/VM remain unchanged.

`inf ui-native` consumes the same validated declarative model directly, using system GTK3, Win32 or AppKit controls without Python, HTTP or scripting. Responsive width-dependent layout, native text/input/button/progress controls, typed dispatch/rollback, bounded scrollable form and explicit smoke/describe commands. Browser assets, CSS/SCSS and prior optional WebView adapter remain available; native system toolkits/display are required, and platform accessibility and interactive WebView testing remain incomplete. Safety/resource limits retained. New cross-engine all-types conformance, malformed IR, native UI layout/rollback and real host-widget creation smoke tests are authored. New package verification requires native image and native UI smoke reports. Strict CI for this candidate is pending. Do not claim publication or unlimited resource guarantees.

## Alpha.2 installer and terminal checkpoint (2026-12-30)

Alpha.1 publication verified at main 69a400ba79ef5a8ec3b973e4464f476cbaa056f9; run 52776515049, three hosted builds and independent verify passed, official prerelease with six assets. PR #6 retargeted to main. Existing release/tag unchanged.

New candidate: native Rust installer runtime with bounded, path-validated records and PE/ELF self-contained executables; macOS .command decodes a separate native runtime and payload to preserve Mach-O signing. Windows fixed C:\infinite, installed uninstall.exe; both Unix hosts per-user infinite folder. Fresh installation only, no overwrite, explicit manifest-based removal; Windows worker from user temp, no automatic elevation. PATH registration best effort. Installer selects one of 11 localized start guides; English full canonical reference, Uzbek previous guide; other documentation translations and full installer localization are partial. Detect compatible VS Code-family command lines and offer offline bundled VSIX with affirmative consent; actual external GUI/editor install not yet verified. Native setup, uninstall, and shell require no Python or rustc; optional old Python LSP remains.

Persistent inf shell keeps running after command errors; explicit exit, cd and quoted paths. Five new tested-by-CI leaf libraries colorx/integerx/interpx/physicsx/probx (12 total). Helpers for project checks/native build/engine comparison; no artificial MB padding. New package pipeline tests two selected locales, existing-root refusal, user-file preservation, shell recovery and cross-engine new libraries. Independent verifier requires complete file digests and six installer/checksum assets. Local Python format tests (2) and syntax checks passed; local Rust toolchain unavailable. Exact candidate strict CI, real host install/uninstall and independent verification pending. Do not merge or publish before those gates pass. Native installer currently console-based and unsigned; macOS .command may require executable permission, not a notarized .pkg.

Installer follow-up adds a detached Windows removal worker with a temporary progress log and collision-resistant temp name, native editor executable discovery, actual fake-editor consent/decline smoke on every installer, negative probability tests on AST/VM/optimized/native, and Unix PATH-link removal checks. These checks must pass on the exact release candidate; actual VS Code GUI installation remains unverified.

## Alpha.2 large developer-state checkpoint (2026-12-30)

Previous exact 1210416fa56400f0587c209a349f6762a3ff30a6 push 52789671631 passed Windows/Linux/macOS with 605 Rust tests per host and real host installers, independent verify 163402031868 passed. PR 52789683728 Linux/Windows passed, macOS cancelled before execution. Owner requested a substantially larger alpha.2 before publication, so old head must not merge; main and alpha.1 release remain unchanged.

New implementation: private per-user state root with cache/ and crashdumps/ initialized by setup, kept after uninstall. Hash-pinned content-addressed cache integrated into HTTPS registry/manifest/source downloads, online/offline/refresh/off policies, hit validation, bounded count/size/retention, exclusive publication, corrupt repair, explicit import/verify/prune/clear. No trusted executable or IR cache; no symlink/reparse cleanup or unpinned network fallback offline. Local Rust panic redacted text reports, abnormal child exit reporting, explicit opt-in Windows MiniDumpNormal snapshots (sensitive, no telemetry), bounded pruning, CLI show/list/status. Linux/macOS native core dumps not automated and unhandled unsupervised faults may not record. Process-isolated shell, bounded UTF-8 command lines, pwd, supervise, actual optimizer inspect and AST/IR/optimized/native verify. Native UI adapts deeply nested action controls and wraps status/labels; rejects control chars in event labels. Eight new leaf math/motion/metric libraries bring total to 20: anglesx, combinx, motionx, rangesx, seriesx, scalex, metricx, vec2x. New project verify and diagnostics helper scripts and EN/UZ/RU state docs. Other locale start guides remain as before.

Acceptance: strict Rust fmt/Clippy/test on exact three-host PR and push, native image/widget, installer/locale/editor, actual state directory/retention, Windows minidump and offline cache smoke, real HTTPS with server shut down and invalid cache rejection, complete package hashes. Python syntax and shell syntax checked locally; Rust toolchain unavailable locally, so all authored Rust tests and exact installer smoke need hosted verification. No fake completion or stable/native-full-ABI/GUI-toolkit claims. Preserve explicit user merge/release gates.

Cache maintenance rejects recognized non-regular entries during verification; abandoned, recognized pending publication files older than 24 hours are pruned, while recent writers and unrelated files are preserved. Invalid Unicode cache-mode values fail closed.

## 2026-12-31 — Alpha.2 release and multilingual documentation

PR #6 merged at d1a023182641a8dc79d98e057e5dd952738891ff. Its exact main push 52895296638 passed all three hosted strict jobs and independent package verification, but skipped release because the default GitHub merge message did not equal the required release title. The tree-identical release trigger 59317ccf03fd5faeb8477ae3c26cf64b8cb2f6ac used the exact title Release INFINITE v0.1.0-alpha.2. Push 52896266465 passed Linux, Windows, macOS, verify-packages and release. Public prerelease and tag v0.1.0-alpha.2 verified at that SHA; six installer/checksum assets, no replacement of alpha.1. Existing publication gates remain intact.

Documentation follow-up: one ten-language source (docs/content.json), generated Markdown and static page/ GitHub Pages site, New-to-existing immutable rollover and localized download/checksum links. Full user guides cover setup, syntax/types, native/VM, science, packages, UI/backend, tools and limits. Canonical technical API remains in docs/lang (primarily English); preserve Japanese installer START as the eleventh locale. Alpha.2 published installers still contain the previous start guides; future installer builds include the complete generated localized guide, and additional independent package assertions require these files. Local Node generation, locale/link/rollover negative tests and Python syntax checks passed. Hosted docs/package checks and Pages deployment are required before calling the follow-up published.

## Alpha.2.1 release handoff

Published v0.1.0-alpha.2.1 at 0aff1b52581db045e192c7dbeb378a05c3dc9877 on 2026-12-31 at 09:33 Asia/Tashkent. Exact branch push 52900866344 and PR 52900870824 passed all three strict hosts plus documentation; push independent verify-packages passed. Exact main push 52901497788 passed all three host jobs, documentation, verify-packages and release. Public prerelease and tag verified; six uploaded assets (3 installers and 3 SHA-256 files). 626 Rust tests on each host at branch head. The actual editor GUI remains manually unverified. Pages build succeeded but deploy failed because repository Pages is disabled; enable GitHub Actions in Settings > Pages.

Do not overwrite this tag/assets. Next: manually test actual VS Code/Cursor/VSCodium GUI; enable GitHub Pages through repository settings. This is an experimental prerelease, not a stability or 20x-speed claim.

## Alpha.2.1.1 candidate

New project build, source packages, separate editor artifacts, selectable location, and verified updater. Local documentation, VSIX, packaging and installer-format checks passed. Hosted strict Rust, native widgets, installer and independent verification are required before release. No real signing credentials, full unboxed optimizer or audited multi-tenant sandbox are claimed.

## Portal checkpoint

Source: tools/portal*.mjs, page/style.css, page/assets/appearance.js and portal.js, uilibs/. Run node tools/docs-site.mjs, node tools/test_docs_site.mjs, then serve page/. The Pages workflow builds all 181 pages before uploading. Hosted Chromium and cross-host web-build tests must pass; do not label an external release or native widget styling as finished by the website update.

### Portal UI 1.1 handoff

Run `node tools/docs-site.mjs`, `node tools/docs-site.mjs --check`, `node tools/test_docs_site.mjs`; then run Chromium QA (pinned Playwright on Ubuntu 24.04) and Rust matrix. Shared CSS/JS, source emitters and gallery samples are generated from uilibs and tools/portal-ui-samples.mjs. Keep old palette, ten routes/languages and release history intact; no toolchain release for this web-only change.

## Native Rust UI checkpoint (2026-12-31)

See STATUS/TASKS and docs/lang/NATIVE_UI.md. User requested shared web/native style, custom Windows chrome and real Rust builds for .infy/.infinite. Candidate implements the native subset with real AOT, not a CSS-to-HTML browser wrapper. Prior release workflow failed publishing independent editor artifacts, unrelated to native UI; no version or release change requested. Next: complete hosted CI and interactive Windows titlebar checks, expand widget coverage without false CSS parity claims.

## Alpha.2.1.3 setup continuation

Use PR #17, retain release version 0.1.0-alpha.2.1.3; no force overwrite of existing tags. Do not merge or publish unless hosted exact-candidate tests and package verification are green. The user now explicitly authorized this prerelease.

## Alpha 2.1.4 candidate
Rebuild the catalog and desktop example archives (including Apple Silicon), preserve previous release assets, and require all exact-head push and PR checks before merging. Release only the version-matched main commit. Website uses measured independent card heights; tree and workflow are full web patterns with partial native examples.

Alpha 2.1.4 follow-up: previous exact PR #18 build 6d5bbdd passed push and PR checks; user requested setup/uninstall changes BEFORE release. Old automatic publication monitor paused. Require a fresh exact candidate and version-matched main release after all checks.

The continuation adds stale managed uninstall replacement and current-version/title checks to package QA. Local Python and documentation validation passed; hosted exact-head CI remains required.
