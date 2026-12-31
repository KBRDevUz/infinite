# INFINITE ∞

**Un langage typé original. Du code source à l’exécutable natif.**

INFINITE est un langage expérimental et une chaîne d’outils en Rust pour l’apprentissage, le calcul scientifique et les petites applications locales. Vérification statique, plusieurs moteurs et bibliothèque scientifique. Les versions alpha peuvent évoluer ; exécutez uniquement du code local de confiance.

**v0.1.0-alpha.2.1 · Version non stable**

[![ Télécharger Windows x64 ](https://img.shields.io/badge/Windows%20x64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-windows-x64-setup.exe)
[![ Télécharger Linux x64 ](https://img.shields.io/badge/Linux%20x64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-linux-x64.run)
[![ Télécharger macOS ARM64 ](https://img.shields.io/badge/macOS%20ARM64-Download-141414?style=for-the-badge)](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-macos-arm64.command)

| OS | Télécharger | Sommes de contrôle |
|---|---|---|
| Windows x64 | [infinite-windows-x64-setup.exe](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-windows-x64-setup.exe) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-windows-x64-setup.exe.sha256) |
| Linux x64 | [infinite-linux-x64.run](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-linux-x64.run) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-linux-x64.run.sha256) |
| macOS ARM64 | [infinite-macos-arm64.command](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-macos-arm64.command) | [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/v0.1.0-alpha.2.1/infinite-macos-arm64.command.sha256) |

[Toutes les versions](https://github.com/KBRDevUz/infinite/releases) · [Star sur GitHub](https://github.com/KBRDevUz/infinite) · [Licence](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [Signaler un problème](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — Nouveautés — v0.1.0-alpha.2.1

- Interface d’installation et de désinstallation en onze langues, confirmations locales et chemins lisibles.
- Mise à jour et réparation sur place explicites des fichiers gérés, sauvegarde, retour arrière et récupération des interruptions ; projets et état privé conservés.
- Déduplication des alias Cursor ; mise à jour d’extension consentie avec --force, durée limitée et résultats traduits.
- Nouvelles icônes de fichier et d’extension INFINITE, coloration syntaxique, thèmes clair/sombre et snippets.
- Navigation vers les définitions, complétion lexicale par portée, survol, signatures, symboles, vérification de projet et commandes explicites.

## Systèmes existants

- Vérification statique, arithmétique vérifiée, génériques explicites, sémantique de valeur et move-flow.
- AST borné, VM à pile, IR optimisé, Rust AOT et petits paquets .infapp.
- Bibliothèque scientifique, paquets locaux, verrous et catalogues HTTPS à empreintes.
- Ressources web locales, backend typé, debugger, extension VS Code, LSP et capacités explicites.

### v0.1.0-alpha.2

- AOT natif de l’hôte, tous les types concrets via ABI vérifiée, sans compilateur Rust à l’exécution.
- Code scalaire indépendant ELF64, PE32+ et Mach-O Apple Silicon ; VM et Rust AOT conservés.
- Formulaires Win32, GTK3, AppKit avec événements transactionnels et adaptation de largeur sans Python/HTTP.
- Installateurs exécutables, une langue de documentation, VSIX hors ligne avec accord et désinstallation gérée.
- Shell persistant à processus séparés, inspection IR, comparaison AST/VM/native et diagnostic local expurgé.
- Cache hors ligne à empreintes fixées et huit bibliothèques ajoutées (20 au total) ; état conservé.

## Démarrage rapide

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## Documentation

- [Démarrage rapide](START.md)
- [Documentation — Installation et désinstallation / Langage et types / Moteurs et compilation native](GUIDE.md)
- [New — Nouveautés](NEW.md)
- [Systèmes existants](SYSTEMS.md)
- [Référence technique complète (English, 426 API)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)
- [Historique des versions](https://github.com/KBRDevUz/infinite/releases)

## Licence

[MIT License](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) © 2026 KBRDevUz and INFINITE contributors.
