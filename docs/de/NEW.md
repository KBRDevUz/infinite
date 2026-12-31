# INFINITE

## New — Neuigkeiten — v0.1.0-alpha.2.1.1

- Geprüften Projektsnapshot bauen: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build prüft das Artefakt. Debug und direct/Rust sind explizite Optionen.
- Acht Bibliotheken in INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx und logx; insgesamt 28.
- Installationsordner mit --dir PATH wählen. Windows nutzt standardmäßig Programs des Benutzers und erkennt eine verwaltete alte C:\infinite-Installation.
- Acht separate Releases für VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs und Notepad++. Setup lädt nur genehmigte, mit Hash fixierte Pakete; die ersten drei via VSIX CLI, die übrigen manuell.
- inf update check, inf update download EXISTING-DIRECTORY und inf menu. Geprüfter Download ohne automatische Ausführung; farbige Braille-Animation nur im interaktiven Terminal.
- Native Layouts prüfen Grenzen und Überlappungen; Linux benötigt GTK3 und Anzeige. Zusätzliche Linux-Isolationslimits sind keine auditierte Produktionssandbox. Keine Signatur, vollständige Unboxed-Optimierung oder garantierte alpha.1-Kompatibilität.

[Bestehende Systeme](SYSTEMS.md) · [Versionsverlauf](https://github.com/KBRDevUz/infinite/releases)
