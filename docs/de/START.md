# INFINITE — Schnellstart

INFINITE ist eine experimentelle Rust-basierte Programmiersprache und Werkzeugkette für Lernen, wissenschaftliche Berechnungen und kleine lokale Anwendungen. Statische Prüfung, mehrere Ausführungs-Engines und Wissenschaftsbibliothek. Alpha-Versionen können sich ändern; nur vertrauenswürdigen lokalen Code ausführen.

Installer und SHA-256 aus derselben Veröffentlichung laden und vor Ausführung vergleichen. Windows x64: C:\infinite, infinite.cmd und uninstall.exe; Linux x64/macOS Apple Silicon: ~/.local/share/infinite, infinite.sh und uninstall. Unter Unix ggf. chmod +x. Alte verwaltete Installation zuerst entfernen. Eine Dokumentsprache wählen; VSIX für VS Code, VSCodium oder Cursor nur nach Zustimmung. Unbeaufsichtigt: --yes --lang de --no-editor. Linux-Fenster benötigen GTK3 und Anzeige. Installer unsigniert, macOS nicht notarisiert; Betriebssystemregeln einhalten. Die veröffentlichten alpha.2-Installer enthalten die bisherigen Startanleitungen; die erweiterten zehnsprachigen Handbücher stehen online und in späteren Installer-Builds bereit. examples/-Befehle aus Repository- oder Werkzeugketten-Wurzel ausführen, eigene Projekte außerhalb erstellen.

| OS | Herunterladen | Prüfsummen |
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

inf shell bleibt nach Befehlsfehler offen; pwd, cd, exit. doctor prüft Tools, inspect zeigt IR-Transformationen, verify vergleicht AST/raw/optimized und optional native. debug Haltepunkte/Schritte, optionaler Python-LSP und kein Marketplace-VSIX. Zustand: Windows %LOCALAPPDATA%\INFINITE-data, Linux $XDG_STATE_HOME/infinite oder ~/.local/state/infinite, macOS ~/Library/Application Support/INFINITE. Cache online/offline/refresh/off mit exakten Pins, Ziel 64 MiB/256 Objekte, keine Programme. Lokale Berichte redigieren Panic-Inhalte; Windows-Minidump nur Opt-in, sensible Daten möglich. Keine Telemetrie; Deinstallation behält Zustand.

[Dokumentation](GUIDE.md) · [New — Neuigkeiten](NEW.md) · [Bestehende Systeme](SYSTEMS.md)
