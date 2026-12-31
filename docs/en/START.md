# INFINITE — Quick start

INFINITE is an experimental programming language and Rust-based toolchain for learning, scientific computation, local tools and small applications. It has a static checker, multiple execution engines and a built-in scientific library. Alpha releases may change behavior; use trusted local code.

Download the installer and its SHA-256 from the same release. Compare the actual digest with the checksum before running it. Windows x64 installs at C:\infinite, with infinite.cmd and uninstall.exe; Linux x64 and macOS Apple Silicon use ~/.local/share/infinite and infinite.sh / uninstall. The Unix files may need chmod +x. Setup is a new installation: remove a previous managed installation first. Pick one documentation language; optional VSIX installation for VS Code, VSCodium or Cursor requires your consent. Use --yes --lang en --no-editor for a noninteractive setup. Linux native forms need GTK3 and a display. Installers are unsigned; macOS is not notarized. Follow your OS trust policy. The published alpha.2 installers contain the earlier start guides; the extended ten-language manuals are maintained online and included in subsequent installer builds. Run examples/ commands from the repository or installed toolchain root. Create personal projects outside it.

| OS | Download | Checksums |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2/infinite-macos-arm64.command.sha256) |

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

inf shell keeps a parent console alive after a child command fails; use pwd, cd and exit. doctor reports toolchain availability; inspect reports actual IR transformations, verify compares AST/raw/optimized and optional native output. debug provides breakpoints and stepping; optional Python LSP is single-file and the shipped VSIX is not a Marketplace release. Private state is separate: Windows %LOCALAPPDATA%\INFINITE-data, Linux $XDG_STATE_HOME/infinite or ~/.local/state/infinite, macOS ~/Library/Application Support/INFINITE. Cache modes online, offline, refresh and off use exact pins, not executable caching. Cache target 64 MiB/256 objects. Local reports redact panic contents; Windows minidumps are explicit opt-in and can contain private data. No telemetry; uninstall preserves state. Clear managed data only intentionally.

[Documentation](GUIDE.md) · [New](NEW.md) · [Existing systems](SYSTEMS.md)
