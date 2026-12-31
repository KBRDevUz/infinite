# Security

The experimental interpreter is **not sandboxed** and should not run untrusted source in shared multi-user services. Do not expose arbitrary `inf run` execution through a public web endpoint. Future runtimes need input validation, resource quotas, filesystem boundaries and isolated execution. Never commit secrets. Report security vulnerabilities privately.

## Opt-in isolated execution

Linux `inf sandbox file.infy` uses bubblewrap namespaces (no network or home
directory), prlimit (address space and CPU) and timeout (wall clock). It fails
closed if the utilities, privileges or namespaces are unavailable. Regular
run/build/serve remain trusted-local commands. Do not expose them to untrusted
public input. This wrapper is not yet an audited production sandbox.

HTTPS packages require independent SHA-256 pins for their manifest and source;
curl does not follow redirects or execute downloaded code. Review source and
publisher before installation. No third-party build scripts or binary plugins.

Application bundles are trusted local code. Their input limit is not a sandbox. Custom UI assets are trusted HTML/JS, and native app mode executes the generated binary with host privileges. Do not launch untrusted bundles; no ambient host permissions are granted to guest INFINITE source.

## Mutable state and diagnostics

Only hash-pinned remote bytes are cached; the external pin is checked on every
hit, and offline mode never attempts transport. Cache is not trusted compiler
IR and never contains generated executable images. Managed directories reject
direct symlinks/reparse points and clear/prune remove recognized regular files
only. Same-user concurrent modification is not a sandbox boundary. Keep
private state in a user-owned location. Crash text omits raw panic payload,
source, args and environment values. Native memory snapshots are Windows-only,
explicitly opt-in, sensitive, and never uploaded automatically. See STATE.md.

Cache maintenance rejects recognized non-regular entries during verification; abandoned, recognized pending publication files older than 24 hours are pruned, while recent writers and unrelated files are preserved. Invalid Unicode cache-mode values fail closed.
