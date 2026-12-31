# Developer tools and host capabilities (experimental)

These are additive changes to the alpha.1 source grammar. No existing
signature was intentionally removed. Versioned prereleases follow [RELEASE](RELEASE.md).

## Debug and editor

Run `inf debug examples/hello.inf`. Commands: `break LINE`, `clear LINE`,
`clear-all`, `step` (next source line), `next` (step over), `stepi` (one IR
instruction), `locals`, `stack`, `continue`, `quit`. Execution uses the
checked, unoptimized IR so source positions and actual frame slots are
available. Output is buffered until successful completion; displayed slots
include out-of-scope/uninitialized/moved storage, not a full lexical evaluator.
Source-line stops in a one-line loop may require instruction stepping.

VS Code: open the shipped `editors/vscode` directory in VS Code and press F5
to launch an extension development host. Set `infinite.executable` to the
installed CLI path if it is not on PATH. Open a single .inf file and use
language diagnostics, builtin completion, hover, launch debug type
`infinite`, breakpoints, stack/locals, step/continue. The installer also bundles an offline VSIX and asks before installing it into a compatible editor. Host package tests exercise consent/decline with a fake editor; actual GUI integration remains unverified. This is not a published Marketplace extension.

Other editors can launch `python tools/infinite_lsp.py --inf /path/to/inf`
using stdio JSON-RPC. Single-file diagnostics use the real checker;
completions are catalog/lexical, not a scope-aware type-inference database.
No editor-triggered program execution occurs. Project-aware analysis and
native debugging are future work.

## Recovery and concurrency

```inf
fn main() {
    print(try.int.div(9, 0, 42));
    print(try.math.sqrt(-1.0, 0.0));
    let a = matrix.identity(2);
    print(parallel.matrix_mul(a, a, 2));
    let mut numbers = array.new::<int>(2, 3);
    numbers[0] = numbers[1] + 10;
    print(numbers[0]);
}
```

`try.<fixed-builtin>(arguments..., fallback)` is typed; the fallback is
evaluated eagerly. Only errors from the invoked builtin are rescued, never
argument evaluation, quota exhaustion, arbitrary operators, or user-function
exceptions. This older form remains available. General typed recovery is now described in [LANGUAGE](LANGUAGE.md); it does not introduce a first-class Result<T,E>.
`parallel.matrix_mul` accepts 1–8 scoped OS workers. `inf parallel FILE
EXPORT WORKERS INT...` runs independent invocations of a unary int export
in a bounded pool. Independent results are returned in input order; each
invocation has its own VM budgets. No shared mutable state, user-defined
thread launch, channels, or async/await yet.
Index read/assignment is supported on homogeneous `array<T>`; assignment
requires `let mut`, checks bounds and types and rebinds a value (aliases
retain their old values). See the nominal record/class section in LANGUAGE for heterogeneous fields.

## Trusted host filesystem bridge

`inf fs ROOT list .` returns sorted JSON names; `inf fs ROOT text file.txt`
reads UTF-8; `inf fs ROOT hex bin.dat` reads bounded bytes as hex.
`inf file-run FILE EXPORT ROOT text file.txt` passes content to a typed
single-string export. Absolute child paths, parent traversal, canonicalized
escapes, nonregular files, oversized input and invalid UTF-8 are rejected.
The root must be controlled by the caller: concurrent path replacement is
not protected against. Explicit host commands `inf fs ROOT stat PATH`,
`inf fs ROOT mkdir NEW_DIR` and `inf file-write FILE EXPORT ROOT NEW_FILE`
provide metadata, new directory creation and exclusive new UTF-8 file creation
from a zero-argument string-returning export. No overwrite or deletion;
a failed I/O operation may leave a partial new file. No direct guest file
access, process spawning or registry permissions.

## Trusted C ABI bridge

`inf ffi-run FILE EXPORT --trust-native ABSOLUTE_LIBRARY SYMBOL i64 21`
calls a trusted native library with exactly `int64_t SYMBOL(int64_t)` and
passes the scalar result to a matching INFINITE export. `f64` supports
exactly `double SYMBOL(double)`. On Windows supply a .dll, on Linux .so,
on macOS .dylib. No pointers, structs, variadic arguments or automatic C++
name mangling. Libraries execute native code with host privileges; library
initialization, dependencies and the exact C ABI must be trusted. Wrong
signatures may crash or cause undefined behavior. Do not run untrusted
libraries. Ordinary INFINITE and the sandbox command never load these.

## Compatibility

Existing syntax/API is retained and new syntax uses existing tokens. CI
compares parser/checker, AST, IR, optimized IR and emitted native outputs.
The generated reference is checked against the live catalog. Alpha releases
can still have breaking changes; record any intentional change and add a
migration example before release. Nominal flat records and classes with explicitly typed methods are now present.
Interfaces, inheritance, dynamic dispatch, nested records and full borrowing remain open.
The Rust parser API now returns a Program struct with functions and records;
IR Module has a record table. Alpha source compatibility is preserved except
contextual grammar additions (e.g. try followed by a brace).

The [build guide](BUILD.md) describes VM-backed application bundles and native Rust selection.

## Cache, diagnostics and verified execution

See [STATE](STATE.md) for `inf paths`, hash-pinned offline package cache,
local crash reports, optional Windows minidumps, `inf inspect`, `inf verify`,
`inf supervise` and process-isolated shell. The CLI reports exact verified
output hashes and actual optimizer counters, not speculative benchmarks.
