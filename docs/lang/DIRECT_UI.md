# Direct native backend and reactive UI (experimental)

## Independent machine-code generation

```sh
inf build-direct examples/direct_scalar.infy -o scalar --target linux-x86_64
inf build-direct examples/direct_scalar.infy -o scalar.exe --target windows-x86_64
inf build-direct examples/direct_scalar.infy -o scalar --target macos-aarch64
inf emit-direct-object examples/direct_scalar.infy -o scalar.o
```

Default target follows the supported host. Linux x64 produces ELF64 and Windows
x64 produces PE32+ directly, without rustc, an assembler, a linker or a guest
interpreter. Windows uses three Kernel32 imports for console output/exit.
Apple Silicon code generation emits actual AArch64 instructions and relocatable
Mach-O machine objects; executable linkage requires the local Apple macOS SDK
and system linker (not rustc). Cross-host Mach-O object output is supported.
These are explicit targets, not an assertion of support for all architectures.

The verified, optimized scalar IR subset supports int/bool/unit, locals,
checked integer arithmetic, comparisons, branches, loops, recursive scalar
calls, printing and return. Other types/operations are rejected before output.
The previous Rust AOT and VM remain available. A deterministic hot-local
allocator assigns three preserved registers and spills the rest. ARM64 uses
three preserved local registers and aligned stack spills; calling convention is
private, not public C ABI. Executable memory is not writable; bounded instruction,
frame, output and compile-time budgets remain. No overwrite of an existing file.
These are not security sandboxes. No floating-point machine code, general
liveness allocator, public FFI, debug symbols, Windows ARM64, Linux ARM64 or
Intel macOS support is claimed.

## Declarative reactive UI

Set INFINITE_UI_TOKEN to a cryptographically random 32–128 character bearer
token in your environment. Then run:

```sh
inf ui-serve examples/ui_tree.infy 8080 int 0 view --token-env INFINITE_UI_TOKEN --event increment add int "Change counter" --layout tree
```

Open http://127.0.0.1:8080, enter the token, and Connect. The view returns a
bounded tree in the INFINITE language, starting with `INFINITE-UI 1`.
Groups: row, inline (content-sized buttons and badges), column, grid, card; end closes a group. Leaf nodes are
heading, text, badge, progress (0..100), action (allowlisted event ID),
and divider. Leaf data follows a tab. Text is data, not executable HTML.
The handler receives state and typed input and returns next state; invalid
handlers/views roll back atomically. A maximum of 128 nodes and eight nesting
levels are accepted. The default browser renderer uses semantic HTML, responsive
CSS, reduced-motion handling and visible focus; accessibility certification
requires interactive assistive-technology tests.

Optional trusted local integration: `--html page.html --style theme.css
--script app.js`. SCSS requires `--style theme.scss --sass /path/to/sass`.
Custom HTML must include its chosen controls/scripts and is trusted by the
operator. Fixed routes /app.css, /app.js, /custom.js are snapshotted local assets;
never arbitrary filesystem access. Use same-origin bearer requests to /state and
POST /event/<id>. Existing plain-text UI is retained when --layout is omitted.

Optional desktop hosts in a second terminal (choose an explicitly installed
trusted Python interpreter):

```sh
inf ui-window 8080 --mode tk --python /path/to/python --token-env INFINITE_UI_TOKEN
inf ui-window 8080 --mode webview --python /path/to/python --token-env INFINITE_UI_TOKEN
```

Tk renders the same tree as desktop-themed components using tkinter/ttk.
WebView uses an explicitly preinstalled pywebview and the host's platform
renderer; no privileged JavaScript API is injected. The adapter does not
install dependencies. Tk/pywebview/display availability depends on the host.
Browser and desktop must connect to loopback; this bridge is for trusted local
single-user apps only, not public deployment or untrusted custom scripts.
The bridge uses exact Host/origin checks, explicit bearer auth, finite payloads,
no credentials in URLs/storage, fixed routes and no arbitrary remote handler
selection. Desktop proxy/redirects are disabled for authenticated requests.
Rich native widgets, layout accessibility audits, animation timelines and
production sandbox isolation remain beyond this experimental checkpoint.

## Runtime-assisted native executable: all concrete language types

```sh
inf build-native examples/native_full.infy -o app.exe
```

Use the appropriate file name for the host (Windows .exe, Linux/macOS without
an extension). The installed INFINITE runtime supplies precompiled checked
value operations. Unlike scalar `build-direct`, this host-only AOT mode
supports concrete language types through a runtime ABI. The generated
native blocks are embedded in a fixed executable region of a copy of the
host CLI, and a bounded, verified IR image in a read-only data region. Launch
checks the module and re-emits canonical machine code before branching into
the native blocks. No rustc, source compilation or external VM process is
needed. The helper dispatch shares checked value operations and call frames
with the VM, not a fully unboxed optimizer or native public ABI. macOS uses
ad-hoc signing with `/usr/bin/codesign`. This is not a sandbox, signature
trust system, or cross-host full type emitter. The original scalar native,
interpreter, VM and Rust AOT commands are retained.

## Python-independent native desktop window

```sh
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter" --width 400 --describe
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter" --smoke
```

Windows uses Win32 common controls; macOS uses AppKit; Linux uses its locally
installed GTK 3 system library and desktop display. No Python or HTTP server
is started. The width-dependent layout uses the same component tree and
transactional typed handlers as the browser. The window is a native form
that is recreated after each successful or rejected event; width is chosen
before construction. Native inputs validate the same int/finite float/bool/string
contract. The old optional Python adapters are not required for native widgets
or browser UI. Full native embedded WebView, richer controls, continuous
resize/animations, and thorough assistive-technology testing are not complete.

Native executable publication uses an exclusive hard link from a synced, closed temporary file in the destination directory. The filesystem must support hard links; existing destinations are not replaced.

Native layout now stacks action input/button vertically at narrow nested
widths and calculates wrapped height for labels and error/status messages.
Control characters in event labels are rejected before any native widget C
string conversion. These are bounded layout improvements, not continuous
resize, animation, or certified accessibility. `inf verify ... --native`
compares exact output against AST, raw IR and optimized IR.


For native Rust AOT executable packaging, shared CSS tokens and Windows custom title bar, see [NATIVE_UI.md](NATIVE_UI.md). The tree also supports caption, callout and boolean-event button leaves.
