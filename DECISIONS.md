# Architecture decisions

## Win32 UI painting

Keep date/time selection in the native owner-drawn menu and validate the ISO value before dispatch. Subclass the standard multiline edit for the scroll gutter while preserving selectable text. Reuse layout variant slots for semantic badge roles with independent palette styling; share motion timing between adapters.

Use an owner-drawn native popup menu for select options, rounded checkbox controls, an inset focus outline, and a proportional scrollbar outside the content viewport. Preserve keyboard activation and the existing checked action dispatch. Use an explicit inline layout group for content-sized wrapping; ordinary rows remain equal-width. Use a themed color selection field with a system color dialog.

## Kit samples and JavaScript loops

Use explicit sample metrics and independent selection state. Expand only bounded literal arrays for JavaScript for-of so evaluation order cannot change through element side effects. Keep the scalar preview interpreter in tooling only.

## Portable UI and image layout

Keep manifest syntax identical across sidecars and source comments. Let the
desktop Form algorithm emit preorder rectangles for Studio. OS drawing stays
outside the browser. Use a length-bounded optional packed GUI payload with
a distinct marker and keep the original representation when smaller.

## Optional sources and desktop examples

Only exact catalog pins ship with the desktop CLI. Explicit sync resolves standalone
imports before execution. A single verified manifest and source snapshot per library
survives cache pruning. Studio keeps a separate offline snapshot. The desktop demo
archive shares one host and retains the standalone source of each example.

## Studio isolation and source linking

Translate the supported JavaScript grammar with bounded recursive parsing and explicit allowed calls. Serialize event requests in each Studio session to preserve action order. Use the same checked IR for desktop and browser applications. The browser worker holds a session between events and has no guest filesystem, networking or FFI imports. Termination cancels the entire instance. Keep the small Render interpreter for fast visual previews. Only link bundled source by explicit header name. Prune executable IR from main, view and declared handlers, preserving general library export semantics elsewhere.

## Compact runtime and responsive native adapters

Keep a separate GUI binary template alongside the trusted installed compiler. The host exposes only the bounded GUI application data path, checks payload integrity, and does not include CLI commands. The template marker is a version check, not a publisher signature. On ARM64 macOS patch within a reserved signed Mach-O slot and verify ad-hoc signature. Windows/Linux use an appended verified payload. Do not embed the full CLI in native bundles. Preserve headless diagnostics and optional Rust AOT. Reuse native window/control identities with geometry updates; AppKit uses fixed selectors and a native target/delegate. No false pixel-exact claim for browser-only APIs. Use stage-based progress, not speculative time percentages. Only the compiler child launched by the build may be stopped after explicit consent; silence is not thermal or GPU measurement.


## Native incremental UI maintenance

Cache only independently verified immutable IR and its name index; each invocation still creates fresh frames and budgets. Preserve top-level Win32/GTK windows and compatible child identities, with content-only rebuilds for structural changes. Do not rerender equal state. Keep platform-native adapters and web CSS separate; the INFINITE library emits checked UI tree primitives and shares generated palette and metrics, not an unsupported CSS interpreter.


## 2026-12-31 — standalone INFINITE desktop (alpha.2.1.3)

Compile GUI programs to optimized verified IR plus bounded native config, append integrity-checked image to the prebuilt CLI runtime, and verify on launch. Default native GUI build has no Rust toolchain dependency; explicit Rust AOT remains available. Preserve CSS as a separate web implementation. Setup/uninstall use existing native Form renderer and managed transaction code by default; web wizard is explicit compatibility mode. Keep host-specific Windows/Linux outputs and clearly disclose incomplete native parity and Rust implementation of the toolchain.


## 2026-12-31 — native UI catalog extension (unreleased)

The canonical style contract is tokens.json. Native AOT includes Rust constants and widget properties, not the web stylesheet. Separate catalog samples preserve native source and web HTML/CSS as distinct implementations. Report partial parity explicitly rather than treating HTML as native UI.


## 2026-12-31 — editor branding and independent release

Use MIT Devicon and CC0 Simple Icons assets locally with source blob references and license notices; do not inject remote SVG markup. GUI setup serves only fixed branding assets from its existing loopback transport, with img-src self and no widening of privileged API access. VSIX navigation is local lexical assistance, not cross-project semantic analysis. CLI commands in other editors are explicit, never auto-run; preserve hash-pinned separately released packages. Alpha.2.1.2 remains the existing unreleased candidate; no previous tag may be replaced.


