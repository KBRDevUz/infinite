# Security

The experimental interpreter is **not sandboxed** and should not run untrusted source in shared multi-user services. Do not expose arbitrary `inf run` execution through a public web endpoint. Future runtimes need input validation, resource quotas, filesystem boundaries and isolated execution. Never commit secrets. Report security vulnerabilities privately.

## Opt-in isolated execution

Linux `inf sandbox file.inf` uses bubblewrap namespaces (no network or home
directory), prlimit (address space and CPU) and timeout (wall clock). It fails
closed if the utilities, privileges or namespaces are unavailable. Regular
run/build/serve remain trusted-local commands. Do not expose them to untrusted
public input. This wrapper is not yet an audited production sandbox.

HTTPS packages require independent SHA-256 pins for their manifest and source;
curl does not follow redirects or execute downloaded code. Review source and
publisher before installation. No third-party build scripts or binary plugins.

Application bundles are trusted local code. Their input limit is not a sandbox. Custom UI assets are trusted HTML/JS, and native app mode executes the generated binary with host privileges. Do not launch untrusted bundles; no ambient host permissions are granted to guest INFINITE source.
