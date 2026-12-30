# Direct native backend and reactive UI (experimental)

## Direct native compiler

```sh
inf build-direct examples/direct_scalar.inf -o scalar
./scalar
```

The compiler verifies and optimizes typed IR, lowers it directly into x86-64
machine instructions, resolves rel32 control-flow/call relocations and emits a
static ELF64 executable. It invokes no Rust compiler, assembler, linker, or
guest interpreter. INFINITE itself remains implemented in Rust. The generated
binary is Linux x86-64 only, regardless of the build host. Windows and macOS
can emit it, not execute it. PE/COFF, Mach-O, ARM64, public C ABI, dynamic
linking, debugger symbols and register allocation beyond fixed scratch
registers remain work.

Supported: int/bool/unit, locals and explicit moves, integer checked
arithmetic, comparisons and boolean operations, branches, loops, recursion,
scalar calls, numeric/bool print and return. All other IR (including strings,
floats, records, arrays, built-ins, recovery) is rejected before creating the
output. This is not a replacement for existing Rust AOT, which remains
available. The CLI's `build-direct` does not silently fall back to Rust.
The fixed register convention uses RAX return, stack arguments, RBP frame
pointer, RBX/R10/R11 for the three most-used local slots (callee-preserved, other slots compact stack-spilled), R12 output address, R13 length, R14 remaining frame budget, and R15
remaining optimized IR instruction budget. It is a private ABI. Emitter
limits: 512 functions, 512 locals per function, 4096 instructions per function,
16384 total. Runtime checks 64 frames, 200000 steps, and 1 MiB buffered output;
overflow, divide/remainder by zero, quota violations exit nonzero with a
generic diagnostic. No source-level native diagnostics yet. Executable is
non-PIE, RX load segment and non-executable stack. It is not a sandbox.

`tools/direct_runtime_linux_x64.S` documents the embedded position-independent
helper code (Linux syscalls, integer/boolean text output and errors). Its
checked-in bytes avoid an assembler dependency at application build time.

## INFINITE reactive UI engine

```sh
# Set INFINITE_UI_TOKEN to your own 32–128 character random bearer token first.
inf ui-serve examples/ui_counter.inf 8080 int 0 view --token-env INFINITE_UI_TOKEN --event increment add int "Change counter"
```

Open http://127.0.0.1:8080, enter the token locally, connect, then enter an
integer and Apply. Each event uses an explicitly configured ID, handler,
input type and label. The source defines `fn view(state: int) -> string` and
`fn add(state: int, delta: int) -> int`. State persists within one local
session; the event returns the next state. If either handler or view fails
the state and rendered text remain unchanged.

State and event inputs support int/finite float/bool/string. Max 32 events,
4096 bytes per input, 65536 bytes per string state and view result. The view
is plain text, not HTML. Browser-native semantic controls, responsive CSS,
visible focus, live status, and reduced-motion respect are bundled. The fixed
JavaScript sends same-origin bearer-authenticated requests and renders with
textContent; credentials are not placed in URLs or storage. The HTTP parser
continues to enforce exact Host, origin/site constraints, loopback binding,
bounded framing/timeouts, no-store and disabled framing. No arbitrary file
serving, guest-supplied HTML/JS, unauthenticated state mutations, or
request-selected export names. Do not expose publicly.

Existing `web-build` remains the static HTML/CSS/SCSS/JS pipeline; Sass needs an
explicit local tool. This first reactive browser bridge is not arbitrary
custom HTML binding, integrated SCSS compilation, OS-native widgets,
embedded WebView, a game engine, multi-user state isolation or production
sandbox. Future phases should add a bounded declarative component tree, typed
layout and event bindings, controlled custom assets, native platform adapters,
WebView IPC, animations and accessibility testing.