## 2026-12-31 — graphical installer and reusable application shell

Reuse checked installer functions; no parallel file-management implementation. Ship a local HTML/CSS/JS wizard and launch it via Edge app mode on Windows if available or the OS browser. Keep automation and existing scripted tests on the terminal path. No remote UI, listener binds a random loopback port, state/actions require a 256-bit OS-generated capability, same strict Host/origin parser; authorizing a request never changes the explicitly reviewed operation. Windows removal UI runs from a private temporary copy to unlock the installed executable. This is not a native embedded WebView and requires an available browser; existing security/installation limitations still apply.

## 2026-12-31 — UI 1.4 catalog

Keep `uilibs/` canonical and add singular compatibility redirects rather than break existing URLs. Each component family has exactly one catalog category; old source download aliases are compatibility assets only. Generate the search index from the same canonical manifest, use no external search service, and preserve original theme tokens and native input semantics. Runtime and sample assets remain content-addressed; motion honors OS reduced-motion settings.

## 2026-12-31 — UI 1.3, original identity and modal date/time

- Keep original neutral design tokens; no Material or ReUI framework dependency. Port the Apache-licensed Material Web elevation formula and adapt free MIT ReUI pattern sources into vanilla components with notices.
- Temporal controls use browser top-layer dialogs with independent scroll and fixed action region. Explicit Gregorian month/weekday dictionaries prevent browser ICU fallback to M01. Keep native input values and editable numerical time fields as accessible alternatives to the clock dial.


## 2026-12-31 — UI 1.2, compatibility demonstrations
Keep the original colors and identity; use native backing controls and progressive enhancement rather than redesign. Safe semantic equivalents are shown for obsolete browser/plugin tags; no raw parser-breaking HTML, plugin execution, autoplay, or key generation. Chat demos keep files and consent-based voice in local memory only. Font Awesome Free Brands SVGs are local with upstream license. PHP/Python adapters are explicitly under development, not supported production targets. Keep the candidate on PR #12 until exact checks and owner-authorized release.

## 2026-12-31 — Breaking source extension migration

Owner selected `.infy` as primary and `.infinite` as equal alias. No legacy `.inf` fallback. A shared source predicate governs CLI, manifests, app/web build and sandbox. Keep inf CLI/manifests/locks and .infapp unchanged. Existing releases are immutable.

## ADR-001 — Rust host (2026-12-30)
Use stable Rust for a dependency-free first lexer/parser/interpreter. This **does not** mean INFINITE itself has a proven memory-safe ownership checker.

## ADR-002 — Interpreter before native codegen
Start with an executable subset to validate syntax and semantics before typed IR and codegen. LLVM versus Cranelift remains an open decision pending evaluation.

## ADR-003 — Deliberately small syntax
Support exactly one `fn main()`, `let` and `print` statements; require braces and semicolons; checked i64; strings and booleans with no coercions. Optional semicolons are proposed but not implemented.

## ADR-004 — Honest runtime parity
Native, PHP and Python runtime parity must be demonstrated by common conformance tests. No claim of shared-hosting support from the Rust prototype alone.

## ADR-005 — Static checker and explicit numeric types
Replace the old evaluation-based check with separate static checks. Add finite binary64 alongside checked i64; conversions are explicit. Float arithmetic is approximate and never represents exact money. Domain errors are runtime errors, not compile-time evaluations.

## ADR-006 — One typed built-in registry
A single registry stores function name, parameter types, return type, description and implementation; both checker and runtime resolve names against it. Float vectors and strings are immutable/reference-counted. Scope mutation replaces bindings, not shared values. This is not the future ownership system.

## ADR-007 — Bounded interpreter
Limit source size, token count, nesting, expression chains, calls, interpreter steps, vector length and output. Built-ins reject nonfinite values and invalid ranges. No public untrusted hosting; quotas do not fully account for memory or wall time.


## ADR-008 — Independent IR VM
Keep the AST evaluator as the reference engine; add an explicit-frame iterative VM that accepts verified typed IR. Both use a single operand type rule and primitive/builtin arithmetic semantics. VM and AST resource instruction counts differ; conformance tests compare successful outputs and semantic diagnostics, not exact limit timing. `run-ir` is opt-in pending wider validation.

