# INFINITE v0.1.0-alpha.2

## New — v0.1.0-alpha.2

- Host-native runtime-assisted AOT for every concrete language type, with independently checked machine image and no runtime Rust compiler.
- Independent scalar ELF64, PE32+ and Apple Silicon Mach-O code generation; existing VM and Rust AOT remain.
- Native Win32, GTK3 and AppKit forms with typed transactional events, responsive width layout and no Python/HTTP.
- Directly runnable native installers, one selected documentation locale, consent-only offline editor extension and managed uninstall.
- Persistent isolated-command shell, IR inspection, AST/VM/native output verification and local redacted crash diagnostics.
- Hash-pinned offline package cache and eight additional bundled libraries (20 total); private state survives uninstall.

Run only trusted code, libraries and UI. Finite resource limits are not a security sandbox. Native programs have host privileges. The optional host filesystem/FFI bridge is explicit and for trusted hosts. No production multi-tenant server, mobile/WASM SDK or full ownership/lifetime checker; native widgets and editor GUI need further interactive accessibility and compatibility testing. Uninstall preserves unrecorded projects and private state. MIT permits use, modification and redistribution with notice; the software is provided as is, without warranty.

Download the installer and its SHA-256 from the same release. Compare the actual digest with the checksum before running it. Windows x64 installs at C:\infinite, with infinite.cmd and uninstall.exe; Linux x64 and macOS Apple Silicon use ~/.local/share/infinite and infinite.sh / uninstall. The Unix files may need chmod +x. Setup is a new installation: remove a previous managed installation first. Pick one documentation language; optional VSIX installation for VS Code, VSCodium or Cursor requires your consent. Use --yes --lang en --no-editor for a noninteractive setup. Linux native forms need GTK3 and a display. Installers are unsigned; macOS is not notarized. Follow your OS trust policy. The published alpha.2 installers contain the earlier start guides; the extended ten-language manuals are maintained online and included in subsequent installer builds. Run examples/ commands from the repository or installed toolchain root. Create personal projects outside it.

[Full guide](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [SHA-256 and installers](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2)
