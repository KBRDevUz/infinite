# INFINITE development status

## Windows UI correction candidate (2.1.8)

The c21f8e5 baseline passed all three host CI jobs, package verification, documentation and both galleries. The follow-up implements semantic badges, themed Win32 date/time part selection, a selectable text widget with custom scroll track, and motion tile rendering. Check exact new CI before release; the parts picker is not a browser calendar grid and OS font/rendering differences remain.

Removed duplicate surface outlines, replaced the system select field, checkbox and outer scrollbar with themed Win32 drawing, and removed demo-only palette overrides. The previous candidate e8c5c1d passed both hosted 52-sample capture jobs. Individual review exposed width differences, a stock color button, and remaining OS date/time and inner-scrollbar chrome. Added shared inline wrapping and a themed Windows color swatch. Added a debug-only screenshot handshake for the six real installer transitions; smoke mode does not write installation files. The Windows installer smoke/gallery at d37d95f (run 53263064652) captured selection, review, back, confirm, progress and finish; the reviewed images show themed select and checkbox controls and unclipped confirmation. Added shared-launcher screenshot coverage. Recheck the latest revision before acceptance.

## 2.1.7 release candidate

The remaining 48 samples have explicit kit metrics. Source and action checks cover 52 samples, with native geometry and GTK captures tested separately in CI. Browser overlays, media, fonts and OS controls still have platform differences.


## 2.1.7 Studio and native layout review

All 52 source examples passed the JS preview and portable-source checks.
WASM layout at 360, configured and 1200 px and GTK gallery checks passed
on db3e063. The first capture review prompted table, segmented control,
badge, chip and keyboard sample corrections. The Linux demo launcher measured
1,348,562 bytes compared to 3,997,540 for three separate binaries in CI 53235275061.
Exact native/web visual equivalence is not claimed.

## 2.1.7 source review

The detached library catalog has 58 packages, 22 standard extensions and uilibx.

## Studio VM and native styles (0.1.0-alpha.2.1.7)

Hosted gates cover the isolated compiler, interactive calculator, import linking and native adapters. Desktop pixel parity and unrestricted browser access to OS services are outside these checks.

## Compact native UI and build follow-up (candidate)

Retained AppKit, compact desktop host, checked macOS standalone image, geometry reconciliation, built-in/call indexes, stage progress and explicit external-compiler cancellation are implemented. Exact hosted test and packaging gates must pass before merge. No release authorized. Full CSS/HTML/browser-only parity, hardware thermal telemetry, independent application hang recovery and custom GTK/AppKit chrome remain incomplete.


## Reactive native UI follow-up (alpha.2.1.3 candidate)

Win32/GTK retained-window rendering, incremental browser updates, GUI PE subsystem, prepared IR, INFINITE native kit and calculator fixes implemented. Portal generation and static validation pass; hosted Rust and interaction checks are required. AppKit still uses its previous modal adapter, native controls are not pixel-identical to CSS, and no release is published by this maintenance change.


## Alpha.2.1.3 — standalone INFINITE desktop and native installer

Default native UI builds on Windows/Linux no longer launch rustc or Cargo. A single checked IR application image embeds the precompiled runtime and native widgets. Three INFINITE demo programs and native setup/uninstall are included. Linux automated headless event assertions and actual GTK widget creation passed; native visual and Windows real interactive transactions remain unverified locally. Exact hosted CI and release publication are still required. The compiler/runtime implementation is still Rust; no self-hosting claim.


## 2026-12-31 — native UI catalog extension (unreleased)

Pure Rust token conversion (all shared color, radius, spacing; no web CSS in the AOT runtime), expanded typed widgets, native catalog 39/50 examples and explicit partial/web-only support for all entries. Native catalog tests, exact token verification, Linux and Windows target compilation, and 351 portal page checks passed locally. Full host visual parity, Mac runtime, CI, merge and deployment are pending.


## Alpha.2.1.2 editor and graphical setup release candidate

UI 1.5 PR #15 was merged at 41b317f28ad9e9aa80444241e15a4b15318c8310; CI 52948581704 passed, and Pages run 52949313730 succeeded. The release candidate now adds eight local brand assets with provenance, independent VSIX 0.2.4/editor 0.1.2 packages, lexical references/folding, explicit editor CLI integration, actual hosted editor-mode checks and graphical asset smoke tests. Local Node/package/docs tests pass; exact hosted tests and publication remain required.