## ADR-009 — Exact bounded arithmetic and matrix types
Use dependency-free base-10^9 signed bigint limbs, bounded at 4096 decimal digits. Decimal uses bigint coefficient and canonical base-10 scale up to 1024 fractional digits. Division requires explicit scale, half-even rounding; alignment/intermediate overflow fails. No implicit conversion from binary64. Matrix uses finite dense f64 data up to 64×64, row-major; Gaussian elimination with partial pivoting, no claim of robust SVD or exact matrix arithmetic.

## ADR-010 — MIT repository license
Add the MIT license text consistent with existing Cargo package metadata (MIT). Use KBRDevUz and INFINITE contributors as copyright notice. No additional third-party library is introduced.

## ADR-011 — Verified conservative optimization
Optimize verified stack IR only, with block-local successful scalar folding, constant branches, unreachable instructions, unused literal/drop pairs and fallthrough jumps. Preserve trapping expressions, call evaluation order, signed zero and floating-point association. Reverify after passes; opt-in execution and bounded pass count.

## ADR-012 — Rational, complex and scientific algorithms
Rational fractions use bounded canonical bigint numerator and positive denominator, partial cross-cancellation and continued-fraction comparison. Complex, polynomial and sampled algorithms are finite binary64, not arbitrary-precision numerical solvers. Polynomial coefficients are ascending degree; size bounds and invalid domains are checked.

## ADR-013 — Host-native AOT via Rust source
Start with a dependency-free verified IR-to-Rust translation and installed host rustc, not direct LLVM/Cranelift APIs. Direct generated function calls and bounded basic blocks contain emitted instructions without an IR opcode interpreter. Embed shared primitive and builtin sources with the MIT notice; retain diagnostics and resource budgets. Compiler argument arrays avoid shell evaluation; result publication refuses overwrite. This is an experimental host-native backend, not cross-compilation or static ownership proof.

## ADR-014 — Offline local package graph and strict manifest
Use a dependency-free restricted manifest grammar and bounded offline child libraries, canonical-path containment, direct dependency namespaces, linked source positions and deterministic SHA-256 fingerprints of root manifest/dependency source and manifest. Explicit lock refresh; no network registry, full TOML or version resolution. Stale dependency lock blocks execution. Root application source can change without relocking.

## ADR-015 — Explicit move flow before references
Add `move name` for explicit slot transfer with static definite availability and IR Take validation. Preserve existing implicit copy/RC reads. Branch and short-circuit joins intersect availability; loop backedges must restore previously available bindings. AST, VM and generated native code invalidate actual slots. No lifetime or unique allocation proof; conservative rejection is allowed.

## ADR-016 — Bounded special functions, probability and signal/ODE algorithms
Use positive real Lanczos gamma, bounded series/continued fractions for regularized incomplete integrals, deterministic distributions, radix-2 complex FFT over interleaved float vectors, bounded convolution, scaled statistics and fixed-step explicit ODE solvers on enumerated families. No external dependency, arbitrary callbacks, random draws, general tensor type or claim of exact transcendental functions. Per-call limits do not imply global CPU/security isolation. Test against fixed independent SciPy/NumPy reference values and independent identities; preserve shared builtin registry across engines.

## ADR-017 — Explicit generic monomorphization and flat immutable arrays
Use explicit type arguments and concrete AST specialization after package linking, with deterministic collision-proof names, caching and expansion budgets. Operators and return paths of generic templates are checked at each instantiated type, not universally. No inference/traits or dynamically typed arrays. Flat array elements use ten existing concrete types; immutable reference-counted storage with bounded logical payload, 21 typed intrinsics, dedicated IR operation and shared native/VM implementation. Existing float vectors remain separate. Output formatting uses a capped writer; full borrowing and lifetime proof remain future work.

## ADR-018 — General explicit equation programs and bounded numerical solvers
Use a small validated postfix expression program per component, with finite math, time and indexed state; no dynamic evaluation or I/O. General coupled explicit systems, adaptive RK4 step doubling with Richardson extrapolation, and implicit backward Euler with finite-difference Newton and step doubling. Uniform output grid is independent of internal steps. Add constant-coefficient linear Dirichlet BVP and 1D heat stencil with explicit stability guard. Bounds are explicit; no universal ODE/PDE or symbolic solver claim.

