# INFINITE — Installation und erste Schritte

Öffnen Sie das INFINITE-Terminal oder ergänzen Sie den Installationsordner im PATH. Windows installiert in C:\infinite, Linux/macOS im Benutzerverzeichnis.

Nur die Dokumentation der gewählten Sprache wird installiert. Die kompatible VSIX-Erweiterung ist optional und erfordert Zustimmung.

## Projekt erstellen und testen

```sh
inf version
inf new demo
inf check demo
inf run demo
inf run-ir demo
inf run-opt demo
inf build-native demo -o demo-native
inf pkg list
inf pkg builtin demo geomx
inf lock demo
```

Ein Befehlsfehler schließt das Terminal nicht. Beenden Sie mit exit. build-native benötigt kein rustc; früheres Rust-AOT schon.

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

Experimentelle Vorabversion. Führen Sie nur vertrauenswürdigen lokalen Code aus. Ressourcenlimits sind keine Sicherheits-Sandbox.