## 2026-12-31 — graphical installer and shared application shell candidate

UI 1.4 PR #14 merged as 679186165d69760dc1ae6e071b8693fb40b87ef1, exact CI 52945241522 passed including Chromium, three OS packages and verification; Pages run 52945995998 succeeded. UI 1.5 candidate uses common appbar, navigation, action and card primitives throughout the portal and graphical setup. Setup/uninstall default launch a bundled offline local UI backed by the existing managed transaction functions; Windows app-mode Edge when available, browser fallback elsewhere. Explicit command-line automation remains. Graphical endpoint/package QA and native compilation pending; no new binary release.

## 2026-12-31 — UI 1.4 catalog candidate

17 dedicated category routes in each of ten locales; 351 canonical portal pages, global keyboard-searchable component index, stable compatibility redirects, canonical non-duplicated gallery samples, eight replayable/pauseable CSS animations and reduced-motion support. Original palette and standalone source downloads preserved. Local static and content-addressed asset verification passed; hosted Chromium and exact candidate CI pending. No binary release.

UI 1.3 PR #13 merged as 906cdc15589cb355e6ffec89cff04e145828148f; push run 52942177875 passed, Pages run 52942780666 deployed and the live catalog was verified.

## 2026-12-31 — UI 1.3 component kit candidate

- 27 interactive component families, top-layer temporal dialog, 24-hour clock, explicit ten-locale month and weekday data, sidebar geometry, accessible menus and five loaders. Existing palette, HTML/CSS/INFINITE downloads and authenticated local web CSS preserved. Static documentation verification passed for the initial implementation; hosted Chromium and exact candidate CI required before merge. No toolchain release.


## 2026-12-31 — UI 1.2 merged and Pages cache correction

The owner authorized merging PR #12. Exact head e355ef9d25f0e37ac29f8528bae00a2b5ce2dada passed all platform and independent package checks in run 52936508917; merged as 9eadd9fa547dc065dcc24947e1c7ad9d5bb25506. Pages run 52938123082 built and deployed successfully. Live browser then observed mixed revisions: new HTML with previous CSS and JS cached at stable URLs, three grid columns, 77px horizontal overflow and unenhanced chat icons. Fix: all runtime and downloadable UI assets are copied to a deterministic SHA-256 content-addressed revision directory and all generated pages reference it; old canonical downloads remain compatible. Local generator and all 181 route checks passed, including explicit changed-CSS revision regression. Follow-up Pages deployment and live verification required. New binary release not authorized.

## 2026-12-31 — UI 1.2 and source migration, PR #12 (unreleased)

- Source migration and strict LSP alias acceptance verified by push CI 52934184292 at e8da7477a184bfde575f999958fe0681991af76b (docs, Chromium, Rust and installer/package verification on Linux, Windows and macOS).
- UI 1.2 candidate implements the handoff checklist: balanced two-column cards, shared scrollbars, local licensed brand SVGs, localized calendar, file and form controls, icon-based media, HTML/CSS/INFINITE examples, persistent resizable sidebar, local chat/voice/file samples and searchable legacy/modern element catalog.
- Local docs generator and comprehensive docs/portal static test pass: 357 generated files, 181 localized pages, ten locales, 28 actual libraries, alias sample coverage and release history.
- Hosted Chromium / docs / VSIX job 163889763960 (run 52935866518 at fd0a33bf12591edf6bb8a96695054f979790ec74) passed. It exercised the actual palette, forms, calendar, media, sidebar, compatibility inventory, HTML copy, local chat recording/attachment, RTL and responsive layouts. Follow-up hosted Chromium and documentation job 163890909893 (run 52936213748, dacdbd1565c3717348fd3e7677cc5aaf842a1c71) also passed all ten locale month checks, actual sidebar widths, real media rate/volume/fullscreen, scrollbars, safe historical HTML, local recording and four responsive widths. The local authenticated web session now embeds the same UI stylesheet rather than a separate palette; Rust HTTP regression verifies the exact CSS prefix and no CSP weakening. Exact latest candidate and package CI still required; local Chromium executable is unavailable. PHP/Python hosting adapters remain planned. No release or main deployment yet.

## 2026-12-31 — Unreleased source migration candidate

Source extensions are `.infy` and `.infinite`; old `.inf` is rejected. Candidate 0.1.0-alpha.2.1.2; published 2.1.1 is unchanged. CI verification required before merge or release.

