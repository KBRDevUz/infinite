# INFINITE — Quick start

INFINITE is an experimental programming language and Rust-based toolchain for learning, scientific computation, local tools and small applications. It has a static checker, multiple execution engines and a built-in scientific library. Alpha releases may change behavior; use trusted local code. Breaking source filename migration: .infy is the primary extension, .infinite is equivalent, and .inf is rejected. Rename files and update inf.toml entries. This version is a development candidate until its release is published; existing Alpha 2.1.1 binaries use the old format.

Download the installer and its SHA-256 from the same release. Compare the actual digest with the checksum before running it. Windows x64 installs at %LOCALAPPDATA%\Programs\INFINITE, with infinite.cmd and uninstall.exe; Linux x64 and macOS Apple Silicon use ~/.local/share/infinite and infinite.sh / uninstall. The Unix files may need chmod +x. To upgrade, close running INFINITE programs and launch the new installer; confirm replacement of managed files. Unattended upgrade: --yes --upgrade --lang en --no-editor. After an interrupted upgrade, close other setup processes first and run --yes --recover --lang en. Unrecognized folders and unrelated files are not overwritten. Pick one documentation language; optional VSIX installation for VS Code, VSCodium or Cursor requires your consent. Use --yes --lang en --no-editor for a noninteractive setup. Linux native forms need GTK3 and a display. Installers are unsigned; macOS is not notarized. Follow your OS trust policy. Alpha.2.1.1 includes ten full localized manuals and a Japanese start guide. The selected locale is remembered by uninstall; editor extension updates require separate consent. Run examples/ commands from the repository or installed toolchain root. Create personal projects outside it. Choose the installation folder with --dir PATH. Windows defaults to a per-user Programs folder and recognizes a managed legacy C:\infinite install. Eight separate editor releases: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs and Notepad++. Setup downloads only a consented, pinned package; the first three use the VSIX CLI, others require manual activation.

| OS | Download | Checksums |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.2/infinite-macos-arm64.command.sha256) |

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

inf shell keeps a parent console alive after a child command fails; use pwd, cd and exit. doctor reports toolchain availability; inspect reports actual IR transformations, verify compares AST/raw/optimized and optional native output. debug provides breakpoints and stepping; optional Python LSP is single-file and the shipped VSIX is not a Marketplace release. Private state is separate: Windows %LOCALAPPDATA%\INFINITE-data, Linux $XDG_STATE_HOME/infinite or ~/.local/state/infinite, macOS ~/Library/Application Support/INFINITE. Cache modes online, offline, refresh and off use exact pins, not executable caching. Cache target 64 MiB/256 objects. Local reports redact panic contents; Windows minidumps are explicit opt-in and can contain private data. No telemetry; uninstall preserves state. Clear managed data only intentionally. New INFINITE file and extension icons, syntax highlighting, optional light/dark themes and code snippets. Editor navigation, scope-aware lexical completion, hover, signature help, document symbols, project checks and explicit compiler commands. Eight separate editor releases: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs and Notepad++. Setup downloads only a consented, pinned package; the first three use the VSIX CLI, others require manual activation. Use inf update check, inf update download EXISTING-DIRECTORY, and inf menu. Updates are verified downloads, not automatic execution; terminal progress uses colored Braille frames only in interactive terminals.

[Documentation](GUIDE.md) · [New](NEW.md) · [Existing systems](SYSTEMS.md)
