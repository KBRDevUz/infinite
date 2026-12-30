# INFINITE v0.1.0-alpha.2

Experimental prerelease candidate. This release adds host-native runtime-assisted AOT with checked full concrete IR value support; independent scalar ELF64/PE32+/Mach-O machine code remains. New Python-independent native desktop forms use Win32, GTK3 or AppKit and share typed transactional event state with the browser component renderer. The new native image and widget smoke tests are required in each host package, plus independent archive verification.

This is not a stable release, general unboxed optimizer, complete native widget toolkit, production sandbox, or notarized/signed distribution. macOS generated runtime-assisted executables are ad-hoc signed locally. Linux native UI requires installed GTK3 and a display. The existing interpreter, VM, Rust AOT and browser asset support remain.


Installer candidate: directly runnable Windows setup.exe, Linux .run and macOS .command instead of downloadable archives. Fixed C:\infinite on Windows; native uninstaller, isolated Unix installation, single-language documentation, optional consent-based VSIX, persistent terminal, 20 bundled libraries and practical helper scripts. Exact installer and strict three-host checks are required before publication.


Large developer experience expansion: state/cache/crashdumps, exact-pinned
offline HTTPS cache, redacted Rust panic and abnormal child exit reports,
opt-in Windows MiniDumpNormal, process-isolated persistent terminal, unified
native engine verification, optimizer inspection, native UI action stacking
and long diagnostic wrapping, eight additional libraries (20 total), and
new state/verification helper scripts. Private mutable state survives uninstall;
no telemetry. Linux/macOS do not automatically generate native core dumps.