## ADR-019 — Trusted static UI and typed embedding
Use HTML-compatible escaped text primitives, allowlisted tags and classes, explicit trusted fragment composition, local CSS/optional JS names and meta CSP. Package .inf or existing HTML with CSS, explicit installed Sass delegation for SCSS, and optional local JS without shell execution or overwrite. A Rust host may invoke a host-selected allowlist of checked optimized VM functions with bounded typed primitive payloads, fresh frames and no implicit main execution. This is a backend integration API, not an exposed HTTP process or native widget toolkit.

## ADR-020 — Aggregate heavy builtin guard
Apply a conservative per-execution built-in work quota of 64 million policy units across reference interpreter, VM, optimized VM and generated native, alongside per-operation domain/size/iteration caps. All calls draw from the same budget with namespace weights (ODE 4 million, exact/matrix 100k, scientific 50k, web/text 65536, others 1024). This is a reliability guard, not measured CPU, allocation or a hostile-code sandbox.

## ADR-021 — Trusted local HTTP boundary

An opt-in, explicitly loopback-bound, sequential development adapter dispatches fixed GET/POST routes to allowed string-to-string exports, never request-provided symbols. Require bearer token for POST, optionally all routes; exact Host and origin checks, bounded request head/body/read time, strict framing and fixed response headers. No TLS, proxy deployment, public listening, process isolation or production-security claim. No filesystem or network capability is granted to INFINITE code by this adapter.

## ADR-022 — Bounded additional numerical solvers

Two-state shooting shares a single postfix evaluation budget across bracketed RK4 trials; reject nonbracketing residuals and nonconvergence. Centered wave and rectangular heat stencils enforce explicit stability restrictions, fixed boundaries and a capped flattened output. Numerical tolerances/finite-difference approximations are not validated continuum bounds.

## ADR-023 — Verified host engine packages

Package the existing unified host CLI only after strict CI passes; do not split shared runtimes into misleading standalone engine executables. Compile and execute trusted native example binaries and compare against reference AST, IR and optimized IR output. Include source examples, static web demo, docs, MIT license and SHA-256 report. Use ZIP on Windows and tar.gz on Unix to preserve executable modes. Keep CI artifacts separate from stable releases; no cross-compilation claim.

## ADR-024 — Tested documentation and explicit prerelease gate

Generate the API reference from registry metadata and native fixtures, with every fixed/parametric signature verified against the real catalog. Run documented positive and negative examples with parser/checker and interpreter/VMs; existing native conformance remains independently mandatory. A prerelease is explicitly requested by a version-matched main commit; all three host packages are rebuilt from that exact SHA, verified independently and uploaded to an unpublished draft before publication. No automatic stable releases, force tag moves, or use of stale artifacts.

## ADR-025 — Explicit installer payload, pinned packages and staged safety

Install per user; never recursively delete a user's install directory or
projects. Package only one engine payload and installer scripts, not native
test examples. Remote packages are explicit HTTPS leaf source dependencies with
two independent SHA-256 pins, no build hooks or automatic registry resolution.
Maintain resource bounds while expanding numeric sizes; keep vector transfer
caps. Native preflight and metadata-only Rust compilation complement, not
replace, the INFINITE checker. Linux sandbox uses optional host namespace and
resource tools without an unsandboxed fallback. Windows/macOS isolation and a
true reference/lifetime system require additional design and validation.

## ADR-026 — Additive developer tools and explicit capability bridges
Raw-IR observer reads actual frames without a second interpreter; editor
diagnostics use compiler input on stdin, never running guest programs.
Thread batches have bounded isolated VM state; shared values use Arc.
Index assignment rebinds value semantics; typed fallback only handles
builtin errors, preserving budget failures. Native ABI is explicitly trusted,
host-only; files are read-only and rooted with documented race limitations.
Do not imply general OOP, async, references, or safe arbitrary FFI.

## ADR-027 — Nominal record table and checked structured recovery
Program and Module carry ordered nominal record definitions; each linked
package gets disjoint record ids. Field layouts stay flat and bounded. Class
methods are qualified direct functions with explicit receiver; updates clone
only shared record storage (value semantics). Verifier checks field layouts,
indices and nominal ids independently. No unsafe references or dynamic
dispatch are introduced. Recovery has explicit exceptional IR edges and
handler stack floors; the VM unwinds actual frames, generated Rust catches
typed diagnostics at native call/operation boundaries. Domain failures are
distinguished from fatal execution quotas and invariant violations. Protected
expressions forbid explicit moves; fallback is lazy and joins move state.
Host writes are explicit exclusive creation in a trusted canonical root,
never guest ambient authority or a sandbox claim.

