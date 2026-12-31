# INFINITE

## Bestehende Systeme

- Statische Prüfung, geprüfte Arithmetik, explizite Generics, Wertsemantik und move-flow.
- Begrenzte AST- und Stack-VM-Engine, optimiertes IR, Rust AOT und .infapp.
- Wissenschaftsbibliothek, lokale Pakete, Lockfiles und hash-fixierte HTTPS-Kataloge.
- Lokale Web-Ressourcen, typisiertes Backend, Debugger, VS Code, LSP und explizite Host-Funktionen.

### v0.1.0-alpha.2

- Host-native AOT aller konkreten Typen mit geprüfter Werte-ABI, ohne Rust-Compiler zur Laufzeit.
- Unabhängiger skalarer ELF64-, PE32+- und Apple-Silicon-Mach-O-Code; VM und Rust AOT bleiben.
- Win32-, GTK3- und AppKit-Formulare mit typisierten Transaktionen und Breitenanpassung ohne Python/HTTP.
- Ausführbare Installer, eine Dokumentsprache, Offline-VSIX nach Zustimmung und verwaltete Deinstallation.
- Persistente Shell mit getrennten Prozessen, IR-Inspektion, AST/VM/native-Vergleich und lokale redigierte Diagnosen.
- Hash-fixierter Offline-Cache und acht neue Bibliotheken (20 insgesamt); Zustand bleibt erhalten.

### v0.1.0-alpha.2.1

- Installations- und Deinstallationsoberfläche in elf Sprachen mit lokalen Bestätigungen und lesbaren Pfaden.
- Explizites direktes Update und Reparatur verwalteter Dateien, Sicherung, Rückrollback und Wiederherstellung unterbrochener Updates; Projekte und privater Zustand bleiben.
- Deduplizierte Cursor-Aliase; genehmigte Erweiterungsupdates mit --force, Zeitlimit und lokalisierten Ergebnissen.
- Neue INFINITE-Datei-/Erweiterungssymbole, Syntaxfarben, optionale helle/dunkle Themes und Snippets.
- Definitionsnavigation, lexikalische Vervollständigung nach Gültigkeitsbereich, Hover, Signaturhilfe, Dokumentsymbole, Projektprüfung und explizite Compilerbefehle.

### v0.1.0-alpha.2.1.1

- Geprüften Projektsnapshot bauen: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build prüft das Artefakt. Debug und direct/Rust sind explizite Optionen.
- Acht Bibliotheken in INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx und logx; insgesamt 28.
- Installationsordner mit --dir PATH wählen. Windows nutzt standardmäßig Programs des Benutzers und erkennt eine verwaltete alte C:\infinite-Installation.
- Acht separate Releases für VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs und Notepad++. Setup lädt nur genehmigte, mit Hash fixierte Pakete; die ersten drei via VSIX CLI, die übrigen manuell.
- inf update check, inf update download EXISTING-DIRECTORY und inf menu. Geprüfter Download ohne automatische Ausführung; farbige Braille-Animation nur im interaktiven Terminal.
- Native Layouts prüfen Grenzen und Überlappungen; Linux benötigt GTK3 und Anzeige. Zusätzliche Linux-Isolationslimits sind keine auditierte Produktionssandbox. Keine Signatur, vollständige Unboxed-Optimierung oder garantierte alpha.1-Kompatibilität.

### v0.1.0-alpha.2.1.2

- Inkompatible Änderung der Dateiendungen: .infy ist primär, .infinite gleichwertig; .inf wird abgelehnt. Dateien umbenennen und entry in inf.toml ändern. Die veröffentlichte Alpha 2.1.1 nutzt das alte Format.
- INFINITE UI 1.2: sichere historische HTML-Ersatzlösungen, natives SVG/MathML, HTML/CSS/INFINITE-Beispiele, zweispaltige Galerie, anpassbare Seitenleiste, lokalisierter Kalender, Sprach-/Datei-Chat und lizenzierte Marken-Icons.
- INFINITE UI 1.4–1.5: 17 durchsuchbare Kataloge, 50 interaktive Beispiele, acht Animationen, Portal in zehn Sprachen und gemeinsamer grafischer Setup-/Uninstall-Assistent in elf Sprachen.
- Acht Editor-Logos im Portal und Setup. VSIX 0.2.4 ergänzt lokale Referenzen, Hervorhebung, Faltung, IR-Ausführung/Inspektion und Snippets; andere Erweiterungen 0.1.2 verbessern Syntax und explizite CLI-Integration.

[New — Neuigkeiten](NEW.md) · [Dokumentation](GUIDE.md)
