# INFINITE — Démarrage rapide

INFINITE est un langage expérimental et une chaîne d’outils en Rust pour l’apprentissage, le calcul scientifique et les petites applications locales. Vérification statique, plusieurs moteurs et bibliothèque scientifique. Les versions alpha peuvent évoluer ; exécutez uniquement du code local de confiance.

Téléchargez l’installateur et son SHA-256 de la même version, puis comparez l’empreinte avant exécution. Windows x64 : C:\infinite, infinite.cmd et uninstall.exe ; Linux x64 et macOS Apple Silicon : ~/.local/share/infinite, infinite.sh et uninstall. chmod +x peut être nécessaire sous Unix. Désinstallez d’abord l’ancienne version gérée. Choisissez une langue ; VSIX pour VS Code, VSCodium ou Cursor nécessite votre accord. Mode silencieux : --yes --lang fr --no-editor. GTK3 et écran requis sous Linux pour les fenêtres natives. Installateurs non signés, macOS non notarisé ; respectez les règles du système. Les installateurs alpha.2 publiés contiennent les anciens guides de démarrage ; les guides étendus en dix langues sont en ligne et inclus dans les prochaines compilations d’installateurs. Exécutez examples/ depuis la racine du dépôt ou de l’installation et créez vos projets ailleurs.

| OS | Télécharger | Sommes de contrôle |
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

inf shell conserve la console après une erreur ; pwd, cd, exit. doctor vérifie l’environnement, inspect montre les transformations IR, verify compare AST/raw/optimized et native optionnel. debug : points d’arrêt/pas ; LSP Python facultatif, VSIX non publié sur Marketplace. État : Windows %LOCALAPPDATA%\INFINITE-data ; Linux $XDG_STATE_HOME/infinite ou ~/.local/state/infinite ; macOS ~/Library/Application Support/INFINITE. Cache online/offline/refresh/off avec empreintes exactes, objectif 64 MiB/256 objets, pas d’exécutables. Rapports locaux expurgés ; minidump Windows sur consentement explicite peut contenir des données privées. Pas de télémétrie ; désinstallation conserve l’état.

[Documentation](GUIDE.md) · [New — Nouveautés](NEW.md) · [Systèmes existants](SYSTEMS.md)