## ADR-028 — Non-destructive package lifecycle and pinned catalog
Use explicit versions and content-distinguished new vendor directories on
update; never overwrite or delete previous source trees. Verify the old
locked graph before update/remove and check the resulting graph before lock
publication; on failure restore the previous manifest. This is not a
crash-atomic or concurrent transaction. The catalog is a bounded strict
tab-separated snapshot; clients require an independent SHA-256 pin for the
index and both package files and verify the indexed identity. No automatic
selection, publisher authentication or dependency resolution. Support
static hosting and offline browsing; no official service is deployed.

## ADR-029 — VM application bundles before a standalone compiler
Use existing checked optimized VM runtime as the default host-specific
application package without invoking rustc per project. Snapshot only exact
declared manifest/source/lock bytes and accepted local UI files; never collect
undeclared project files. Explicit Rust mode compiles a host native program.
The UI is a local result viewer, not a native widget toolkit. Preserve trusted
custom assets as-is; reserve the escaped result page. The legacy standalone
native CLI remains unchanged. 5 MB is an aggregate payload policy alongside
parser/file/graph limits; explicit game/large project kind is rejected, not
heuristically classified. No silent fallback for invalid source.

## ADR-030 — Independent scalar native backend and explicit UI state

Direct Linux x86-64 emission starts with verified optimized IR, fixed scratch and budget registers, private stack ABI, bounded code size, RX ELF segment and NX stack. Unsupported IR is rejected instead of invoking Rust or silently switching engines. Retain Rust AOT for full existing semantics. UI state is a host-owned primitive, updated only by explicit typed exports; view rendering completes before commit. Fixed browser assets use textContent and reuse the existing loopback request parser with a separate same-origin CSP. No public serving or native widget claims.

ADR-030 continuation: allocate three hottest whole-function locals to private callee-preserved RBX/R10/R11; compact other locals into stack spills. Allocation is deterministic and not graph coloring or full public ABI. Save/restore across direct calls.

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

Cache hygiene: only recognized pending publication names older than 24 hours may be collected. Explicit verification reports suspicious managed entries as errors; cleanup still preserves non-regular or unrelated entries. Invalid Unicode policy does not silently select online mode.

## 2026-12-31 — Alpha.2 release and multilingual documentation

PR #6 merged at d1a023182641a8dc79d98e057e5dd952738891ff. Its exact main push 52895296638 passed all three hosted strict jobs and independent package verification, but skipped release because the default GitHub merge message did not equal the required release title. The tree-identical release trigger 59317ccf03fd5faeb8477ae3c26cf64b8cb2f6ac used the exact title Release INFINITE v0.1.0-alpha.2. Push 52896266465 passed Linux, Windows, macOS, verify-packages and release. Public prerelease and tag v0.1.0-alpha.2 verified at that SHA; six installer/checksum assets, no replacement of alpha.1. Existing publication gates remain intact.

Documentation follow-up: one ten-language source (docs/content.json), generated Markdown and static page/ GitHub Pages site, New-to-existing immutable rollover and localized download/checksum links. Full user guides cover setup, syntax/types, native/VM, science, packages, UI/backend, tools and limits. Canonical technical API remains in docs/lang (primarily English); preserve Japanese installer START as the eleventh locale. Alpha.2 published installers still contain the previous start guides; future installer builds include the complete generated localized guide, and additional independent package assertions require these files. Local Node generation, locale/link/rollover negative tests and Python syntax checks passed. Hosted docs/package checks and Pages deployment are required before calling the follow-up published.

## Alpha.2.1 — managed in-place installation and editor tools

Allow only explicit managed updates at the fixed install root. Stage payload, retain old manifest and backup, use exclusive hard-link publication on the same filesystem, roll back on ordinary errors and support explicit interrupted-process recovery. Never overwrite an unrelated file; not a security barrier against a malicious same-user process or a power-loss guarantee. Preserve private state and user projects. Locale selection is remembered through installed manifest; technical diagnostics may be original language. VSIX uses a standalone lexical assistance layer, real compiler diagnostics, no implicit project execution; include versioned local catalog, NLS, icon, themes and snippets. All old release gates retained.

## Alpha.2.1.1 candidate

New project build, source packages, separate editor artifacts, selectable location, and verified updater. Local documentation, VSIX, packaging and installer-format checks passed. Hosted strict Rust, native widgets, installer and independent verification are required before release. No real signing credentials, full unboxed optimizer or audited multi-tenant sandbox are claimed.

