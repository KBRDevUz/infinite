# INFINITE ∞

**An original typed language. One toolchain, from source to native.**

INFINITE is an experimental programming language and Rust-based toolchain for learning, scientific computation, local tools and small applications. It has a static checker, multiple execution engines and a built-in scientific library. Alpha releases may change behavior; use trusted local code.

**v0.1.0-alpha.2.1 · Not a stable release**

[![ Download Windows x64 ](https://img.shields.io/badge/Windows%20x64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-windows-x64-setup.exe)
[![ Download Linux x64 ](https://img.shields.io/badge/Linux%20x64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-linux-x64.run)
[![ Download macOS ARM64 ](https://img.shields.io/badge/macOS%20ARM64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-macos-arm64.command)

| OS | Download | Checksums |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-macos-arm64.command.sha256) |

[All releases](https://github.com/KBRDevUz/infinite/releases) · [Star on GitHub](https://github.com/KBRDevUz/infinite) · [License](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [Report an issue](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — v0.1.0-alpha.2.1

- Setup and uninstaller interface in all eleven languages, with local confirmation responses and readable paths.
- Explicit in-place upgrade and repair of managed files, staged backup, rollback and interrupted-update recovery; projects and private state remain.
- Cursor aliases are deduplicated; consented extension updates use --force, bounded execution and localized results.
- New INFINITE file and extension icons, syntax highlighting, optional light/dark themes and code snippets.
- Editor navigation, scope-aware lexical completion, hover, signature help, document symbols, project checks and explicit compiler commands.

## Existing systems

- Static language checking, checked arithmetic, explicit generics, value semantics and move-flow checks.
- Bounded AST interpreter, stack VM, optimized IR, legacy host Rust AOT and small .infapp bundles.
- Scientific and general-purpose standard library, local packages, lockfiles and hash-pinned HTTPS catalogs.
- Local web assets and typed backend routes; debugger, VS Code extension, optional LSP and explicit host capabilities.

### v0.1.0-alpha.2

- Host-native runtime-assisted AOT for every concrete language type, with independently checked machine image and no runtime Rust compiler.
- Independent scalar ELF64, PE32+ and Apple Silicon Mach-O code generation; existing VM and Rust AOT remain.
- Native Win32, GTK3 and AppKit forms with typed transactional events, responsive width layout and no Python/HTTP.
- Directly runnable native installers, one selected documentation locale, consent-only offline editor extension and managed uninstall.
- Persistent isolated-command shell, IR inspection, AST/VM/native output verification and local redacted crash diagnostics.
- Hash-pinned offline package cache and eight additional bundled libraries (20 total); private state survives uninstall.

## Quick start

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## Documentation

- [Quick start](docs/en/START.md)
- [Documentation — Installation and removal / Language and types / Engines and native builds](docs/en/GUIDE.md)
- [New](docs/en/NEW.md)
- [Existing systems](docs/en/SYSTEMS.md)
- [Full technical reference (English, 426 API)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)
- [Release history](https://github.com/KBRDevUz/infinite/releases)

[Contributing](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md)

## License

[MIT License](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) © 2026 KBRDevUz and INFINITE contributors.
