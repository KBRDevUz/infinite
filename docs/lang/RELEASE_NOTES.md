# INFINITE v0.1.0-alpha.2.1

## New — v0.1.0-alpha.2.1

- Setup and uninstaller interface in all eleven languages, with local confirmation responses and readable paths.
- Explicit in-place upgrade and repair of managed files, staged backup, rollback and interrupted-update recovery; projects and private state remain.
- Cursor aliases are deduplicated; consented extension updates use --force, bounded execution and localized results.
- New INFINITE file and extension icons, syntax highlighting, optional light/dark themes and code snippets.
- Editor navigation, scope-aware lexical completion, hover, signature help, document symbols, project checks and explicit compiler commands.

Run only trusted code, libraries and UI. Finite resource limits are not a security sandbox. Native programs have host privileges. The optional host filesystem/FFI bridge is explicit and for trusted hosts. No production multi-tenant server, mobile/WASM SDK or full ownership/lifetime checker; native widgets and editor GUI need further interactive accessibility and compatibility testing. Uninstall preserves unrecorded projects and private state. MIT permits use, modification and redistribution with notice; the software is provided as is, without warranty.

Download the installer and its SHA-256 from the same release. Compare the actual digest with the checksum before running it. Windows x64 installs at C:\infinite, with infinite.cmd and uninstall.exe; Linux x64 and macOS Apple Silicon use ~/.local/share/infinite and infinite.sh / uninstall. The Unix files may need chmod +x. To upgrade, close running INFINITE programs and launch the new installer; confirm replacement of managed files. Unattended upgrade: --yes --upgrade --lang en --no-editor. After an interrupted upgrade, close other setup processes first and run --yes --recover --lang en. Unrecognized folders and unrelated files are not overwritten. Pick one documentation language; optional VSIX installation for VS Code, VSCodium or Cursor requires your consent. Use --yes --lang en --no-editor for a noninteractive setup. Linux native forms need GTK3 and a display. Installers are unsigned; macOS is not notarized. Follow your OS trust policy. Alpha.2.1 includes ten full localized manuals and a Japanese start guide. The selected locale is remembered by uninstall; editor extension updates require separate consent. Run examples/ commands from the repository or installed toolchain root. Create personal projects outside it.

[Full guide](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [SHA-256 and installers](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1)
