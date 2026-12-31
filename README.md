# INFINITE Programming Language

INFINITE 0.1.0-alpha.1 is an experimental, original typed programming language with a modular Rust frontend, interpreter and built-in standard library. It includes an experimental host-native compiler backend via Rust source generation and rustc. Not a stable 1.0 release.

## Documentation and downloads

- [O'zbekcha dasturlash qo'llanmasi](docs/lang/GUIDE_UZ.md) — syntax, all types, functions, engines, packages, mathematics, UI and local backend.
- [Complete API reference](docs/lang/REFERENCE.md) — every one of 426 signatures, description, valid and invalid example.
- [To'g'ri va xato kodlar](docs/lang/ERRORS_UZ.md) — static and runtime error examples, checked by CI.
- [Language specification](docs/lang/LANGUAGE.md) · [Scientific library](docs/lang/SCIENCE.md) · [Application guide](docs/lang/APPLICATIONS.md).
- [GitHub Releases](https://github.com/KBRDevUz/infinite/releases) — experimental host executables and SHA-256 checksums.

## Quick start

```sh
cargo test --all-targets
cargo run -- run examples/hello.inf
cargo run -- run examples/science.inf
cargo run -- check examples/science.inf
cargo run -- builtins
cargo run -- ir examples/science.inf
cargo run -- run-ir examples/science.inf
cargo run -- run-ir examples/precision.inf
cargo run -- ir-opt examples/advanced.inf
cargo run -- run-opt examples/advanced.inf
cargo run -- emit-rust examples/advanced.inf
cargo run -- build examples/advanced.inf -o advanced-native
cargo install --path .
```

```inf
fn area(radius: float) -> float {
    return geometry.circle_area(radius);
}

fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(area(5.0));
    print(int.factorial(10));
}
```

The standard library provides **405 fixed-signature functions in 25 namespaces, plus 21 generic array operations (426 named operations)**: math, int, bits, convert, list, stats, geometry, finance, units, text, bigint, decimal, matrix, rational, complex, poly, numeric, special, dist, signal, robust, ode, web, ui and parallel. See [GENERICS](docs/lang/GENERICS.md) for explicit generic functions and value-semantic mutable bindings and arrays, [SCIENCE](docs/lang/SCIENCE.md) for numerical domains and limitations and [STDLIB](docs/lang/STDLIB.md) for exact signatures and tested examples. Int arithmetic is checked; floating arithmetic uses finite IEEE-754 binary64, not arbitrary-precision decimals (use decimal or bigint explicitly). No implicit numeric conversions.

The checker validates all function definitions, call signatures, scoped names, mutability, operators and return paths without executing programs. Runtime domain errors occur only during execution. Functions, recursion, if/else, while, mutable bindings and floating vectors are supported. Execution resources have bounds but the runtime is not a security sandbox.

See [language specification](docs/lang/LANGUAGE.md), [architecture](ARCHITECTURE.md), [status](STATUS.md), [tasks](TASKS.md) and [roadmap](ROADMAP.md). The typed stack IR is generated with `inf ir` and runs in an independent, bounded stack VM with `inf run-ir`. `inf run` keeps the AST reference interpreter. First-class bigint (16384 decimal digit cap), decimal (4096 fractional digit cap, half-even division/rounding), and matrix (128×128 finite binary64) types are explicit. Rational fractions are exact within bigint bounds, and complex values use finite binary64. Polynomial and sampled numerical algorithms have explicit size and domain limits. `inf ir-opt` displays verified optimized IR; `inf run-opt` executes it. The experimental `inf build file.inf -o output` backend emits and compiles host-native Rust code, requires rustc, and refuses to overwrite output. On Windows use an .exe filename. Direct LLVM/Cranelift lowering, cross-compilation, full borrowing/lifetime checking, hosted runtimes and mobile SDKs remain future work.


## License

INFINITE is licensed under the [MIT License](LICENSE), matching the existing Cargo package metadata.

## Local projects and explicit move

```sh
inf new hello
inf check hello
inf run-opt hello
inf doctor
inf lock examples/project
inf run examples/project
inf build examples/project -o project-native
```

Project manifests are a deliberately strict dependency-free subset of TOML. Local libraries live under the parent package, declare `kind = "lib"`, and expose functions as `alias.function(...)`. Local dependency graphs are bounded and require an explicitly generated `inf.lock` with SHA-256 dependency manifest/source fingerprints. See [PROJECTS](docs/lang/PROJECTS.md). Explicit hash-pinned HTTPS catalogs are supported; no hosted central registry, build scripts, full SemVer resolver or arbitrary TOML support.

`move name` transfers a binding's current value and makes the source slot unavailable until reassigned (mutable bindings only). Ordinary variable reads retain existing copy/reference-counted semantics. This is explicit move-flow checking, not a full lifetime or borrow checker. All execution modes use a checked transfer operation.

## Explicit generic functions and collections

`fn identity<T>(x:T)->T { return x; }`, `identity::<int>(42)`, and `array.new::<int>(1,2,3)` specialize before ordinary static checks. Run `inf run examples/generics.inf`.

## General differential equations and application foundation (experimental)

See [SCIENCE](docs/lang/SCIENCE.md) for arbitrary explicit formula systems, adaptive RK4, backward Euler, linear BVP and 1D heat. See [APPLICATIONS](docs/lang/APPLICATIONS.md) for safe text rendering, trusted UI composition, static CSS/SCSS/HTML/JS packaging and typed VM embedding. Example:
```sh
inf run-opt examples/ode_general.inf
inf web-build examples/web/main.inf examples/web/app.css -o dist
```
Phase 2 extends the science and application foundation, including tested ODE/CSS UI examples; see STATUS for exact cross-platform evidence. The backend/GUI and numerical solver limitations remain explicit.

### Local backend development

```sh
inf serve examples/backend/main.inf 8080 --route GET /health health text --max-requests 100
```

Loopback only, explicit typed routes, POST requires an environment-supplied bearer token. See [application guide](docs/lang/APPLICATIONS.md). This is not a production server. The science library adds nonlinear two-state shooting, a 1D wave stencil and rectangular 2D heat (404 fixed built-ins + 21 generic operations in the continuation; 551 tests passed each on Ubuntu, Windows and macOS in the pre-documentation build); see [scientific guide](docs/lang/SCIENCE.md).

## Download experimental host engine builds

New alpha.2 candidate release files are directly runnable installers: Windows x64 `infinite-windows-x64-setup.exe`, Linux x64 `infinite-linux-x64.run`, and macOS Apple Silicon `infinite-macos-arm64.command`, each with a SHA-256 checksum. Windows installs in `C:\infinite` and provides `uninstall.exe`; Unix installs under `~/.local/share/infinite`. Unix downloads may require `chmod +x`. Open the installed terminal launcher or use `inf shell`. Setup chooses one of eleven documentation locales and asks before installing the offline VSIX in a compatible editor. Existing directories are never overwritten. Native image generation does not require rustc; legacy Rust AOT still does. All host and independent installer checks are mandatory before the experimental prerelease is published. See [installation](docs/lang/INSTALL.md), [O‘zbekcha](docs/uz/START.md), [English](docs/en/START.md), [Русский](docs/ru/START.md), and [release engineering](docs/lang/RELEASE.md).

See [installation](docs/lang/INSTALL.md) for setup/uninstall, native toolchain checks, pinned packages and opt-in Linux isolation.

### Experimental developer tooling

See [Developer tools](docs/lang/DEVELOPER_TOOLS.md) for terminal breakpoints,
VS Code extension and LSP, typed recovery, parallel execution, mutable
array syntax, nominal classes/records, explicit file capabilities and trusted scalar C ABI integration.
See [class and recovery example](examples/classes.inf).

Package management: seven optional source libraries, explicit locked update/remove and hash-pinned static registries. See [projects](docs/lang/PROJECTS.md).

## INFINITE Build

```sh
inf build my_app -o my_app.infapp --engine auto
inf app-run my_app.infapp --no-open
```

Build bounded, launchable app directories with the shipped VM runtime, a custom local UI or the default monochrome output viewer; select Rust AOT explicitly when desired. See [BUILD](docs/lang/BUILD.md) and the [documentation index](docs/lang/README.md).

## Experimental direct native compiler and reactive UI

`inf build-direct examples/direct_scalar.inf -o scalar` emits an independent Linux x86-64 ELF for the supported scalar subset, without rustc. `inf ui-serve` starts a trusted local bearer-authenticated typed reactive UI. See [direct compiler and UI](docs/lang/DIRECT_UI.md); other native targets and native widgets are not yet supported.

## Cross-platform machine code and declarative UI checkpoint

Authored direct Windows x86-64 PE32+ and Apple Silicon AArch64 Mach-O object emitters; macOS executable linking uses platform SDK/linker, never rustc. Linux ELF retained. Added target selection, portable machine-image checks and host-execution conformance/error tests. Expanded transactional UI with bounded component tree, responsive browser widgets and explicit trusted HTML/CSS/SCSS/JS; optional tkinter/ttk and pywebview adapters use loopback only. See [Direct native and UI reference](docs/lang/DIRECT_UI.md). This checkpoint is experimental: strict CI and actual desktop interaction still need verification. Advanced allocation, wider typed machine-code IR, additional architectures, full native widget/accessibility implementation and production isolation are not represented as complete. Keep release gates unchanged.

## Native runtime-assisted AOT and Python-independent desktop candidate

The previous 28f6cea35dd7cde25eb0be755105561e1807a31a checkpoint passed exact PR workflow 52778283881 on Linux x64, Windows x64 and macOS ARM64: 597 tests per host, zero failures, strict fmt/Clippy and release builds. The main alpha.1 release commit is 69a400ba79ef5a8ec3b973e4464f476cbaa056f9; publication is still gated on its cancelled/retried macOS archive job. Never overwrite or skip that release.

Candidate alpha.2 adds `inf build-native`: host-specific runtime-assisted AOT emits actual x86-64/AArch64 machine blocks from optimized verified concrete IR into fixed RX slots of the precompiled runtime image. A bounded serialized IR data slot is read-only; launch decodes and independently verifies the IR and canonical code bytes before entry. The block callback uses the checked value ABI for all language concrete types and builtins, including strings, floats, vectors, bigint/decimal/rational/complex/matrix, arrays and nominal records, call frames and recovery. No runtime Rust compiler, assembler, guest source or VM dispatch loop. The value operations and per-instruction semantics are intentionally shared with the VM; this is not fully unboxed native code for every operation or a public ABI. macOS uses its platform ad-hoc signing tool after patching the host executable. Bare scalar `build-direct` and legacy Rust AOT/VM remain unchanged.

`inf ui-native` consumes the same validated declarative model directly, using system GTK3, Win32 or AppKit controls without Python, HTTP or scripting. Responsive width-dependent layout, native text/input/button/progress controls, typed dispatch/rollback, bounded scrollable form and explicit smoke/describe commands. Browser assets, CSS/SCSS and prior optional WebView adapter remain available; native system toolkits/display are required, and platform accessibility and interactive WebView testing remain incomplete. Safety/resource limits retained. New cross-engine all-types conformance, malformed IR, native UI layout/rollback and real host-widget creation smoke tests are authored. New package verification requires native image and native UI smoke reports. Strict CI for this candidate is pending. Do not claim publication or unlimited resource guarantees.


## Alpha.2 developer state and much larger toolchain update

The new private state subsystem provides a hash-pinned, bounded offline package
cache, local redacted crash reports, explicit Windows-only native memory
minidumps, process-isolated shell, verified engine comparison and optimizer
inspection. Start with `inf paths --init`, `inf cache status`, `inf diagnostics
status`, `inf verify SOURCE --native` and `inf inspect SOURCE`. See
[State and diagnostics](docs/lang/STATE.md), [O‘zbekcha](docs/uz/STATE.md) and
[Русский](docs/ru/STATE.md). Installation remains fixed C:\infinite on Windows;
private mutable state uses the per-user data directory, preserved on uninstall.
Eight new libraries bring bundled leaf libraries to 20. No telemetry and no
automatic native-code cache. Windows dump creation is opt-in. New test/CI
coverage is required before the alpha.2 prerelease.
