# INFINITE 0.1.0-alpha.1 — first experimental prerelease

Original typed programming language for learning, numerical work and trusted
small local applications. Not a stable release or production sandbox.

## Included

- Windows x64, Linux x64 and macOS ARM64 host toolchains; one unified CLI
  payload, setup/uninstall scripts, source examples and documentation.
- AST interpreter, verified IR VM, optimized IR VM, and host-native Rust AOT.
- New .infapp build mode: VM engine by default (no per-project rustc),
  explicit Rust engine, 5 MB aggregate source/UI limit, locked projects,
  preserved local UI or monochrome browser output viewer.
- 405 fixed builtins + 21 generic operations (426 named operations); seven
  optional packages adding 28 functions. Bigint, decimal, matrix, rational,
  complex, arrays, nominal records/classes, typed recovery and throw.
- Exact-version pinned HTTPS catalogs, explicit package update/remove,
  debugger, LSP/VS Code extension, bounded parallel helpers, explicit
  trusted file and native ABI bridges.
- Complete [language documentation](https://github.com/KBRDevUz/infinite/tree/v0.1.0-alpha.1/docs/lang),
  Uzbek guide, API reference and tested examples.

## Installation

Download the matching archive and SHA-256 file from this release. Extract it
and run setup.cmd on Windows or sh setup.sh on Linux/macOS. Uninstall scripts
are included. Only the installer payload is compiled; native smoke test
executables are not distributed. Rust is needed for native builds, not the
default VM app bundle. Archives are unsigned.

## Limitations

No independent native compiler yet, full borrow/lifetime checker, async/await,
inheritance/interface/trait, production isolation, native widget/game toolkit,
central published package registry or remote transitive version resolution.
UI output is a local browser viewer; large apps and declared games should use
a dedicated Rust workflow. Only verified host architectures are included.
