# INFINITE task tracker

## Windows UI correction

- [x] Fix doubled shadow borders and focus painting.
- [x] Add themed native checkbox, select and scrollbar.
- [x] Compare 52 Windows screenshot pairs on the previous candidate.
- [x] Add intrinsic-width inline layout and themed color swatches.
- [x] Add and inspect six-stage installer screenshots on Windows (d37d95f).
- [ ] Verify the new shared launcher screenshot capture and compare the three demos.
- [ ] Verify hosted Windows geometry, control dispatch and installer stages on the latest candidate.
- [x] Implement themed Win32 date/time fields, selectable scroll widget, semantic badges and motion tiles.
- [ ] Exercise the new picker/scroll controls and compare the exact updated gallery.
- [ ] Release 2.1.8 only after exact CI and package verification. Browser calendar grid and platform pixel parity remain incomplete.

## 2.1.7 catalog pass

- [x] Compare the remaining 48 native sample sources with the catalog.
- [x] Exercise independent groups, panel dismissal and tab changes.
- [ ] Validate platform-specific visual differences on physical Windows and macOS displays.

## Shared layout checks

- [x] Check 52 source examples against portable headers and exercise actions in JS.
- [x] Run the new WASM geometry checks at 360, declared and 1200 pixel widths.
- [ ] Compare physical screenshots on supported platforms and measure packed versus raw overlays.

## 2.1.7 desktop validation

- [x] Separate optional source downloads and add offline store regression cases.
- [ ] Refresh the generated portal and verify catalog URLs after deployment.
- [ ] Run platform checks, compare archive sizes and inspect Windows wizard steps at multiple DPI settings.

## Studio and standalone source

- [x] Generate typed config, add source imports and prune the executable call graph.
- [x] Run the compiler and VM in a browser worker and translate simple JavaScript.
- [x] Translate integer functions, for loops and ID-based click handlers.
- [ ] Compare high-DPI controls on physical Windows displays and implement additional DOM and numeric translation.

## Compact native UI and build follow-up

- [x] Retain the AppKit window, inline button layout, palette, text and control updates.
- [x] Reconcile panel geometry and compatible control identity on Win32/GTK.
- [x] Separate slim host and signed macOS payload; avoid duplicate native bundle runtime.
- [x] Pre-link reactive calls, index built-ins, stage-based progress, separate external compiler cancellation confirmation.
- [ ] Exact Windows/Linux/macOS CI, independent package verification and authorized merge (no release).
- [ ] Complete remaining browser-only native component parity and custom cross-platform chrome; hardware telemetry and application recovery.


## Reactive native UI follow-up

- [x] Share palette and metrics with importable INFINITE builders.
- [x] Keep Win32/GTK windows open, preserve compatible controls, skip identical state, prepare IR once.
- [x] Mark Windows desktop executables GUI subsystem, improve calculator and add regressions.
- [ ] Hosted Rust / native smoke and interactive visual QA; AppKit retained window and full native component parity.


## Alpha.2.1.3 release candidate

- [x] Single-file native UI applications, verified IR, no external compiler.
- [x] Native setup/uninstall selection, review and progress; explicit browser fallback.
- [x] Calculator, original Block Shift and typing practice with state/event checks.
- [x] Add Windows and Linux example archives to verified release gate.
- [ ] Exact hosted CI, merge and release publication.
- [ ] Full interactive screenshot parity, fully self-hosted compiler, generalized native graphics, cross-platform builds.


## 2026-12-31 — native UI catalog extension (unreleased)

- [x] Generate pure Rust design tokens; retain CSS and browser gallery.
- [x] Typed form controls, pickers, variants, surfaces and 39 native examples with per-component portal links.
- [x] Validate every catalog sample, native emit and typed events; verify portal downloads.
- [ ] Full native media, animation, timers, tooltips, scrolling, popups, file selection, and advanced custom chrome; interactive visual parity on all OSes.


## Alpha.2.1.2 release gate

- [x] Distinct real editor logos; versioned portal assets and offline GUI setup.
- [x] Eight independently versioned extension improvements, tests, localization and release notes.
- [ ] Exact branch full CI including actual headless editor modes and Windows/Linux/macOS installer transactions.
- [ ] Merge only verified candidate and publish exact version via existing main-release workflow; verify 8 editor tags, installer checksums and Pages.


## UI 1.5 graphical setup and shared application shell

- [x] Refactor portal surfaces and graphical wizard to consume common INFINITE UI CSS.
- [x] Implement language/path, optional editor consent, confirm, progress and finish screens backed by managed install, update, recover and removal.
- [x] Bind control service to loopback, require OS-generated per-launch bearer for state/actions; preserve CLI flags.
- [ ] Verify packaged graphical transactions, GUI browser behavior and cross-platform compile.
- [ ] Merge/deploy only after exact checks; no binary release without approval.

## UI 1.4 component catalog

