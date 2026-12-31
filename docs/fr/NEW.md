# INFINITE

## New — Nouveautés — v0.1.0-alpha.2.1.1

- Construire un instantané vérifié : inf build-project demo -o demo-build --profile release --backend native ; inf verify-build demo-build vérifie l’artefact. Debug et direct/Rust sont explicites.
- Huit bibliothèques en INFINITE : buildx, validatex, algox, timex, budgetx, geometryx, layoutx et logx ; 28 au total.
- Choisir le dossier avec --dir PATH. Windows utilise par défaut Programs de l’utilisateur et reconnaît une ancienne installation gérée C:\infinite.
- Huit versions indépendantes pour VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs et Notepad++. Seul le paquet autorisé et épinglé par hachage est téléchargé ; les trois premiers via VSIX CLI, les autres manuellement.
- Utiliser inf update check, inf update download EXISTING-DIRECTORY et inf menu. Téléchargement vérifié sans exécution automatique ; animation Braille colorée uniquement dans un terminal interactif.
- La disposition native vérifie les limites et chevauchements ; Linux nécessite GTK3 et un affichage. L’isolation Linux renforcée n’est pas un bac à sable de production audité. Pas de signature ni de garantie d’optimisation unboxed complète ou de compatibilité alpha.1.

[Systèmes existants](SYSTEMS.md) · [Historique des versions](https://github.com/KBRDevUz/infinite/releases)
