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

### v0.1.0-alpha.2.1.3

- Native Apps für Windows, Linux und macOS verwenden einen kleineren Host und persistente Steuerelemente, ohne rustc oder Browser beim Start.
- Drei originale Demos: Calculator, Block Shift und Typing Practice mit INFINITE-Quellen, SHA-256 sowie Widget- und Verhaltenstests.
- Native Installation und Deinstallation mit Sprache, Pfad, expliziter Bestätigung und Editor-Zustimmung; Browser-Assistent optional.
- 39 native Beispiele und 50 Kompatibilitätseinträge; Web-CSS bleibt mit gemeinsamen Rust-Designwerten erhalten.
- Installation und Entfernung bleiben in einem Fenster für Sprache, Pfad, Prüfung, Fortschritt und Ergebnis; Schließen unterbricht keine verwaltete Transaktion.
- Die lokalisierte Tastatursuche findet Seiten, UI-Kategorien und 28 Bibliotheken. VSIX erhält Desktop-Builds und unterstützte Editoren IR-Werkzeuge.
- VM-Aufrufcache und echte Build-Etappen; separates Bestätigungsfenster bei stillem externem Compiler, keine Temperaturüberwachung.

### v0.1.0-alpha.2.1.4

- Unabhängige Kartenhöhen, verbesserte Zahleneingabe, Kopf- und Fußbereich sowie Komponentensuche.
- Interaktiver Projektbaum und Arbeitsablauf mit herunterladbarem Webcode und partiellen nativen Beispielen.
- Native Sitzungen verwenden die validierte Ansicht erneut, wenn sich nur der interne Zustand ändert.
- Korrekturen an Calculator, Block Shift und Typing Practice; eigenständige Archive für Windows x64, Linux x64 und Apple Silicon macOS.
- Windows-Setup und Deinstallation verwenden das GUI-Subsystem ohne separate Konsole, verborgene Hilfsprozesse, kompakte lokalisierte Schritte und gepufferte Neuzeichnung.

### v0.1.0-alpha.2.1.5

- Alle 52 UI-Kit-Einträge haben native Beispiele, darunter Dateiauswahl, Uhr und lokale Medien. Plattformunterschiede sind je Beispiel angegeben.
- Studio 0.3 öffnet Quellcode und native.conf. Der Konverter unterstützt gruppierte CSS-Selektoren, Feldbeschriftungen und Ruby-Annotationen.

### v0.1.0-alpha.2.1.6

- Studio und Übersetzer haben eigene Seiten mit Syntaxfarben und Codeübertragung. Der Übersetzer unterstützt 128 KiB und Nachfahrenselektoren.
- Native Beispiele zeigen SVG-Konturen, MathML-Ausdrücke und lokale Bereiche. Ausgewählte Dateien benötigen ffplay.

### v0.1.0-alpha.2.1.7

- Studio Run führt Konsolenprogramme und interaktive Apps in einer lokalen VM aus. JavaScript-Übersetzung für for-Schleifen und Ganzzahlfunktionen.
- inf ui-config erkennt Ereignisse. Die Oberfläche unterstützt 64 Aktionen, 256 Elemente, Farben und Schatten.
- Import mit use, 30 neue Pakete und Entfernung ungenutzter Funktionen beim App-Build.

[New — Neuigkeiten](NEW.md) · [Dokumentation](GUIDE.md)
