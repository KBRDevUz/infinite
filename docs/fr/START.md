# INFINITE — Installation et démarrage

Ouvrez le terminal INFINITE ou ajoutez le dossier d’installation au PATH. Windows installe dans C:\infinite, Linux/macOS dans votre dossier personnel.

Seule la documentation de la langue choisie est installée. L’extension VSIX compatible est facultative et soumise à votre accord.

## Créer et tester un projet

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

Une erreur ne ferme pas le terminal. Saisissez exit pour quitter. build-native ne nécessite pas rustc, contrairement à l’ancien AOT Rust.

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

Préversion expérimentale. Exécutez seulement du code local de confiance. Les limites de ressources ne constituent pas un bac à sable.