Date: 2026-12-30. Experimental 0.1.0-alpha.1 candidate; no stable release.

## Verified

- Baseline PR CI 52699663706 passed at 0b7c18c.
- Typed frontend and 154 standard-library functions: commit 835ff42299be6f61f73a6bdeb37d888ba260c16c, push CI 52700771536: Linux, Windows and macOS all passed strict rustfmt, Clippy, 175 tests, examples and optimized build.
- Typed IR lowered and verified at a855cefbdfd389537cf5a445ae9c4dae50039e7a: Linux job 163100037045 (run 52700975708) passed 182 tests (7 IR, 20 language/CLI, 155 library), Clippy, example/IR output and optimized build. Final formatted code commit afb6eae49ece3bec917191d729fdc1fab7fd7af3: push run 52701119083 passed all three OS jobs (Linux 163100499260, Windows 163100499374, macOS 163100498898). Strict rustfmt, Clippy, 182 tests, run/check/IR examples and optimized builds passed. This evidence applies to that exact code commit; subsequent documentation-only changes do not change the tested implementation.

## Current capabilities

Modular frontend, static type checking (does not evaluate), typed functions/control flow, finite binary64 floats and float vectors, checked integers, 390 tested fixed-signature built-ins in twenty-two namespaces, 21 typed generic collection intrinsics, explicit generic functions and flat homogeneous arrays, source/runtime diagnostics and bounded execution. Typed stack IR lowering and verifier with source positions, explicit branch targets, locals, call signatures, stack joins and definite initialization. `inf ir` prints checked IR; `inf run` runs the AST reference interpreter; `inf run-ir` executes verified IR independently. `inf run-opt` executes verified optimized IR; `inf emit-rust` and `inf build` provide experimental host-native AOT via rustc. Cross-platform validation is recorded below.

## Limitations and next steps

Local Rust compiler unavailable; validation runs in GitHub Actions. Float arithmetic and matrix operations are approximate binary64; separate bigint and decimal types provide bounded exact arithmetic. Direct LLVM/Cranelift lowering, cross-compilation, full borrowing and lifetime checking, remote package registry, PHP/Python runtimes, generic map/record/nested collections and mobile SDKs not complete. Interpreter limits are not a security sandbox. No stable release or overall completion percentage claimed.

Next: ownership/borrowing design and more specialized native lowering.

## Verified — independent IR execution and numeric library

Independent iterative IR VM, bigint/decimal/matrix types and 68 library additions, 222 total functions and 268 tests. Retain AST engine, compare outputs across both. BigInt: max 4096 decimal digits; Decimal: canonical fractional scale up to 1024 with explicit half-even division; Matrix: finite f64 up to 64×64, partial pivoting. Bootstrap push CI 52702672649 (commit 1eaaa92) passed all three OS jobs (Linux 163105608098, Windows 163105608463, macOS 163105608494). Final formatted code commit 2b9c3644eeb5625b35b7e78e05d351faf9cf3ab6: PR CI 52702822455 passed all three OS jobs (Linux 163106087143, Windows 163106087377, macOS 163106087358), strict rustfmt check, Clippy with denied warnings, 268 tests on each platform, AST/IR smoke examples and optimized builds. Evidence applies to the exact tested code head; this documentation-only update does not modify it.

Successor work added conservative optimization, advanced numerics and a host-native backend (see below).

## MIT license, optimizer and advanced numerics

MIT LICENSE added to match Cargo metadata. Conservative verified IR optimizer, 81 new typed functions across rational, complex, poly and numeric namespaces (303 total), and 100 additional tests (368 total before native tests). All library examples exercise AST, raw VM and optimized VM. Additional exact fraction oracle, complex identities, polynomial reconstruction, interpolation, numerical integration and resource checks. Final formatted code commit 0440be2889232476a1795a4dab6aa1bca5dad937 passed strict Linux and Windows jobs in push run 52704255790 (163110757557, 163110758128). The successor final code includes this implementation and passed all three OS in PR run 52705061615.

Next: ownership design, package/project manifest and more specialized native lowering.

## Verified — host-native AOT, optimizer and expanded library

