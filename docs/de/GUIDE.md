# INFINITE — Dokumentation

INFINITE ist eine experimentelle Rust-basierte Programmiersprache und Werkzeugkette für Lernen, wissenschaftliche Berechnungen und kleine lokale Anwendungen. Statische Prüfung, mehrere Ausführungs-Engines und Wissenschaftsbibliothek. Alpha-Versionen können sich ändern; nur vertrauenswürdigen lokalen Code ausführen. Inkompatible Änderung der Dateiendungen: .infy ist primär, .infinite gleichwertig; .inf wird abgelehnt. Dateien umbenennen und entry in inf.toml ändern. Die veröffentlichte Alpha 2.1.1 nutzt das alte Format.

[Alle Releases](https://github.com/KBRDevUz/infinite/releases) · [Star auf GitHub](https://github.com/KBRDevUz/infinite) · [Lizenz](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [Problem melden](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — Neuigkeiten — v0.1.0-alpha.2.1.8

- Thematische Windows-Datums- und Zeitauswahl, Textscrolling, semantische Badges und Animationen.
- Vergleich aller 52 Beispiele mit echten nativen und Web-Screenshots sowie Installer- und Launcher-Prüfung.
- Studio und Standalone-Builds teilen kompaktes Inline-Layout und UILibs-Thementokens.
- Eigenständige uilab.exe, mit INFINITE kompiliert, mit allen 52 nativen UI-Kit-Komponentengruppen und interaktiven Beispielen.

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

## Schnellstart

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## Installation und Deinstallation

Installer und SHA-256 aus derselben Veröffentlichung laden und vor Ausführung vergleichen. Windows x64: %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd und uninstall.exe; Linux x64/macOS Apple Silicon: ~/.local/share/infinite, infinite.sh und uninstall. Unter Unix ggf. chmod +x. INFINITE-Programme schließen und Ersetzen verwalteter Dateien bestätigen. Unbeaufsichtigtes Update: --yes --upgrade --lang de --no-editor. Nach Abbruch andere Installer beenden und --yes --recover --lang de ausführen. Fremde Dateien werden nicht überschrieben. Eine Dokumentsprache wählen; VSIX für VS Code, VSCodium oder Cursor nur nach Zustimmung. Unbeaufsichtigt: --yes --lang de --no-editor. Linux-Fenster benötigen GTK3 und Anzeige. Installer unsigniert, macOS nicht notarisiert; Betriebssystemregeln einhalten. Alpha.2.1.1 enthält zehn vollständige Handbücher und einen japanischen Startleitfaden. Die Sprache bleibt bei der Deinstallation erhalten; Erweiterungsupdates erfordern separate Zustimmung. examples/-Befehle aus Repository- oder Werkzeugketten-Wurzel ausführen, eigene Projekte außerhalb erstellen. Installationsordner mit --dir PATH wählen. Windows nutzt standardmäßig Programs des Benutzers und erkennt eine verwaltete alte C:\infinite-Installation. Acht separate Releases für VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs und Notepad++. Setup lädt nur genehmigte, mit Hash fixierte Pakete; die ersten drei via VSIX CLI, die übrigen manuell. Alpha.2.1.3: setup und uninstall öffnen native INFINITE UI statt Browser. --gui --web-gui ist der Kompatibilitätsmodus; Linux benötigt GTK3 und Desktop. Installation und Entfernung bleiben in einem Fenster für Sprache, Pfad, Prüfung, Fortschritt und Ergebnis; Schließen unterbricht keine verwaltete Transaktion.

| OS | Herunterladen | Prüfsummen |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.8/infinite-macos-arm64.command.sha256) |

### Windows x64

~~~sh
Get-FileHash .\infinite-windows-x64-setup.exe -Algorithm SHA256
~~~

### Linux x64

~~~sh
sha256sum infinite-linux-x64.run
chmod +x infinite-linux-x64.run
./infinite-linux-x64.run
~~~

### macOS ARM64

