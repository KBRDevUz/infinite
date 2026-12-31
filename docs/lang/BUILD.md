# INFINITE Build — small application bundles

The current INFINITE runtime is implemented in Rust. The default application
builder packages the checked optimized VM and does not invoke rustc for a new
app. This is not yet self-hosting or an independent native code generator.

## Select the engine

```sh
inf build main.infy -o hello.infapp
inf build my_project -o app.infapp --engine auto
inf build my_project -o app.infapp --engine infinite
inf build my_project -o app-rust.infapp --engine rust
inf build main.infy -o hello.exe
```

A .infapp output or explicit options select a launchable directory. The old
standalone executable command without app options uses Rust AOT as before.
Auto selects the checked INFINITE VM; Rust is explicit, not a blind fallback
on syntax or type errors. Runtime-only bundles work without rustc installed.
Rust mode needs host rustc and uses the checked native backend. Both are
host-specific, not cross-platform executables.

## Select the UI

- `--ui auto` (default): preserve a sibling/project `ui/index.html` and its
  accepted local UI assets; otherwise select a valid sibling/project `ui/native.conf` (Rust AOT), or generate an INFINITE black-and-white
  output viewer, including light/dark system appearance.
- `--ui native`: compile the declarative view and typed handlers into the Rust executable using `ui/native.conf`; see [Native UI](NATIVE_UI.md).
- `--ui monochrome`: force the default viewer.
- `--ui none`: terminal output only.

Run `run.cmd` on Windows or `./run.sh` on Linux/macOS. Alternatively run
`inf app-run app.infapp --no-open` for automation. The app executes its
checked code, prints output and writes escaped HTML to
`ui/infinite-result.html` before opening `ui/index.html` in the browser.
Custom UI can link or iframe this generated result; HTML/CSS/JS are preserved
as-is. For web/output modes, this is a local output viewer, not native widgets, a live event
bridge, WebView integration, or a general-purpose UI/game compiler.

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

Separate `inf build-direct INPUT -o OUTPUT` emits Linux x86-64 ELF without rustc. See [DIRECT_UI](DIRECT_UI.md). Legacy Rust AOT and VM bundle modes are unchanged.

See [direct native targets and declarative UI](DIRECT_UI.md) for the experimental machine-code, component, asset, and desktop adapter commands.

See [runtime-assisted AOT and Python-independent native UI](DIRECT_UI.md) for `build-native` and `ui-native`. The former supports all concrete language types via a checked value ABI; the latter uses native OS widgets without Python.

## Verified project build
```sh
inf build-project demo -o demo-build --profile release --backend native
inf verify-build demo-build
```
Use `--profile debug` for raw verified IR or `--backend direct` for supported scalar IR, with optional `--target linux-x86_64|windows-x86_64|macos-aarch64`. `--backend rust` is an explicit legacy choice. A new output directory and artifact receipt prevent silent overwrite. Runtime-assisted native compilation remains necessary for complex objects; a general unboxed compiler optimizer is not yet implemented.

The 12 original example source files at tag v0.1.0-alpha.1 (commit 69a400ba79ef5a8ec3b973e4464f476cbaa056f9) are byte-identical in this candidate. Packaged compatibility checks compile them (including the original project) and compare AST/raw/optimized output for eight standalone examples. This is not a guarantee for every third-party alpha.1 program.