Host-native Rust source backend and `inf emit-rust` / `inf build` commands, shared primitives, 7 extra integration tests (375 total). Native conformance fixture has one example for every 303 built-ins, plus control flow/recursion and error checks. Native testing requires rustc; build refuses overwrite and never executes result. Bootstrap native code commit 268b90de2bf10add5ae67bd10a75f9d5fa18c96e passed Linux and Windows in push run 52704824266 (jobs 163112645348 and 163112644964). Final formatted code commit 29cb0968458744104b83eac14d9eefe00318820f passed PR CI 52705061615 on Linux (163113414258), Windows (163113414765) and macOS (163113414901): strict rustfmt, Clippy with warnings denied, 375 tests per platform, native executable covering all 303 built-ins, AST/IR/optimized smoke examples and release-mode compiler builds. This documentation-only update records the exact tested code head. Direct LLVM/Cranelift, cross compilation and ownership remain future work.

Next: design ownership/borrowing and generic collections with acceptance tests, add a project manifest and package tooling, and evaluate direct typed native lowering. No release or merge yet.

## Current iteration — project toolchain and explicit move

Previous documentation head c6d4332 passed PR CI 52705425552 on all three OS; separate push macOS job cancelled, Linux/Windows passed. Implement bounded offline local package graph, strict inf.toml, SHA-256 deterministic inf.lock and new/lock/source-map/doctor CLI. Add explicit move flow across AST/IR/optimizer/native and reinitialize mutable binding. 400 tests authored including SHA-256 known vectors, package graph, native project conformance and move-flow checks (platform-specific lexical/symlink alternative counted once). Final formatted code commit ee6a30fafb29a90b62765b51b124b021281afb31: PR run 52710142609 passed Linux (163130070252) and Windows (163130069720), each with strict rustfmt, Clippy with warnings denied, 400 tests (zero failures), project native executable conformance, smoke examples and release-mode builds. Push run 52710135287 also passed Linux and Windows. macOS job 163130070306 later completed successfully with 400 tests, strict format/Clippy, smoke examples and release-mode builds; PR run 52710142609 now confirms all three operating systems at that code head.

Next: verify all three OS, then continue on borrowing/lifetimes and generic collections as separate language designs.

## Current iteration — scientific computing library

87 new built-ins across special (14), dist (41), signal (14), robust (15), ode (3): 390 total in 22 namespaces. 101 extra tests (501 total authored), with independent SciPy/NumPy reference values, tail, domain, convergence, transform and statistical invariants. Native fixture extends to all 390 functions. New scientific example and detailed parameter/accuracy documentation. Final formatted code commit bdc38de1918beef5f8e66cae2accb43dffbf308d: push CI 52713228323 passed Linux (163140353971), Windows (163140353967) and macOS (163140353673), strict rustfmt, Clippy with warnings denied, 501 tests per OS (zero failures, including 101 new science tests and native executable exercising all 390 built-ins), smoke examples and release-mode builds. PR run 52713235689 also passed Linux and Windows; its macOS job was queued when recorded. The initial CI round caught a degenerate binomial probability slightly above one; exact boundary cases and bounded mass outputs were fixed without weakening the test.

Next: implement generic collections and restricted borrowing/lifetimes with separate acceptance tests; evaluate direct native lowering and additional numerical solver families.

## Current iteration — explicit generics and arrays

Explicit generic function specialization (up to four type arguments), bounded flat homogeneous arrays of ten existing non-unit types, 21 generic collection intrinsics, bounded output formatter, direct dependency generic calls and shared AST/IR/native semantics. 24 additional tests (525 total authored), including real native library specialization and malformed IR. Existing 390 fixed built-ins and numeric types preserved. Final formatted code commit 4d9a806c66e7f3becceafc8f8dc65cae4cb0b35b: push CI 52714996674 passed Linux (163146281948), Windows (163146282260) and macOS (163146282473), strict rustfmt, Clippy with warnings denied, 525 tests per OS (zero failures), actual native executable exercising 390 fixed built-ins and all 21 array intrinsics, native nested generic library conformance, smoke examples and release-mode builds. PR run 52715002943 also passed Linux and Windows; its macOS job was queued at recording.

Next: implement restricted borrowing and lifetime checking with separate acceptance tests; design map/record/nested collections and tensor primitives.

## Phase 2 — application and mathematical foundation

Main merge b7f0b056cb59c729f924daca1f8757a9491e6277 passed Linux, Windows and macOS in push run 52715923145 (525 tests per platform). New branch authors a general bounded coupled ODE solver (fixed and adaptive explicit, adaptive implicit), linear BVP and 1D heat solver; 11 new fixed built-ins (401 total + 21 generic intrinsics), static UI build, typed backend embedding, and aggregate heavy builtin limits. New tests and native conformance are authored, not yet verified. No network HTTP runtime, native UI, universal PDE/DAE/symbolic solver, production sandbox or stable release. Local rustc/cargo unavailable; verify via CI.

