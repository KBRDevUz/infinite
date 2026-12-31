# Private state, cache and crash diagnostics (alpha.2)

The program installation remains fixed at C:\infinite on Windows; mutable
data is separate by design. This lets a user remove or reinstall the toolchain
without deleting downloaded objects and diagnostic evidence.

| Host | Default state root |
|---|---|
| Windows | %LOCALAPPDATA%\INFINITE-data |
| Linux | $XDG_STATE_HOME/infinite, or ~/.local/state/infinite |
| macOS | ~/Library/Application Support/INFINITE |

Each root has cache/ and crashdumps/. Set INFINITE_STATE_DIR to an explicit
absolute, non-root directory to isolate a project or CI test. Setup initializes
both directories, and you can recreate them with `inf paths --init`.
The installed launcher still lives at C:\infinite on Windows. State is not
automatically removed by uninstall.

## Hash-pinned content cache

```sh
inf paths
inf cache status
inf cache list
inf cache verify
inf cache import registry.tsv EXPECTED_SHA256
inf cache prune
inf cache clear --yes
```

Remote registry snapshots, manifests and library source bytes use the cache.
A hit is accepted only if it matches the independently supplied exact SHA-256
pin and the caller's size limit. Cache entries are not executable native
images or authoritative compiler IR. No cached source is implicitly trusted.
The independent manifest and package identity checks remain in force.

INFINITE_CACHE_MODE controls downloads:
- online (default): use a matching cache object; otherwise bounded HTTPS.
- refresh: always fetch over verified HTTPS and refresh cached bytes.
- offline: never invoke curl; a missing, oversized or corrupted object fails.
- off: retain the old direct bounded HTTPS behavior, neither reading nor writing cache.

Cache objects are capped at 1 MiB, cache target 64 MiB/256 objects, with
30-day oldest-file pruning during insertion or an explicit prune. Concurrent
writers can temporarily exceed the target; subsequent writes prune again.
Writes use exclusive temporary files, sync, then a no-overwrite hard link.
If the filesystem lacks hard links, online downloading still works but the
cache may be unavailable. Unknown files and symlinks/reparse points are not
removed by cache cleanup. State is not a security boundary against another
process running as the same user; do not use shared writable state directories.

## Local crash diagnostics

```sh
inf diagnostics status
inf diagnostics report
inf diagnostics list
inf diagnostics show report-<id>.txt
inf diagnostics prune
inf diagnostics clear --yes
```

By default a Rust panic creates a bounded, redacted local report with version,
OS/architecture, timestamp, PID, panic source basename and line/column.
The raw panic message, environment, guest source, arguments, tokens and process
memory are not saved in the text report. The standard console panic behavior
is retained. INFINITE_CRASH_REPORTS=0 disables automatic report capture.

The process-isolated terminal and `inf supervise source.infy` also record
abnormal child exit codes/signals without logging stdout or source. Normal
validation errors (exit 1) are not labelled crashes. Reports are best effort:
power loss, process termination, filesystem failure and direct unhandled native
faults in an unsupervised executable may prevent capture.

On Windows only, `inf diagnostics dump --consent` writes a real
MiniDumpNormal snapshot of the current INFINITE process using DbgHelp.
INFINITE_MINIDUMP=1 explicitly opts in to best-effort snapshots during Rust
panics. This does not capture arbitrary processes and is not a replacement
for an out-of-process crash reporter. A memory dump can contain private strings
and memory addresses even in normal mode: keep it local and review before
sharing. Never transmit dumps automatically. Linux/macOS currently provide
text diagnostic reports and abnormal child status; native OS core files are
not automatically generated.

Text reports are small, dumps are rejected above 64 MiB after generation,
and the managed crash store targets 128 MiB/32 files with a 30-day prune.
Unknown files and links are preserved. Windows uninstall logs can remain in
the user's temporary directory. Uninstall leaves state intact on every host.

## Developer workflows

```sh
inf inspect examples/advanced.infy
inf verify examples/native_full.infy --native
inf supervise examples/hello.infy
inf shell
```

inspect reports actual typed IR counts and optimizer transformations.
verify runs AST, IR and optimized IR, with optional host-native generation
and execution, comparing exact stdout and reporting SHA-256. Temporary native
artifacts are removed after the test. Native verification runs trusted local
code only; it is not a security sandbox or performance benchmark.

The terminal starts a separate process for each command, preserving pwd,
cd, quoted paths and explicit exit. Errors do not close the parent console.
Piped commands do not pass their stdin to child processes. Commands are
limited to 64 KiB and malformed input is rejected without losing subsequent
commands.

Cache maintenance rejects recognized non-regular entries during verification; abandoned, recognized pending publication files older than 24 hours are pruned, while recent writers and unrelated files are preserved. Invalid Unicode cache-mode values fail closed.
