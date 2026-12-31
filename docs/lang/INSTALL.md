# INFINITE installation (alpha.2)

Download the installer for your host and its .sha256 file from GitHub Releases.
Verify the SHA-256 before execution; no externally distributed ZIP/tar extraction.

| Platform | Installer | Installation | Removal |
|---|---|---|---|
| Windows x64 | infinite-windows-x64-setup.exe | C:\infinite | uninstall.exe |
| Linux x64 | infinite-linux-x64.run | ~/.local/share/infinite | uninstall |
| macOS ARM64 | infinite-macos-arm64.command | ~/.local/share/infinite | uninstall |

Windows: run setup.exe, select a locale and confirm the fixed destination.
No arbitrary path or in-place overwrite. Use the current account; if the OS
denies access to C:\, setup reports that error. Run infinite.cmd or inf shell;
errors do not close the command prompt. The user PATH is registered when possible.

Linux/macOS: downloads may require chmod +x. Launch the .run/.command file or
execute it from a terminal. The macOS launcher preserves the original native
Mach-O executable, which is not notarized. Follow the operating system's
normal trust policy; verify checksums and do not disable security controls.

Choose en, uz, ru, zh, es, hi, ar, fr, pt, de or ja. The installer defaults
to the detected OS language, falling back to English. Only one docs/<locale>
is installed. The canonical detailed reference is in English; Uzbek also
includes the earlier guide and error reference. Published alpha.2 installers include earlier start guides. The repository now maintains extended user guides for ten languages under docs/<locale>/GUIDE.md, with Japanese retained as an additional start guide; subsequent installers package the extended guides. The signature-level technical catalog remains canonical in English.

Setup detects VS Code, VSCodium and Cursor CLI candidates and asks for
permission to install the bundled offline VSIX. Other editors do not get
an unsupported extension. Silent setup: --yes --lang uz --no-editor.
Actual editor installation needs the editor's compatible CLI; no automatic
editor download. Extensions already installed by consent remain after uninstall.

The fixed root is new-install only: uninstall the preceding managed version
first. Uninstall removes only recorded payload files and its own PATH
registration, preserving unrecorded project files. On Windows a temporary
native worker removes the locked uninstaller after the launcher exits.
Windows removal may take several seconds; the temporary executable can remain
in the user's temporary directory.

Root contains the CLI and terminal/uninstall launchers, scripts/, examples/,
packages/, language-specific docs/, editors/, tools/ and the MIT LICENSE.
No root README is required. Scripts implement actual workflows; do not inflate
scripts to an arbitrary size. `inf build-native` needs no rustc. Legacy
`inf build` Rust AOT requires rustc, optional editor LSP currently uses Python.
GTK3 and a display are necessary for Linux native desktop.

```sh
inf doctor
inf shell
inf new demo
inf check demo
inf run-opt demo
inf pkg list
inf pkg builtin demo physicsx
inf build-native demo -o demo-native
```

This is experimental; not a signed/notarized installer or public security sandbox.

Installer follow-up adds a detached Windows removal worker with a temporary progress log and collision-resistant temp name, native editor executable discovery, actual fake-editor consent/decline smoke on every installer, negative probability tests on AST/VM/optimized/native, and Unix PATH-link removal checks. These checks must pass on the exact release candidate; actual VS Code GUI installation remains unverified.


Setup creates private cache/ and crashdumps/ directories outside the immutable
toolchain folder. Use `inf paths` to view their precise location. Windows state
defaults to %LOCALAPPDATA%\INFINITE-data; other hosts use the user's standard
state directory. Uninstall retains both directories so upgrades remain possible.
Use `inf cache clear --yes` or `inf diagnostics clear --yes` only if you want
to erase the corresponding managed data. See [STATE](STATE.md). The terminal
now dispatches commands into separate INFINITE child processes.