Phase 2 formatted code b59c6c666fc17783b0e649b8e72f5f0d1d020021 passed Ubuntu strict CI job 163162112909 in push run 52719706909 (rustfmt, denied-warning Clippy, all tests, examples, release-mode build). Separate Ubuntu preview job 163162112217 in run 52719706831 also passed 542 tests, zero failed/ignored, the general ODE example, and a real static .inf/CSS build. Native conformance includes all 401 fixed built-ins and the 21 generic operations. The first preview detected the CLI chunks_exact Clippy lint; applied runner rustfmt and changed to as_chunks without suppressing the lint. Windows strict CI job 163162113217 in run 52719706909 also passed 542 tests with no failures/ignored, formatting, denied-warning Clippy, examples and release-mode build. macOS job 163162113141 remains queued as of this record. SCSS requires installed Sass and is not verified with a real Sass compiler in this run. No merge/release claimed for Phase 2.

## Phase 2 continuation — local HTTP and additional equations

Previous formatted code b59c6c666fc17783b0e649b8e72f5f0d1d020021 passed macOS job 163162113141, completing strict push run 52719706909 on Ubuntu, Windows and macOS (542 tests per platform). New code adds a trusted local loopback HTTP adapter plus bracketed two-state BVP shooting, 1D wave and rectangular 2D heat. 404 fixed built-ins and 21 generic operations authored; new tests await verification. Local Rust toolchain unavailable; use strict CI. Not public hosting, universal solvers, native GUI or production sandbox; actual Sass compilation not verified.

Continuation formatted code 46fa3a8c96bec0d7498e16d1a83cea5a3ad7c74d passed Ubuntu job 163173715059 in strict push run 52723145855: 551 tests, zero failures and ignored tests, fmt, denied-warning Clippy, examples, optimized release-mode build. Includes actual TCP GET/POST and rejected requests, route/permission validation, nonlinear shooting analytical case, wave/heat stencils and a separate real native ODE executable. Initial preview 52722906448 passed HTTP tests but the combined native fixture exceeded the existing aggregate work guard; split conformance across two independently executed fixtures with full registry coverage, preserving quota and assertions. Windows job 163173714866 also passed 551 tests, strict format/Clippy, examples and release-mode build. macOS job 163173714508 remains queued as of this record.

## Host executable packaging

The continuation head bf3290e7b632572feaf532e18bd852bb23e4330b passed strict push CI 52723637547 on Linux (163175356031), Windows (163175356433) and macOS (163175356675), including 551 tests, examples and release-mode builds on each platform. Add push-CI artifact packaging after the existing checks: release-mode inf, three standalone native examples, sample static web assets, license, docs, builtin catalog and SHA-256 engine report. Packaging checks exact AST, IR, optimized IR and compiled-native stdout on three examples. Archive publication depends on successful smoke tests; packaging workflow awaits verification. No stable release, cross-target installer or merge.

## Alpha.1 reference and release candidate

Previous build 1ea69b70129e2069395303b688aa4177f3768d23 passed all three jobs of push CI 52725584522 (Linux 163181936577, Windows 163181937043, macOS 163181937078), including 551 tests, strict checks, 3 packaged fixtures compared on four engines and downloadable Windows X64/Linux X64/macOS ARM64 artifacts. The new candidate adds complete generated 425-operation reference with valid + invalid expressions, Uzbek syntax/application/science guide, 41 pairs of intentional error/correct examples, two integration tests exercising documented examples, Cargo prerelease version and lockfile. Strict release gate rechecks all platforms on main and independently verifies package hashes, commit, version and docs before creating a prerelease draft/tag. New tests and actual publication await CI. No stable release or unsupported-platform guarantees.

## Current iteration — installer, packages and safety

Author per-user setup/uninstall, payload-only release archives, optional bundled
source libraries, pinned HTTPS leaf downloads, native rustc preflight and
metadata checking, Linux fail-closed namespace wrapper, larger numeric caps
and regression tests. Python syntax and generated reference checks are local;
Rust compiler, Windows and macOS toolchains are unavailable locally. Require
strict CI before merge/release. Full language reference/lifetime checking and
audited multi-tenant isolation are not implemented.