## Developer portal and shared UI

Generate static routes from the existing immutable release history plus localized portal labels. Source library signatures are read from package manifests and INFINITE sources; no fabricated APIs or benchmarks. Keep locale home pages and Markdown deterministic and tracked, generate the remaining routes and public CSS/JSON assets in the Pages build. Use the same MIT CSS source in the portal and INFINITE web-build demos; native Win32, GTK3 and AppKit widgets are separate and not CSS-based. Obsolete HTML behavior is not enabled. Preserve accessible native select/forms, reduced motion and normal focus behavior.

## Portal UI 1.1: original design, shared behavior

Restore the original alpha.2.1.1 palette and infinity mark rather than introduce a new visual identity. Use progressive-enhanced DOM controls with native form backing values; keep the shared MIT CSS and JS in uilibs. The INFINITE CSS emitter outputs exact stylesheet text; it is not a new language syntax. The chat sample is local echo only, the media files are an original test tone and silent demo, and OS-owned file dialogs remain native. All ten locales keep existing routes and immutable release history.

## 2026-12-31 — shared native UI model and Rust AOT

Native application builds opt in through a versioned, bounded tab-separated config (`ui/native.conf`); no new language syntax or automatic arbitrary HTML-to-native translation is claimed. Auto preserves HTML when both exist; native is selected automatically only when config is present without HTML. The Rust emitter validates signatures, embeds allowlisted direct compiled function calls and shares the transactional UI model and platform adapters with the existing VM UI, without a second runtime/compiler or guest execution at build time. Config/theme/code are embedded in the executable. Use exact CSS tokens as single source for native palette/spacing, not a separate hand-maintained Rust palette. Win32 custom caption uses actual system window/buttons and clipped scroll viewport; unsupported platforms reject that mode explicitly. The palette and support inventory are downloadable from the portal; web features remain available.

## Trusted host wizard

Keep platform window identity throughout setup; only trusted host steps receive clock/close events and snapshots. Progress polls on UI thread while background worker owns managed transaction; no interruption on window close, no automatic editor consent.

## Alpha 2.1.4 — Windows installer repaint and launch
Use GUI-subsystem setup/uninstall binaries. Explicit CLI use attaches to an existing console only when all standard handles are missing; redirected automation remains unchanged. Child console helpers use CREATE_NO_WINDOW. HWND layout derives from absolute model positions and scroll offset, not ScrollWindowEx. The top-level and viewport clip their children; complete background and card geometry paint into a bounded compatible bitmap, then copy to the clipped paint DC. Retain transactional workflow and one outer HWND.

## UI conversion preview 0.1.0

Use a narrow fragment parser without a DOM or network. Map CSS to native
roles before building. Keep web printing and source JSON in the .infy export.
Preserve existing compiler suffix compatibility and native.conf bindings.

## Browser UI interpreter and direct GTK input

Preview a bounded scalar grammar using a local parser and explicit function
allowlist. Build DOM nodes from validated component kinds. Keep HTML output
in a restricted shadow tree. Translate form controls to separate scalar
slots and exclude password values. GTK dispatches changes directly for
native field widgets. Keep explicit submit semantics for generic actions
and timed input. Preserve the Windows and macOS adapters.

## Local widgets and Studio 0.3

Keep the widget vocabulary closed and independent of arbitrary URIs, paths
and plugins. The system owns selection and audio. Use the existing local
test-tone.wav and a 12 fps GIF rendition of the silent preview.webm on
Linux and macOS. Draw its grid and time display directly on Win32. Include
the bytes when emitting Rust AOT so a build can run away from the source tree.

## Static document translation and media selection

Compile SVG outlines to validated integer paths and lower MathML to text.
Translate local embedded fragments to nested panels. No general document
loader runs in the desktop host. Only a native picker may supply media.
The host passes a file handle as stdin to an optional fixed ffplay executable
with pipe-only protocols. Studio transfers generated source through per-tab
storage on explicit request and renders highlighted tokens as text nodes.

### Standalone native UI Lab
Use the canonical native sample catalog to generate a locked modular INFINITE
project rather than a gallery of inert previews. Route the original event
handlers by component. Keep per-file language limits and the visible native
form limit, with a bounded native event registry of 256. Release only the
compiler-built Windows GUI executable with its exact-commit QA report and
SHA-256 files after the full release gate passes.