~~~sh
shasum -a 256 infinite-macos-arm64.command
chmod +x infinite-macos-arm64.command
./infinite-macos-arm64.command
~~~

~~~sh
inf version
inf doctor
inf shell
~~~

[INSTALL.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/INSTALL.md) · [RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## Sprache und Typen

Jedes ausführbare Programm hat genau eine parameterlose fn main(). let unveränderlich, let mut veränderlich; typisierte Funktionen, Rekursion, if/else, while, Semikolon. int geprüftes i64, float endliches binary64, string UTF-8, bool logisch, floats Vektor, unit nur Rückgabe. Explizite Konvertierungen; bigint, decimal, rational, complex, matrix, Arrays und nominale Records. Generics explizit: identity::&lt;int&gt;(42). move macht die Quelle bis zur Neuzuweisung unbenutzbar; kein vollständiger Borrow-/Lifetime-Checker. inf check führt nicht aus; Domänenfehler sind zur Laufzeit möglich.

~~~inf
fn area(radius: float) -> float {
    return geometry.circle_area(radius);
}

fn main() {
    let mut count: int = 1;
    while count < 4 {
        print(count);
        count = count + 1;
    }
    print(area(5.0));
}
~~~

[LANGUAGE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [GENERICS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/GENERICS.md) · [ERRORS_UZ.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/ERRORS_UZ.md)

## Engines und native Builds

run verwendet AST, run-ir geprüfte Stack-VM, run-opt optimiertes IR; ir/ir-opt zeigen IR. build-native erzeugt Host-Programm mit geprüfter Werte-ABI für alle konkreten Typen ohne rustc, aber nicht vollständig unboxed. build-direct nur int/bool/unit: ELF64 Linux x64, PE32+ Windows x64, Mach-O Apple Silicon mit lokalem SDK/Linker. Altes build benötigt rustc. .infapp ist ein lokales Anwendungspaket. Vorhandene Ziele werden nicht überschrieben; Windows .exe. Eigenständige INFINITE-UI-Anwendungen für Windows und Linux enthalten geprüfte optimierte IR und native Steuerelemente; rustc, Cargo und Browser pro App entfallen. Native Apps für Windows, Linux und macOS verwenden einen kleineren Host und persistente Steuerelemente, ohne rustc oder Browser beim Start. VM-Aufrufcache und echte Build-Etappen; separates Bestätigungsfenster bei stillem externem Compiler, keine Temperaturüberwachung.

~~~sh
inf check examples/hello.infy
inf run examples/hello.infy
inf run-ir examples/hello.infy
inf run-opt examples/hello.infy
inf ir-opt examples/hello.infy
inf build-native examples/hello.infy -o hello-native
inf build-direct examples/direct_scalar.infy -o scalar
inf build examples/hello.infy -o hello.infapp
inf app-run hello.infapp --no-open
~~~

[DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md) · [BUILD.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/BUILD.md)

## Mathematik und Bibliotheken

426 Operationen: 405 feste Signaturen in 25 Namensräumen und 21 generische Array-Operationen. stats, matrix, bigint, decimal, rational, complex, poly, signal, ode, robust, units, geometry, finance. int-Überlauf ist Fehler, float näherungsweise, decimal begrenzte Skala und half-even-Rundung; rational genaue Brüche innerhalb der Grenzen. Matrizen maximal 128×128. Wissenschaftliche Verfahren haben Domänen- und Konvergenzgrenzen; bekannte Fälle prüfen. inf builtins und Referenz bieten Signaturen sowie gültige/ungültige Beispiele.

~~~inf
fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(int.factorial(10));
    print(matrix.identity(2));
}
~~~

[STDLIB.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STDLIB.md) · [SCIENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/SCIENCE.md) · [REFERENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)

## Projekte und Pakete

inf new erzeugt inf.toml; inf.lock speichert genaue Abhängigkeits-Hashes. alias.function ruft Bibliotheken auf; Lock bewusst erneuern. 28 Quellbibliotheken über pkg list/pkg builtin. Entfernte Blattpakete benötigen HTTPS/curl und getrennte SHA-256-Werte für Manifest/Quelle; Hash bestätigt nicht den Autor. Kein zentrales Register, beliebiges TOML, native Paket-Skripte oder automatische SemVer-Auflösung. Projekte außerhalb des Installationsordners speichern. Geprüften Projektsnapshot bauen: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build prüft das Artefakt. Debug und direct/Rust sind explizite Optionen. Acht Bibliotheken in INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx und logx; insgesamt 28.

~~~sh
inf new demo
inf lib list
inf lib install geomx
inf pkg builtin demo geomx
inf lock demo
inf check demo
inf run-opt demo
~~~

[PROJECTS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/PROJECTS.md)

## Desktop, Web und Backend

Native Formulare über Win32, GTK3 oder AppKit ohne Python/HTTP. Typisierte Ereignisse prüfen Eingaben, Zustand wird bei Fehler zurückgesetzt; begrenzter Baum mit Text, Gruppen, Aktionen und Fortschritt. Kein vollständiges Widget-/Barrierefreiheitssystem. ui-serve nur Loopback mit zufälligem Bearer-Token; vertrauenswürdige lokale HTML/CSS/SCSS/JS. web-build bündelt statische Ressourcen. serve explizite typisierte lokale Routen, POST mit Umgebungstoken. .infapp ist lokaler Ausgabeviewer, kein Produktionsserver oder Spiele-Engine. Adapter für gewöhnliches PHP-Shared-Hosting und Python-Hosting werden entwickelt. Das lokale Backend bedeutet nicht, dass INFINITE auf jedem Shared-Host läuft.

~~~sh
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"
inf web-build examples/web/main.infy examples/web/app.css -o web-dist
inf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100
~~~

[APPLICATIONS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/APPLICATIONS.md) · [DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md)

## Werkzeuge, Cache und Diagnose

inf shell bleibt nach Befehlsfehler offen; pwd, cd, exit. doctor prüft Tools, inspect zeigt IR-Transformationen, verify vergleicht AST/raw/optimized und optional native. debug Haltepunkte/Schritte, optionaler Python-LSP und kein Marketplace-VSIX. Zustand: Windows %LOCALAPPDATA%\INFINITE-data, Linux $XDG_STATE_HOME/infinite oder ~/.local/state/infinite, macOS ~/Library/Application Support/INFINITE. Cache online/offline/refresh/off mit exakten Pins, Ziel 64 MiB/256 Objekte, keine Programme. Lokale Berichte redigieren Panic-Inhalte; Windows-Minidump nur Opt-in, sensible Daten möglich. Keine Telemetrie; Deinstallation behält Zustand. Neue INFINITE-Datei-/Erweiterungssymbole, Syntaxfarben, optionale helle/dunkle Themes und Snippets. Definitionsnavigation, lexikalische Vervollständigung nach Gültigkeitsbereich, Hover, Signaturhilfe, Dokumentsymbole, Projektprüfung und explizite Compilerbefehle. Acht separate Releases für VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs und Notepad++. Setup lädt nur genehmigte, mit Hash fixierte Pakete; die ersten drei via VSIX CLI, die übrigen manuell. inf update check, inf update download EXISTING-DIRECTORY und inf menu. Geprüfter Download ohne automatische Ausführung; farbige Braille-Animation nur im interaktiven Terminal. Die lokalisierte Tastatursuche findet Seiten, UI-Kategorien und 28 Bibliotheken. VSIX erhält Desktop-Builds und unterstützte Editoren IR-Werkzeuge.

~~~sh
inf paths --init
inf cache status
inf cache list
inf cache verify
inf diagnostics status
inf diagnostics list
inf inspect examples/advanced.infy
inf verify examples/native_full.infy --native
inf supervise examples/hello.infy
inf debug examples/hello.infy
~~~

| Extension | Herunterladen | SHA-256 |
|---|---|---|
| VS Code · vsc.0.2.5 | [infinite-language.vsix](https://github.com/KBRDevUz/infinite/releases/download/vsc.0.2.5/infinite-language.vsix) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vsc.0.2.5/infinite-language.vsix.sha256) |
| Cursor · cursor.0.2.5 | [infinite-language.vsix](https://github.com/KBRDevUz/infinite/releases/download/cursor.0.2.5/infinite-language.vsix) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/cursor.0.2.5/infinite-language.vsix.sha256) |
| VSCodium · vscodium.0.2.5 | [infinite-language.vsix](https://github.com/KBRDevUz/infinite/releases/download/vscodium.0.2.5/infinite-language.vsix) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vscodium.0.2.5/infinite-language.vsix.sha256) |
| Sublime Text · sublime.0.1.3 | [Infinite.sublime-package](https://github.com/KBRDevUz/infinite/releases/download/sublime.0.1.3/Infinite.sublime-package) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/sublime.0.1.3/Infinite.sublime-package.sha256) |
| Vim · vim.0.1.3 | [infinite-vim.zip](https://github.com/KBRDevUz/infinite/releases/download/vim.0.1.3/infinite-vim.zip) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vim.0.1.3/infinite-vim.zip.sha256) |
| Neovim · nvim.0.1.3 | [infinite-neovim.zip](https://github.com/KBRDevUz/infinite/releases/download/nvim.0.1.3/infinite-neovim.zip) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/nvim.0.1.3/infinite-neovim.zip.sha256) |
| Emacs · emacs.0.1.3 | [infinite-mode.el](https://github.com/KBRDevUz/infinite/releases/download/emacs.0.1.3/infinite-mode.el) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/emacs.0.1.3/infinite-mode.el.sha256) |
| Notepad++ · notepadpp.0.1.3 | [infinite-udl.xml](https://github.com/KBRDevUz/infinite/releases/download/notepadpp.0.1.3/infinite-udl.xml) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/notepadpp.0.1.3/infinite-udl.xml.sha256) |

[DEVELOPER_TOOLS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DEVELOPER_TOOLS.md) · [STATE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STATE.md)

## Grenzen und Sicherheit

Nur vertrauenswürdigen Code, Bibliotheken und UI verwenden. Ressourcenlimits sind keine Sandbox; native Programme haben Host-Rechte. FS/FFI explizit für vertrauenswürdige Umgebungen. Kein produktiver Mehrmandantenserver, mobiles/WASM-SDK oder vollständiger Lifetime-Checker. Interaktive Barrierefreiheit und Editor-GUI benötigen weitere Tests. Deinstallation bewahrt nicht registrierte Projekte und Zustand. MIT erlaubt Nutzung, Änderung und Verteilung mit Hinweis, ohne Gewährleistung. Native Layouts prüfen Grenzen und Überlappungen; Linux benötigt GTK3 und Anzeige. Zusätzliche Linux-Isolationslimits sind keine auditierte Produktionssandbox. Keine Signatur, vollständige Unboxed-Optimierung oder garantierte alpha.1-Kompatibilität.

~~~sh
inf cache prune
inf diagnostics prune
~~~

[RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## Versionsverlauf

- [v0.1.0-alpha.2.1.8](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.8)
- [v0.1.0-alpha.2](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2)
- [v0.1.0-alpha.2.1](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1)
- [v0.1.0-alpha.2.1.1](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.1)
- [v0.1.0-alpha.2.1.2](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.2)
- [v0.1.0-alpha.2.1.3](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.3)
- [v0.1.0-alpha.2.1.4](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.4)
- [v0.1.0-alpha.2.1.5](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.5)
- [v0.1.0-alpha.2.1.6](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.6)
- [v0.1.0-alpha.2.1.7](https://github.com/KBRDevUz/infinite/releases/tag/v0.1.0-alpha.2.1.7)

## Vollständige technische Referenz

[API (426)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md) · [Spec](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [MIT](https://github.com/KBRDevUz/infinite/blob/main/LICENSE)