Verified code head `7d3f2b7ae76d6692fa8a0f91c03094f1d0cde314`:
push CI run [52746054561](https://github.com/KBRDevUz/infinite/actions/runs/52746054561)
passed Ubuntu (job 163250955364), Windows (163250955630), and macOS
(163250954995): strict rustfmt and Clippy, 558 tests per host with zero
failures/ignored, example execution, release CLI build, native four-engine
conformance, real per-user setup/uninstall with simulated user home and
all three host archives. Independent package verification 163252648527
passed; no release was published (main-only release gate skipped).
Windows user PATH modification was excluded in CI by NoPath; Linux kernel
namespace launch and real HTTPS transfer remain unverified. Documentation-only
checkpoint does not change this verified code.

## Current iteration — developer tools and host integration
New source-line debugger (actual raw-IR frames), VS Code source extension,
stdio LSP, typed fixed-builtin recovery, bounded scoped-thread parallel
matrix and host export execution, array indexing/rebinding, read-only host
file bridge and explicit trusted C scalar ABI bridge. Python/JS syntax and
generated reference checked locally; Rust and multi-host CI remain required.
This is an additive alpha checkpoint, not full OOP, async, exception
handling, unsafe-pointer FFI or production-grade isolation.

Verified previous developer checkpoint `9ec3d8c015ad56e0d032ff81e4aea52a0c444594`:
push CI [52751967324](https://github.com/KBRDevUz/infinite/actions/runs/52751967324)
completed Windows, Ubuntu and macOS jobs successfully, including strict
Rust checks, packaged editor protocol smoke and independent package
verification (163275514474). Release gate skipped on branch.

## Current iteration — nominal types, recovery and file creation
Nominal records/classes, explicit receiver methods, typed lazy recovery and
user throw, handler verification, linked-package type IDs, and rooted
exclusive new file/directory creation authored. Tests and native example
await CI; local Rust toolchain unavailable. No dynamic dispatch, inheritance,
interfaces, async/await, full ownership, or audited OS isolation.

Verified nominal types checkpoint `92f7758c6bda9aa018620f4c4cb5d03e2da2930b`:
push CI [52755795009](https://github.com/KBRDevUz/infinite/actions/runs/52755795009)
passed 579 tests per host (Linux, Windows, macOS), strict format/Clippy,
native conformance and independent package verification (163286303972).
PR #3 merged into main at `2839e321ff8fa2955457ffbeab6f246bb07453f4`.

## Current iteration — package lifecycle and exact-version catalog
Implement listed direct dependencies, explicit local/HTTPS updates and removal
without deleting existing sources, bounded pinned registry snapshots,
generator and four optional library packages (16 exports; seven libraries,
28 optional exports total). Packaged CLI smoke and source/hash verification
extended. Python generator executed locally; Rust and three-host CI pending.
No central hosted registry, remote transitive resolution or signature verification.

A controlled real TLS registry install, SHA-pin mismatch, tampered source
rejection and update test is included in Linux packaging; awaits CI.

PR #4 was merged at `c894ed018ce3666a4720af080f7eb47e7c530e19`.
PR CI [52758855341](https://github.com/KBRDevUz/infinite/actions/runs/52758855341)
passed all three host jobs; push run 52758806801 verified 583 tests and
package smoke on Linux and Windows, including real loopback TLS on Linux.
Its macOS packaging job was cancelled, not passed.

## Current iteration — small application build and documentation
Add checked small-app directory builds, VM runtime copied from the installed
CLI, optional explicit Rust AOT, source/manifest/lock and UI snapshots with
5,000,000-byte aggregate cap, host launcher, escaped local monochrome result
viewer or preserved custom UI. Update docs/lang canonical paths and keep
old paths as redirects. First prerelease requested; exact build and publication
remain gated on strict three-host CI and archive verification. No direct
non-Rust native compiler, native widget toolkit, automatic game detection,
or production isolation.

## Next feature branch — direct native backend and reactive UI

Author direct verified scalar IR to Linux x86-64 ELF emitter, fixed internal calling convention, checked arithmetic/resource limits and buffered output. Author a local typed transactional UI session with explicit handlers, browser-native semantic controls and loopback bearer bridge. New cross-engine, ELF and real TCP tests authored; Rust CI pending. No OS-native widget toolkit, PE/COFF/Mach-O, general register allocator, or public sandbox. Keep PR #5 release gate unchanged; do not merge this branch into the release candidate.

Add deterministic whole-function hot-local allocation to three private callee-saved registers with compact spills, preserving caller state across recursion/calls; extend native fixture with five-argument nested call. Advanced liveness-based allocator remains future work.

Initial Linux strict run 52771019061 at 7877004: format/Clippy and four direct compiler tests (including real ELF execution), typed rollback and validation passed; real TCP UI test exposed connection reset on early rejection. Correct bounded graceful connection close/drain and re-test, do not count the whole run as passing.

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

Cache follow-up: explicit verification fails on recognized symlink/nonregular entries; stale recognized publication files older than 24 hours are pruned without touching recent or unknown files. Invalid non-Unicode cache policy fails closed. Previous c9407b82 candidate Linux PR job 163419236672 passed strict checks and 619 tests; the follow-up requires a fresh complete CI matrix.

## 2026-12-31 — Alpha.2 release and multilingual documentation

PR #6 merged at d1a023182641a8dc79d98e057e5dd952738891ff. Its exact main push 52895296638 passed all three hosted strict jobs and independent package verification, but skipped release because the default GitHub merge message did not equal the required release title. The tree-identical release trigger 59317ccf03fd5faeb8477ae3c26cf64b8cb2f6ac used the exact title Release INFINITE v0.1.0-alpha.2. Push 52896266465 passed Linux, Windows, macOS, verify-packages and release. Public prerelease and tag v0.1.0-alpha.2 verified at that SHA; six installer/checksum assets, no replacement of alpha.1. Existing publication gates remain intact.

Documentation follow-up: one ten-language source (docs/content.json), generated Markdown and static page/ GitHub Pages site, New-to-existing immutable rollover and localized download/checksum links. Full user guides cover setup, syntax/types, native/VM, science, packages, UI/backend, tools and limits. Canonical technical API remains in docs/lang (primarily English); preserve Japanese installer START as the eleventh locale. Alpha.2 published installers still contain the previous start guides; future installer builds include the complete generated localized guide, and additional independent package assertions require these files. Local Node generation, locale/link/rollover negative tests and Python syntax checks passed. Hosted docs/package checks and Pages deployment are required before calling the follow-up published.

## Alpha.2.1 published — 2026-12-31

Published v0.1.0-alpha.2.1 at 0aff1b52581db045e192c7dbeb378a05c3dc9877 on 2026-12-31 at 09:33 Asia/Tashkent. Exact branch push 52900866344 and PR 52900870824 passed all three strict hosts plus documentation; push independent verify-packages passed. Exact main push 52901497788 passed all three host jobs, documentation, verify-packages and release. Public prerelease and tag verified; six uploaded assets (3 installers and 3 SHA-256 files). 626 Rust tests on each host at branch head. The actual editor GUI remains manually unverified. Pages build succeeded but deploy failed because repository Pages is disabled; enable GitHub Actions in Settings > Pages.

## Alpha.2.1.1 candidate

New project build, source packages, separate editor artifacts, selectable location, and verified updater. Local documentation, VSIX, packaging and installer-format checks passed. Hosted strict Rust, native widgets, installer and independent verification are required before release. No real signing credentials, full unboxed optimizer or audited multi-tenant sandbox are claimed.

## Developer portal redesign (post-alpha.2.1.1)

Local Node generation and offline tests passed for 181 HTML pages (18 routes × 10 languages plus root), all local links, locale selects, installer and editor download links, 28 source libraries, shared CSS/JSON, and immutable New rollover. Browser QA and native INFINITE web-build coverage are authored for hosted CI. Chromium executable and Rust toolchain are unavailable locally; hosted results and live Pages deployment must be verified. No new toolchain release is requested or tagged.

### Portal UI 1.1 candidate

Original monochrome identity restored. UI gallery includes 17 groups of downloadable CSS/HTML/INFINITE examples plus exact stylesheet emitter, custom controls, and live local media. Offline generator, source/asset integrity and 181-page navigation verification pass. Hosted Chromium interactions and Rust emitter verification are required before publishing; toolchain release is unchanged.

## 2026-12-31 — verified portal baseline and next AI handoff

Main 60de7bfcfd87fbf787966e43551aa1f49937c3ca (PR #11): branch #179 and #180, main #181 passed strict three-host jobs, Chromium docs and independent push package verification. Pages #5 deployed successfully; both original palettes and real local audio/video assets checked live. No toolchain release made. The owner subsequently requested refinements; see NEXT_AI_HANDOFF.md and TASKS.md. The new requested UI/hosting messaging/source extension improvements are not yet implemented.

## 2026-12-31 — Native Rust UI parity candidate

Base ae021288 has successful three-host Rust/documentation/package jobs, but its release job failed at independent editor publication (52952541615). This change does not retry or alter the release. Native `--ui native` builds a standalone host Rust AOT GUI program from a checked source/project and `ui/native.conf`; the compiled view/handlers use shared transactional state, without VM or browser at launch. Auto preserves an existing HTML UI. Web and native draw from the same CSS palette and spacing; Win32 has a configurable custom titlebar and themed native controls; GTK uses a scoped CSS provider; AppKit uses shared text colors and system-owned controls. Added caption, callout and direct boolean-event buttons, native example downloads and Rust theme source on all ten UI-library locales. Existing 5 MB source/UI input limit and game/large-app rejection remain.

Local targeted Rust tests (16 tests across app/native/UI suites) passed, including real Rust AOT GUI compilation and headless direct event dispatch, and Linux/Windows-target Clippy passed. Full host matrix and real custom Windows interaction remain to be verified; no local desktop is available. Exact CSS geometry, arbitrary CSS/HTML/JS widgets, richer titlebar content and continuous native resize are still incomplete. See docs/lang/NATIVE_UI.md.

## Alpha.2.1.3 installer continuation

PR #17 prior head passed PR checks on all three platforms; push Mac was cancelled before steps, so no merge. New retained wizard, stage progress, searchable portal and editor bumps require exact fresh QA and package verification before authorized release.

Alpha 2.1.4 candidate: responsive catalog flow, header/footer, component search and number controls; new tree/workflow samples, unchanged-view cache and corrected desktop examples. Cross-platform hosted release checks required before publication.

Alpha 2.1.4 setup follow-up: user reported overlapping/clipped Win32 surfaces and an unwanted terminal in 2.1.3. Added buffered paint, absolute scroll geometry, caption buttons, compact setup/uninstall and GUI-subsystem package checks. Exact updated candidate must pass all hosted jobs.

Added package regression for stale managed uninstall executable replacement and current localized uninstall title/version, across all hosts. Local installer-format and documentation checks pass; Rust toolchain and Windows desktop are unavailable here.

## UI translation preview

Linux packaged compiler checked 41 native samples, 52 gallery pages and
native/static/web conversion fixtures. Eleven entries have no native sample.
Pixel matching, other desktop themes and shared hosting remain unverified.

GTK capture exposed Windows-only chrome in the app bar example and a
stretched switch. Use system chrome in the portable sample and bound the
GTK switch track on creation and resize. Review captures in Native UI review.

## Native UI review 0.1.0 · 2027-01-01

The release of v0.1.0-alpha.2.1.4 completed at 993e36b2d90b600bd5a90d0ba8d206b0ed75083c.
The portal and GTK changes follow that release. The Linux evidence in
[run 53126304844](https://github.com/KBRDevUz/infinite/actions/runs/53126304844)
covers 52 browser cards and 41 native samples. Comparing those images showed
wrapping in the workflow and button samples, different table data and a
single-result search. The follow-up widens four-item rows, maps the same
three table columns and filters the five options without case sensitivity.

The generator currently lists 5 native examples, 36 partial and 11 web-only.
These categories describe implementation coverage, not visual acceptance.
GTK now handles changes directly. Text, distances, icons and widget chrome still
differ. Keep the review app out of release archives. Refresh captures for
every revision and review on Windows and macOS before claiming parity.

## Studio 0.2.0 · 2027-01-01

UI Kit samples open in the browser editor with main.infinite and native.conf.
The review generator compares the preview interpreter tree to the installed
CLI view for each of the 41 native examples. The combined review still flags
11 web-only entries. Desktop pixel comparison is Linux GTK only.

## Alpha 2.1.5 candidate

All 52 catalog entries now have standalone source and settings. Studio 0.3
supports file import and fixed local widgets. Review desktop appearance per
platform. The media sample is limited to bundled assets and the embed demos
use local panels. Published status depends on the main release workflow.

## Alpha 2.1.6 candidate

Compared 52 web and GTK captures. Updated form, card, loading and document
samples and split the tools. Visual differences remain in platform controls,
icons, window chrome, overlays and text metrics. Real codec coverage and
pixel parity on Windows and macOS are unverified.
