# INFINITE Build — small application bundles

The default application compiler emits verified optimized INFINITE IR and links
it into the installed precompiled runtime. No Rust compiler, Cargo, browser or
external language toolchain is invoked for a native UI build. The toolchain
itself is still implemented in Rust; self-hosting is future work.

## Build and run

```sh
inf build examples/desktop/calculator/main.infy -o calculator.exe --ui native
inf build examples/desktop/block-shift/main.infy -o block-shift --ui native
inf build examples/desktop/typing-practice/main.infy -o typing-practice --ui native
inf build main.infy -o app.infapp --engine infinite --ui native
inf build main.infy -o app-rust.infapp --engine rust --ui native
```

Use .exe on Windows and an executable filename on Linux or macOS. Build on the
destination OS and architecture. A single native GUI executable embeds verified
IR, UI configuration and a dedicated minimal GUI host; no source/config or installed INFINITE
is required to run it. A native .infapp bundle no longer stores a second copy of the CLI. Linux needs GTK3 and a graphical session; Apple Silicon macOS builds use local ad-hoc code signing, not notarization. For native UI,
`--describe`, `--smoke` and `--events ID VALUE ...` support automation.
Build progress uses actual completed-stage counts (not estimated duration percentages).
When interactive, an external Rust compiler silent for 90 seconds may open
a separate native window asking whether to keep waiting or cancel that
compiler. Continuing or closing the confirmation keeps the build running.
Set INFINITE_BUILD_WATCH=off to disable it. INFINITE_LANG=uz or ru selects
the confirmation language; otherwise the OS locale or English is used.
This is not a GPU/CPU temperature sensor or a system-wide hang detector.

The optional Rust AOT backend still invokes host rustc. For CLI-only standalone
programs the default uses the runtime-assisted native backend.

## Select the UI

- `--ui auto`: an existing local web UI remains available in .infapp directory
  mode; otherwise a valid ui/native.conf selects native UI.
- `--ui native`: native OS widgets and checked INFINITE handlers, no CSS parser.
- `--ui monochrome`: explicit browser-based output viewer in .infapp mode.
- `--ui none`: terminal output only.
- `--engine rust`: explicit legacy Rust AOT, not an automatic error fallback.

Run the native executable directly or launch a .infapp using its run.cmd or
run.sh. Web/output bundles still produce escaped HTML and open the browser;
they are not native components. See [Native UI](NATIVE_UI.md) and the
[desktop examples](../../examples/desktop/README.md).

## Limits and safety

The app builder supports a single .infy file or checked, locked .infy project.
The aggregate manifest/source/lock and input UI asset bytes must be at most
5,000,000 bytes. Existing individual source (1 MiB), token, graph and
runtime bounds also apply. It copies only declared project files, not
arbitrary files such as .env or target/. The UI subtree accepts at most 256
local portable files (HTML, CSS, JS, JSON, text, common images/fonts); no
symlinks, binaries, or unsupported assets. The generated runtime and output
are not counted towards the input limit. Build never executes program code
or overwrites an existing destination.

`--kind app` is default. `--kind game` and `--kind large` refuse the
small-app build and recommend Rust. There is no reliable automatic semantic
classification of arbitrary games. Invalid or unsupported source is rejected,
not automatically executed or handed to Rust. For large native applications
or games, use a dedicated Rust workflow.

Trust the local source and UI. The app builder is not a security sandbox;
native mode executes the generated binary with host privileges. No browser
network service is started. Do not open bundles from untrusted parties.

## Direct native experimental subset

Separate `inf build-direct INPUT -o OUTPUT` emits Linux x86-64 ELF without rustc. See [DIRECT_UI](DIRECT_UI.md). Legacy Rust AOT remains opt-in.

See [direct native targets and declarative UI](DIRECT_UI.md) for the experimental machine-code, component, asset, and desktop adapter commands.

See [runtime-assisted AOT and Python-independent native UI](DIRECT_UI.md) for `build-native` and `ui-native`. The former supports all concrete language types via a checked value ABI; the latter uses native OS widgets without Python.

## Verified project build
```sh
inf build-project demo -o demo-build --profile release --backend native
inf verify-build demo-build
```
Use `--profile debug` for raw verified IR or `--backend direct` for supported scalar IR, with optional `--target linux-x86_64|windows-x86_64|macos-aarch64`. `--backend rust` is an explicit legacy choice. A new output directory and artifact receipt prevent silent overwrite. Runtime-assisted native compilation remains necessary for complex objects; a general unboxed compiler optimizer is not yet implemented.

The 12 original example source files at tag v0.1.0-alpha.1 (commit 69a400ba79ef5a8ec3b973e4464f476cbaa056f9) are byte-identical in this candidate. Packaged compatibility checks compile them (including the original project) and compare AST/raw/optimized output for eight standalone examples. This is not a guarantee for every third-party alpha.1 program.
