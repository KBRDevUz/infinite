# INFINITE — Schnellstart

INFINITE ist eine experimentelle Rust-basierte Programmiersprache und Werkzeugkette für Lernen, wissenschaftliche Berechnungen und kleine lokale Anwendungen. Statische Prüfung, mehrere Ausführungs-Engines und Wissenschaftsbibliothek. Alpha-Versionen können sich ändern; nur vertrauenswürdigen lokalen Code ausführen. Inkompatible Änderung der Dateiendungen: .infy ist primär, .infinite gleichwertig; .inf wird abgelehnt. Dateien umbenennen und entry in inf.toml ändern. Die veröffentlichte Alpha 2.1.1 nutzt das alte Format.

Installer und SHA-256 aus derselben Veröffentlichung laden und vor Ausführung vergleichen. Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd und uninstall.exe; Linux x64/macOS Apple Silicon: ~/.local/share/infinite, infinite.sh und uninstall. Unter Unix ggf. chmod +x. INFINITE-Programme schließen und Ersetzen verwalteter Dateien bestätigen. Unbeaufsichtigtes Update: --yes --upgrade --lang de --no-editor. Nach Abbruch andere Installer beenden und --yes --recover --lang de ausführen. Fremde Dateien werden nicht überschrieben. Eine Dokumentsprache wählen; VSIX für VS Code, VSCodium oder Cursor nur nach Zustimmung. Unbeaufsichtigt: --yes --lang de --no-editor. Linux-Fenster benötigen GTK3 und Anzeige. Installer unsigniert, macOS nicht notarisiert; Betriebssystemregeln einhalten. Alpha.2.1.1 enthält zehn vollständige Handbücher und einen japanischen Startleitfaden. Die Sprache bleibt bei der Deinstallation erhalten; Erweiterungsupdates erfordern separate Zustimmung. examples/-Befehle aus Repository- oder Werkzeugketten-Wurzel ausführen, eigene Projekte außerhalb erstellen. Installationsordner mit --dir PATH wählen. Windows nutzt standardmäßig Programs des Benutzers und erkennt eine verwaltete alte C:\infinite-Installation. Acht separate Releases für VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs und Notepad++. Setup lädt nur genehmigte, mit Hash fixierte Pakete; die ersten drei via VSIX CLI, die übrigen manuell. Alpha.2.1.3: setup und uninstall öffnen native INFINITE UI statt Browser. --gui --web-gui ist der Kompatibilitätsmodus; Linux benötigt GTK3 und Desktop. Installation und Entfernung bleiben in einem Fenster für Sprache, Pfad, Prüfung, Fortschritt und Ergebnis; Schließen unterbricht keine verwaltete Transaktion.

| OS | Herunterladen | Prüfsummen |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.7/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.7/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.7/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.7/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.7/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.7/infinite-macos-arm64.command.sha256) |

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

inf shell bleibt nach Befehlsfehler offen; pwd, cd, exit. doctor prüft Tools, inspect zeigt IR-Transformationen, verify vergleicht AST/raw/optimized und optional native. debug Haltepunkte/Schritte, optionaler Python-LSP und kein Marketplace-VSIX. Zustand: Windows %LOCALAPPDATA%\INFINITE-data, Linux $XDG_STATE_HOME/infinite oder ~/.local/state/infinite, macOS ~/Library/Application Support/INFINITE. Cache online/offline/refresh/off mit exakten Pins, Ziel 64 MiB/256 Objekte, keine Programme. Lokale Berichte redigieren Panic-Inhalte; Windows-Minidump nur Opt-in, sensible Daten möglich. Keine Telemetrie; Deinstallation behält Zustand. Neue INFINITE-Datei-/Erweiterungssymbole, Syntaxfarben, optionale helle/dunkle Themes und Snippets. Definitionsnavigation, lexikalische Vervollständigung nach Gültigkeitsbereich, Hover, Signaturhilfe, Dokumentsymbole, Projektprüfung und explizite Compilerbefehle. Acht separate Releases für VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs und Notepad++. Setup lädt nur genehmigte, mit Hash fixierte Pakete; die ersten drei via VSIX CLI, die übrigen manuell. inf update check, inf update download EXISTING-DIRECTORY und inf menu. Geprüfter Download ohne automatische Ausführung; farbige Braille-Animation nur im interaktiven Terminal. Die lokalisierte Tastatursuche findet Seiten, UI-Kategorien und 28 Bibliotheken. VSIX erhält Desktop-Builds und unterstützte Editoren IR-Werkzeuge.

[Dokumentation](GUIDE.md) · [New — Neuigkeiten](NEW.md) · [Bestehende Systeme](SYSTEMS.md)