- [x] Generate 17 dedicated locale-preserving category routes and compatible singular redirects.
- [x] Global search, keyboard navigation and canonical component mappings; retain historical download URLs.
- [x] Add eight interactive animations with replay, pause and reduced-motion support.
- [x] Verify canonical pages, links, manifests and immutable assets offline.
- [x] Hosted Chromium and exact candidate cross-platform checks passed; PR #14 merged and Pages deployed.

## UI 1.3 component kit

- [x] Analog clock and localized calendar; always-visible temporal footer.
- [x] Component gallery: 27 interactive families with HTML/CSS/INFINITE downloads, 10 localized label sets.
- [x] Independent sidebar scroll and resize handle; retain existing theme.
- [x] Preserve upstream Apache/MIT licenses and source attribution.
- [x] Verify exact candidate with hosted Chromium, cross-platform CI and deployed Pages (PR #13).


## UI 1.2 checkpoint (PR #12)
- [x] Implement old-design card/gallery reflow, shared custom scrollbars, SVG controls and licensed brand marks.
- [x] Implement localized temporal UI, field alignment, media controls and three visible/downloadable sample sources.
- [x] Implement sidebar collapse/resize, advanced fields, tabs, status controls and local attachment/voice chat.
- [x] Cover the complete user-requested obsolete/modern tag list with safe alternatives, native examples and searchable inventory.
- [x] Add PHP/Python hosting development status to all ten locale guides.
- [x] Source migration and installer checks passed at e8da747, run 52934184292.
- [x] Hosted Chromium, docs and VSIX passed at fd0a33b (run 52935866518, job 163889763960).
- [x] Follow-up actual media/sidebar/calendar QA passed hosted Chromium at dacdbd1 (run 52936213748, job 163890909893).
- [x] Default local web UI session uses the shared UI 1.2 stylesheet; add Rust HTTP regression.
- [x] Exact latest runtime UI candidate on all platforms and package CI at e355ef9 (run 52936508917).
- [x] Owner approved merge; PR #12 merged and Pages deployed.
- [x] Fix mixed-version browser/CDN caching observed on live Uzbek UI page with content-addressed runtime and downloadable assets; offline regression passes.
- [ ] Verify corrected Pages deployment on live site; Firefox/WebKit remain untested.
- [ ] Await owner authorization for release and live Pages deployment.

## Source-extension migration

- [x] Migrate repository source paths and shared source validation; update editor associations and documentation.
- [ ] Verify exact candidate on CI across supported platforms before merging/releasing.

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

- [ ] Verify follow-up cache maintenance on all hosts, including stale pending cleanup and rejection of non-regular entries/invalid Unicode policy.

## 2026-12-31 — Alpha.2 release and multilingual documentation

PR #6 merged at d1a023182641a8dc79d98e057e5dd952738891ff. Its exact main push 52895296638 passed all three hosted strict jobs and independent package verification, but skipped release because the default GitHub merge message did not equal the required release title. The tree-identical release trigger 59317ccf03fd5faeb8477ae3c26cf64b8cb2f6ac used the exact title Release INFINITE v0.1.0-alpha.2. Push 52896266465 passed Linux, Windows, macOS, verify-packages and release. Public prerelease and tag v0.1.0-alpha.2 verified at that SHA; six installer/checksum assets, no replacement of alpha.1. Existing publication gates remain intact.

Documentation follow-up: one ten-language source (docs/content.json), generated Markdown and static page/ GitHub Pages site, New-to-existing immutable rollover and localized download/checksum links. Full user guides cover setup, syntax/types, native/VM, science, packages, UI/backend, tools and limits. Canonical technical API remains in docs/lang (primarily English); preserve Japanese installer START as the eleventh locale. Alpha.2 published installers still contain the previous start guides; future installer builds include the complete generated localized guide, and additional independent package assertions require these files. Local Node generation, locale/link/rollover negative tests and Python syntax checks passed. Hosted docs/package checks and Pages deployment are required before calling the follow-up published.

## Alpha.2.1

- [x] Author localized installer and duplicate-editor detection, managed update/recovery, extension icon and editor tools.
- [x] Generate ten locales, archive Alpha.2 New, run local documentation and lexical asset tests.
- [x] Pass exact three-host strict Rust, real installation/recovery/upgrade, packaging and independent verification.
- [x] Merge with exact release title, verify new main CI and six published assets.
- [ ] Manually test actual VS Code/Cursor/VSCodium GUI.

## Alpha.2.1.1 candidate

New project build, source packages, separate editor artifacts, selectable location, and verified updater. Local documentation, VSIX, packaging and installer-format checks passed. Hosted strict Rust, native widgets, installer and independent verification are required before release. No real signing credentials, full unboxed optimizer or audited multi-tenant sandbox are claimed.

## Developer portal

- [x] Create multipage ten-language portal, localized release notes, roadmap, feature comparison, library catalog, and accessible navigation.
- [x] Publish shared CSS and JSON sources, component gallery, safe legacy compatibility styles, and actual INFINITE web-build demo.
- [x] Pass local generator, link, library inventory, asset parity, and history transition tests.
- [ ] Verify hosted browser, native web-build and strict CI, then verify deployed Pages.

- [x] Restore original portal palette and identity, improve component states and card spacing.
- [x] Add real progressive controls, locally interactive gallery, source downloads and exact CSS emitter.
- [x] Verify generated 181 pages and all sample sources offline.
- [x] Verified original UI 1.1 baseline: Chromium, cross-host INFINITE emitter/build and packages (#179/#180/#181); Pages #5 published.

## NEXT AI — owner’s pending 2026-12-31 tasks

Detailed requirements and acceptance: [NEXT_AI_HANDOFF.md](NEXT_AI_HANDOFF.md).

- [ ] Home route cards: correct excessive row height/centring from screenshot 1.
- [ ] True custom vertical/horizontal scrollbars throughout portal and shared UI.
- [ ] Licensed local brand SVGs and real accessible icons replacing glyph controls.
- [ ] Localized backend roadmap/status: PHP and Python ordinary-hosting targets are in development, not implemented.
- [ ] Locale-correct month names, polished calendar/time controls and calendar/clock icons.
- [ ] Align Fieldset and File heights/label rhythm and improve file control UI.
- [ ] Polish actual audio/video players and provide visible copyable HTML examples.
- [ ] Resizable/collapsible navigation sidebar, keyboard/RTL/mobile support.
- [ ] Max two responsive gallery cards per row, fix cramped code headings (screenshot 2), add real UI elements and polished textbox/chat composer with attachment, microphone, send icons.
- [ ] Support real `.infy` and `.infinite` source files across toolchain, project/packages, docs and editor integrations; reject legacy `.inf` source input unless explicitly removed.
- [ ] Verify all new behavior in real browser and strict multi-platform CI; merge only after checks pass; no new release without owner approval.

## Native UI compiler continuation — 2026-12-31

- [x] Implement Rust AOT native executable with embedded validated configuration, view, handler dispatch and shared declarative model.
- [x] Preserve browser UI, source extension compatibility and bounded small-app policy; auto-select native config when no HTML is present.
- [x] Derive native theme from shared CSS tokens; publish native example, Rust theme source, support matrix and docs.
- [x] Implement bounded Windows custom caption, colors, height, minimize/maximize/restore/close and scroll-independent titlebar.
- [x] Add typed direct buttons, captions/callouts and real AOT build/dispatch tests.
- [ ] Verify exact hosted Windows/Linux/macOS CI and visually and interactively test titlebar drag, controls, scroll, maximization, focus and DPI.
- [ ] Extend native component coverage to full form controls, menus, navigation, tables, calendar, carousel, dialogs, media and animation; preserve explicit support matrix rather than claiming browser parity.
- [ ] Continuous native resizing, persistent window across events, arbitrary safe custom titlebar child layout and accessibility audits.

## Alpha.2.1.3 completion gate

- [x] Implement single-window setup/uninstall, complete-field review, progress stages and native timer smoke.
- [x] Add global search and editor command improvements.
- [ ] Verify exact Windows/Linux/macOS CI, independent packages, and publication of eight editor packages and toolchain.

## Alpha 2.1.4 setup/uninstall
- [x] Make Windows setup and uninstall GUI-subsystem executables without creating child consoles; preserve CLI streams.
- [x] Reposition all child HWNDs on scroll and use clipped buffered background painting; add HWND geometry regression smoke.
- [x] Verify PE32+ GUI subsystem during packaging and independent release verification.
- [ ] Hosted Windows setup/uninstall, Linux and Apple Silicon tests and independent package checks; no release until exact candidate passes.

- [x] Add stale-uninstaller replacement, exact binary equality and localized current-version regression to packaging (hosted execution pending).

## UI conversion

- [x] Separate native output from HTML/JSON and test independent switches.
- [x] Build one paged review application and verify layout rectangles.
- [ ] Compare each native example against its web card before versioned approval.
- [ ] Implement missing web-only controls and design shared-host isolation.
- [x] Capture the 41 native samples and 52 web cards and inspect the initial GTK comparison.
- [ ] Investigate GTK Apply/Close placement, icon support and alignment with web spacing. Verify Windows and macOS captures separately.

## Studio 0.2.0

- [x] Compare initial preview trees with the actual CLI for every native example.
- [x] Check multi-field retention, typed callbacks and input size limits.
- [ ] Extend native coverage for the eleven browser-only entries and compare
  native Windows and macOS visuals before asserting cross-platform parity.

## Alpha 2.1.5
- [x] Provide native views for the remaining eleven entries and compare all
  52 initial trees with Studio.
- [ ] Compare real Windows and macOS screenshots, extend accessible hover
  hints on Windows and evaluate general media decoding separately.

## Following alpha 2.1.6

- Add seekable in-process audio and video decoders and playback error UI.
- Extend stroke-only SVG to paint and transforms, typeset stacked MathML,
  and compare Windows and macOS captures at matched DPI.
- Close remaining catalog gaps including radio groups, indeterminate state,
  multiple selection, native overlays and exact slider interaction.

- [ ] UI Lab: require exact Windows build, native widget smoke and canonical
  event/tree QA across all 52 component groups before release publication.
  Source: `examples/uilab`; generator and verifier: `tools/uilab.py`.
