# INFINITE installation (alpha.2.1.3)

Download the installer for your host and its .sha256 file from GitHub Releases.
Verify the SHA-256 before execution; no externally distributed ZIP/tar extraction.

| Platform | Installer | Installation | Removal |
|---|---|---|---|
| Windows x64 | infinite-windows-x64-setup.exe | %LOCALAPPDATA%\Programs\INFINITE | uninstall.exe |
| Linux x64 | infinite-linux-x64.run | ~/.local/share/infinite | uninstall |
| macOS ARM64 | infinite-macos-arm64.command | ~/.local/share/infinite | uninstall |

Windows: run setup.exe, select a locale and choose the absolute installation folder at the prompt or pass `--dir PATH`.
Managed legacy C:\infinite installs are recognized. The default is per-user; permission errors are reported without elevation. Run infinite.cmd or inf shell;
errors do not close the command prompt. The user PATH is registered when possible.

Linux/macOS: downloads may require chmod +x. Launch the .run/.command file or
execute it from a terminal. The macOS launcher preserves the original native
Mach-O executable, which is not notarized. Follow the operating system's
normal trust policy; verify checksums and do not disable security controls.

Windows and Linux setup/uninstall default to the native INFINITE widget wizard. It reviews the selected path, language, operation and editor consent before mutation, then displays progress and the result. Use `--gui --web-gui` explicitly for the former browser wizard, or `--yes` for terminal automation. The native wizard requires a graphical session (GTK3 on Linux). Use `--gui --native-describe` or `--gui --native-smoke` to inspect without installing or removing files.

Choose en, uz, ru, zh, es, hi, ar, fr, pt, de or ja. The installer defaults
to the detected OS language, falling back to English. Only one docs/<locale>
is installed. The canonical detailed reference is in English; Uzbek also
includes the earlier guide and error reference. Alpha.2.1 packages extended user guides in ten languages under docs/<locale>/GUIDE.md; Japanese retains its start guide. Setup and uninstall interface are fully localized in all eleven choices, including native yes responses, prompts, progress labels, extension results and errors. Operating-system or compiler technical details may retain their original language. The signature-level technical catalog remains canonical in English.

Setup detects VS Code, VSCodium, Cursor, Sublime Text, Vim, Neovim, Emacs and Notepad++ candidates and asks for consent to download the independently released package. The registry pins the exact version, SHA-256 and byte size. The VSIX family uses --force to install/update; other detected editors receive verified files and manual activation instructions. Cursor aliases are grouped; editor diagnostics are not printed in setup. Silent setup: --yes --lang uz --no-editor.
Actual editor installation needs the editor's compatible CLI; no automatic
editor download. Extensions already installed by consent remain after uninstall.

Close running INFINITE programs before upgrading. Launch the new installer, choose
the language, and confirm the in-place update. Only files listed in the old
managed manifest are eligible for replacement; unrelated files and private
state are preserved. The installer prepares new files in a sibling transaction
directory, backs up old files, publishes with exclusive links, and restores the
old version on ordinary update failure. An unrelated file collision or unknown
installation is rejected; never delete the user's files to fix it. Same-version
reinstallation repairs managed files. The prior locale is replaced (unrecorded
files in that directory remain). For silent upgrade use:

```text
infinite-windows-x64-setup.exe --yes --upgrade --lang uz --no-editor
```

Use the corresponding .run/.command on Unix. An interrupted update may leave
.infinite-transaction and a sibling .infinite-update-* directory: keep them,
stop every other setup process, then run the new installer with
`--yes --recover --lang uz`. This completes cleanup or restores prior managed
files; if recovery detects conflicting changes it stops and reports the backup.
Do not delete the backup or lock manually. This is process-interruption recovery,
not a guarantee against arbitrary hardware/power/storage failure.

Uninstall removes only recorded payload files and its own PATH
registration, preserving unrecorded project files. On Windows a temporary
native worker removes the locked uninstaller after the launcher exits.
Windows removal may take several seconds; the temporary executable can remain
in the user's temporary directory.

Root contains the CLI and terminal/uninstall launchers, scripts/, examples/,
packages/, language-specific docs/, Extension/, tools/ and the MIT LICENSE.
No root README is required. Scripts implement actual workflows; do not inflate
scripts to an arbitrary size. `inf build-native` needs no rustc. Default `inf build` needs no rustc; explicit
`--engine rust` requires rustc, optional editor LSP currently uses Python.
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


## Update from the terminal

```sh
inf update check
inf update download /existing/download/directory
inf menu
inf compatibility examples/hello.infy
```

Use an existing absolute folder for the download; on Windows quote paths with spaces.
Download does not execute the installer. Review the checksum and publisher trust, close running INFINITE processes, then explicitly launch the installer and confirm replacement.
The install location is remembered in private state; the uninstaller uses its own managed root.
The download requires curl and HTTPS. Installer and native artifacts remain unsigned; SHA-256 is integrity, not publisher identity. Authenticode signing requires a real owner-controlled trusted certificate and timestamping and macOS notarization requires a valid Developer ID and Apple credentials. Do not disable antivirus/security controls. No certificate or credentials were supplied.

Linux: `inf doctor` probes GTK3 and the display environment without creating a window; `inf ui-native ... --describe` can calculate the layout headlessly. Use the existing `inf ui-serve` browser-based UI or `inf web-build` if a native GTK session is unavailable. The three native adapters are fixed-size at creation with width-specific reflow rather than promising unsupported continuous drag-resizing.
