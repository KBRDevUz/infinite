# INFINITE — Démarrage rapide

INFINITE est un langage expérimental et une chaîne d’outils en Rust pour l’apprentissage, le calcul scientifique et les petites applications locales. Vérification statique, plusieurs moteurs et bibliothèque scientifique. Les versions alpha peuvent évoluer ; exécutez uniquement du code local de confiance. Changement incompatible des extensions : .infy est principale, .infinite est équivalente et .inf est refusée. Renommez les fichiers et modifiez entry dans inf.toml. Alpha 2.1.1 publiée utilise l’ancien format.

Téléchargez l’installateur et son SHA-256 de la même version, puis comparez l’empreinte avant exécution. Windows x64 : %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd et uninstall.exe ; Linux x64 et macOS Apple Silicon : ~/.local/share/infinite, infinite.sh et uninstall. chmod +x peut être nécessaire sous Unix. Fermez INFINITE et confirmez le remplacement des fichiers gérés avec le nouvel installateur. Mise à jour silencieuse : --yes --upgrade --lang fr --no-editor. Après interruption, fermez les autres installateurs et lancez --yes --recover --lang fr. Aucun fichier étranger n’est écrasé. Choisissez une langue ; VSIX pour VS Code, VSCodium ou Cursor nécessite votre accord. Mode silencieux : --yes --lang fr --no-editor. GTK3 et écran requis sous Linux pour les fenêtres natives. Installateurs non signés, macOS non notarisé ; respectez les règles du système. Alpha.2.1.1 inclut dix manuels complets et un guide initial japonais. La langue est conservée pour la désinstallation ; l’extension requiert un accord distinct. Exécutez examples/ depuis la racine du dépôt ou de l’installation et créez vos projets ailleurs. Choisir le dossier avec --dir PATH. Windows utilise par défaut Programs de l’utilisateur et reconnaît une ancienne installation gérée C:\infinite. Huit versions indépendantes pour VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs et Notepad++. Seul le paquet autorisé et épinglé par hachage est téléchargé ; les trois premiers via VSIX CLI, les autres manuellement. Alpha.2.1.3 : setup et uninstall ouvrent INFINITE UI native, pas le navigateur. --gui --web-gui est le mode de compatibilité ; Linux exige GTK3 et un bureau.

| OS | Télécharger | Sommes de contrôle |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1.3/infinite-macos-arm64.command.sha256) |

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

inf shell conserve la console après une erreur ; pwd, cd, exit. doctor vérifie l’environnement, inspect montre les transformations IR, verify compare AST/raw/optimized et native optionnel. debug : points d’arrêt/pas ; LSP Python facultatif, VSIX non publié sur Marketplace. État : Windows %LOCALAPPDATA%\INFINITE-data ; Linux $XDG_STATE_HOME/infinite ou ~/.local/state/infinite ; macOS ~/Library/Application Support/INFINITE. Cache online/offline/refresh/off avec empreintes exactes, objectif 64 MiB/256 objets, pas d’exécutables. Rapports locaux expurgés ; minidump Windows sur consentement explicite peut contenir des données privées. Pas de télémétrie ; désinstallation conserve l’état. Nouvelles icônes de fichier et d’extension INFINITE, coloration syntaxique, thèmes clair/sombre et snippets. Navigation vers les définitions, complétion lexicale par portée, survol, signatures, symboles, vérification de projet et commandes explicites. Huit versions indépendantes pour VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs et Notepad++. Seul le paquet autorisé et épinglé par hachage est téléchargé ; les trois premiers via VSIX CLI, les autres manuellement. Utiliser inf update check, inf update download EXISTING-DIRECTORY et inf menu. Téléchargement vérifié sans exécution automatique ; animation Braille colorée uniquement dans un terminal interactif.

[Documentation](GUIDE.md) · [New — Nouveautés](NEW.md) · [Systèmes existants](SYSTEMS.md)
