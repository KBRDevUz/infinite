# INFINITE — Documentation

INFINITE est un langage expérimental et une chaîne d’outils en Rust pour l’apprentissage, le calcul scientifique et les petites applications locales. Vérification statique, plusieurs moteurs et bibliothèque scientifique. Les versions alpha peuvent évoluer ; exécutez uniquement du code local de confiance. Changement incompatible des extensions : .infy est principale, .infinite est équivalente et .inf est refusée. Renommez les fichiers et modifiez entry dans inf.toml. Alpha 2.1.1 publiée utilise l’ancien format.

[Toutes les versions](https://github.com/KBRDevUz/infinite/releases) · [Star sur GitHub](https://github.com/KBRDevUz/infinite) · [Licence](https://github.com/KBRDevUz/infinite/blob/main/LICENSE) · [Signaler un problème](https://github.com/KBRDevUz/infinite/issues) · [INFINITE Web](https://kbrdevuz.github.io/infinite/)

[English](https://github.com/KBRDevUz/infinite/tree/main/docs/en) · [O‘zbekcha](https://github.com/KBRDevUz/infinite/tree/main/docs/uz) · [Русский](https://github.com/KBRDevUz/infinite/tree/main/docs/ru) · [简体中文](https://github.com/KBRDevUz/infinite/tree/main/docs/zh) · [Español](https://github.com/KBRDevUz/infinite/tree/main/docs/es) · [हिन्दी](https://github.com/KBRDevUz/infinite/tree/main/docs/hi) · [العربية](https://github.com/KBRDevUz/infinite/tree/main/docs/ar) · [Français](https://github.com/KBRDevUz/infinite/tree/main/docs/fr) · [Português](https://github.com/KBRDevUz/infinite/tree/main/docs/pt) · [Deutsch](https://github.com/KBRDevUz/infinite/tree/main/docs/de)

## New — Nouveautés — v0.1.0-alpha.2.1.8

- Sélection de date et heure Windows, défilement du texte, badges sémantiques et animations thématiques.
- Comparaison des 52 exemples avec captures natives et web, vérification de l’installateur et du lanceur commun.
- Studio et les builds autonomes partagent la disposition inline compacte et les jetons UILibs.
- uilab.exe autonome compilé par INFINITE, avec les 52 groupes de composants natifs du UI Kit et des exemples interactifs.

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

### v0.1.0-alpha.2.1

- Interface d’installation et de désinstallation en onze langues, confirmations locales et chemins lisibles.
- Mise à jour et réparation sur place explicites des fichiers gérés, sauvegarde, retour arrière et récupération des interruptions ; projets et état privé conservés.
- Déduplication des alias Cursor ; mise à jour d’extension consentie avec --force, durée limitée et résultats traduits.
- Nouvelles icônes de fichier et d’extension INFINITE, coloration syntaxique, thèmes clair/sombre et snippets.
- Navigation vers les définitions, complétion lexicale par portée, survol, signatures, symboles, vérification de projet et commandes explicites.

### v0.1.0-alpha.2.1.1

- Construire un instantané vérifié : inf build-project demo -o demo-build --profile release --backend native ; inf verify-build demo-build vérifie l’artefact. Debug et direct/Rust sont explicites.
- Huit bibliothèques en INFINITE : buildx, validatex, algox, timex, budgetx, geometryx, layoutx et logx ; 28 au total.
- Choisir le dossier avec --dir PATH. Windows utilise par défaut Programs de l’utilisateur et reconnaît une ancienne installation gérée C:\infinite.
- Huit versions indépendantes pour VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs et Notepad++. Seul le paquet autorisé et épinglé par hachage est téléchargé ; les trois premiers via VSIX CLI, les autres manuellement.
- Utiliser inf update check, inf update download EXISTING-DIRECTORY et inf menu. Téléchargement vérifié sans exécution automatique ; animation Braille colorée uniquement dans un terminal interactif.
- La disposition native vérifie les limites et chevauchements ; Linux nécessite GTK3 et un affichage. L’isolation Linux renforcée n’est pas un bac à sable de production audité. Pas de signature ni de garantie d’optimisation unboxed complète ou de compatibilité alpha.1.

### v0.1.0-alpha.2.1.2

- Changement incompatible des extensions : .infy est principale, .infinite est équivalente et .inf est refusée. Renommez les fichiers et modifiez entry dans inf.toml. Alpha 2.1.1 publiée utilise l’ancien format.
- INFINITE UI 1.2 : équivalents HTML historiques sûrs, SVG/MathML natifs, exemples HTML/CSS/INFINITE, galerie à deux colonnes, panneau redimensionnable, calendrier localisé, chat vocal et fichiers et icônes de marque sous licence.
- INFINITE UI 1.4–1.5 : 17 catalogues avec recherche, 50 exemples interactifs, huit animations, portail en dix langues et assistant graphique commun en onze langues.
- Huit logos d’éditeurs dans le portail et l’installateur. VSIX 0.2.4 ajoute références locales, surbrillance, repli, exécution/inspection IR et snippets ; les autres extensions 0.1.2 améliorent la syntaxe et l’intégration CLI explicite.

### v0.1.0-alpha.2.1.3

- Les applications natives Windows, Linux et macOS utilisent un hôte réduit et des contrôles persistants, sans rustc ni navigateur au lancement.
- Trois démos originales : Calculator, Block Shift et Typing Practice, sources INFINITE, SHA-256 et tests des contrôles/comportements.
- Installation et désinstallation natives avec langue, chemin, confirmation explicite et consentement éditeur ; assistant web facultatif.
- 39 exemples natifs et 50 états de compatibilité ; CSS web conservé avec valeurs de conception Rust partagées.
- Installation et désinstallation gardent une fenêtre pour langue, chemin, validation, progression et résultat ; fermer n'interrompt pas la transaction gérée.
- La recherche du portail au clavier trouve pages, catégories UI et 28 bibliothèques. VSIX ajoute la compilation desktop et les éditeurs compatibles des outils IR.
- Cache de résolution des appels VM et étapes de compilation réelles ; confirmation distincte si le compilateur externe reste silencieux, pas de surveillance thermique.

### v0.1.0-alpha.2.1.4

- Cartes à hauteur indépendante, saisie numérique repensée, en-tête, pied de page et recherche de composants améliorés.
- Arborescence et flux interactifs avec code web téléchargeable et exemples natifs partiels.
- La session native réutilise la vue validée lorsqu'un état interne change sans modifier l'interface.
- Corrections de Calculator, Block Shift et Typing Practice ; archives autonomes Windows x64, Linux x64 et macOS Apple Silicon.
- Les programmes Windows de configuration et de désinstallation utilisent le sous-système graphique sans console séparée, des processus auxiliaires masqués, des étapes localisées compactes et un redessin tamponné.

### v0.1.0-alpha.2.1.5

- Les 52 entrées du UI Kit incluent des exemples natifs avec sélecteur de fichier, horloge et médias locaux. Les différences entre plateformes sont indiquées.
- Studio 0.3 importe le code et native.conf. Le convertisseur accepte les sélecteurs CSS groupés, les libellés de formulaire et les annotations ruby.

### v0.1.0-alpha.2.1.6

- Studio et le traducteur ont des pages distinctes avec coloration syntaxique et transfert de code. Le traducteur accepte 128 Kio et les sélecteurs descendants.
- Les exemples natifs affichent des contours SVG, des expressions MathML et des panneaux locaux. La lecture des fichiers choisis nécessite ffplay.

### v0.1.0-alpha.2.1.7

- Studio Run exécute les applications console et interactives dans une VM locale. Traduisez les boucles for et les fonctions entières JavaScript.
- inf ui-config déduit les événements. L’interface accepte 64 actions, 256 éléments, des couleurs et des ombres.
- Importez avec use. Ajout de 30 paquets et suppression des fonctions inutilisées lors de la compilation.

## Démarrage rapide

~~~sh
inf version
inf new demo
inf check demo
inf run demo
inf run-opt demo
inf shell
~~~

## Installation et désinstallation

Téléchargez l’installateur et son SHA-256 de la même version, puis comparez l’empreinte avant exécution. Windows x64 : %LOCALAPPDATA%\Programs\INFINITE, infinite.cmd et uninstall.exe ; Linux x64 et macOS Apple Silicon : ~/.local/share/infinite, infinite.sh et uninstall. chmod +x peut être nécessaire sous Unix. Fermez INFINITE et confirmez le remplacement des fichiers gérés avec le nouvel installateur. Mise à jour silencieuse : --yes --upgrade --lang fr --no-editor. Après interruption, fermez les autres installateurs et lancez --yes --recover --lang fr. Aucun fichier étranger n’est écrasé. Choisissez une langue ; VSIX pour VS Code, VSCodium ou Cursor nécessite votre accord. Mode silencieux : --yes --lang fr --no-editor. GTK3 et écran requis sous Linux pour les fenêtres natives. Installateurs non signés, macOS non notarisé ; respectez les règles du système. Alpha.2.1.1 inclut dix manuels complets et un guide initial japonais. La langue est conservée pour la désinstallation ; l’extension requiert un accord distinct. Exécutez examples/ depuis la racine du dépôt ou de l’installation et créez vos projets ailleurs. Choisir le dossier avec --dir PATH. Windows utilise par défaut Programs de l’utilisateur et reconnaît une ancienne installation gérée C:\infinite. Huit versions indépendantes pour VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs et Notepad++. Seul le paquet autorisé et épinglé par hachage est téléchargé ; les trois premiers via VSIX CLI, les autres manuellement. Alpha.2.1.3 : setup et uninstall ouvrent INFINITE UI native, pas le navigateur. --gui --web-gui est le mode de compatibilité ; Linux exige GTK3 et un bureau. Installation et désinstallation gardent une fenêtre pour langue, chemin, validation, progression et résultat ; fermer n'interrompt pas la transaction gérée.

| OS | Télécharger | Sommes de contrôle |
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

## Langage et types

Un exécutable a exactement une fn main() sans paramètre. let est immuable, let mut mutable ; fonctions typées, récursion, if/else, while, points-virgules. int est i64 vérifié, float binary64 fini, string UTF-8, bool logique, floats vecteur, unit uniquement en retour. Conversions explicites ; bigint, decimal, rational, complex, matrix, tableaux et enregistrements nominaux. Génériques spécialisés explicitement : identity::&lt;int&gt;(42). move rend la liaison source indisponible jusqu’à réaffectation. Pas de vérificateur complet d’emprunts/durées de vie. inf check n’exécute pas et des erreurs de domaine restent possibles.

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

## Moteurs et compilation native

run utilise l’AST, run-ir la VM à pile vérifiée, run-opt l’IR optimisé ; ir/ir-opt affichent l’IR. build-native produit un exécutable de l’hôte avec ABI de valeurs vérifiées pour tous les types concrets sans rustc, pas entièrement unboxed. build-direct couvre int/bool/unit : ELF64 Linux x64, PE32+ Windows x64, Mach-O Apple Silicon avec SDK/éditeur de liens local. L’ancien build requiert rustc. .infapp est un paquet local ; aucune sortie existante n’est écrasée. Utilisez .exe sous Windows. Applications INFINITE UI autonomes Windows et Linux avec IR optimisé vérifié et contrôles natifs, sans rustc, Cargo ni navigateur par application. Les applications natives Windows, Linux et macOS utilisent un hôte réduit et des contrôles persistants, sans rustc ni navigateur au lancement. Cache de résolution des appels VM et étapes de compilation réelles ; confirmation distincte si le compilateur externe reste silencieux, pas de surveillance thermique.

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

## Mathématiques et bibliothèques

426 opérations : 405 signatures dans 25 espaces de noms et 21 opérations génériques de tableaux. stats, matrix, bigint, decimal, rational, complex, poly, signal, ode, robust, units, geometry, finance. Débordement int interdit, float approximatif, decimal à échelle bornée et arrondi half-even ; rational fournit des fractions exactes sous limites. Matrices jusqu’à 128×128. Les algorithmes ont des limites de domaine et convergence. Comparez des cas connus. inf builtins et la référence donnent signatures et exemples valides/invalides.

~~~inf
fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(int.factorial(10));
    print(matrix.identity(2));
}
~~~

[STDLIB.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/STDLIB.md) · [SCIENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/SCIENCE.md) · [REFERENCE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md)

## Projets et paquets

inf new crée inf.toml ; inf.lock fixe les empreintes des dépendances. Appel alias.function ; modifiez le verrou volontairement. 28 bibliothèques sources avec pkg list/pkg builtin. Paquets distants feuilles : HTTPS/curl et SHA-256 séparés du manifeste et de la source ; l’empreinte ne certifie pas l’auteur. Aucun registre central, TOML arbitraire, script natif ou résolution SemVer automatique. Gardez les projets hors de l’installation. Construire un instantané vérifié : inf build-project demo -o demo-build --profile release --backend native ; inf verify-build demo-build vérifie l’artefact. Debug et direct/Rust sont explicites. Huit bibliothèques en INFINITE : buildx, validatex, algox, timex, budgetx, geometryx, layoutx et logx ; 28 au total.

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

## Bureau, web et backend

Fenêtres natives Win32, GTK3 ou AppKit sans Python ni HTTP. Événements typés et annulation d’état sur erreur ; arbre borné avec groupes, texte, actions et progression. Pas un système complet de widgets/accessibilité. ui-serve reste sur loopback avec jeton bearer aléatoire ; HTML/CSS/SCSS/JS locaux de confiance. web-build rassemble les ressources statiques. serve expose des routes typées locales explicites ; POST exige un jeton d’environnement. .infapp est un visualiseur local et non un serveur de production/moteur de jeu. Des adaptateurs pour hébergement mutualisé PHP et hébergement Python sont en développement. Le backend local ne signifie pas qu’INFINITE fonctionne sur tous les hébergements.

~~~sh
inf ui-native examples/ui_tree.infy int 0 view --event increment add int "Change counter"
inf web-build examples/web/main.infy examples/web/app.css -o web-dist
inf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100
~~~

[APPLICATIONS.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/APPLICATIONS.md) · [DIRECT_UI.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/DIRECT_UI.md)

## Outils, cache et diagnostic

inf shell conserve la console après une erreur ; pwd, cd, exit. doctor vérifie l’environnement, inspect montre les transformations IR, verify compare AST/raw/optimized et native optionnel. debug : points d’arrêt/pas ; LSP Python facultatif, VSIX non publié sur Marketplace. État : Windows %LOCALAPPDATA%\INFINITE-data ; Linux $XDG_STATE_HOME/infinite ou ~/.local/state/infinite ; macOS ~/Library/Application Support/INFINITE. Cache online/offline/refresh/off avec empreintes exactes, objectif 64 MiB/256 objets, pas d’exécutables. Rapports locaux expurgés ; minidump Windows sur consentement explicite peut contenir des données privées. Pas de télémétrie ; désinstallation conserve l’état. Nouvelles icônes de fichier et d’extension INFINITE, coloration syntaxique, thèmes clair/sombre et snippets. Navigation vers les définitions, complétion lexicale par portée, survol, signatures, symboles, vérification de projet et commandes explicites. Huit versions indépendantes pour VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs et Notepad++. Seul le paquet autorisé et épinglé par hachage est téléchargé ; les trois premiers via VSIX CLI, les autres manuellement. Utiliser inf update check, inf update download EXISTING-DIRECTORY et inf menu. Téléchargement vérifié sans exécution automatique ; animation Braille colorée uniquement dans un terminal interactif. La recherche du portail au clavier trouve pages, catégories UI et 28 bibliothèques. VSIX ajoute la compilation desktop et les éditeurs compatibles des outils IR.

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

| Extension | Télécharger | SHA-256 |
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

## Limites et sécurité

Code, bibliothèques et UI de confiance uniquement. Les quotas ne sont pas un bac à sable ; les programmes natifs ont les droits de l’hôte. Pont FS/FFI explicite pour environnement de confiance. Pas de serveur multi-utilisateur de production, SDK mobile/WASM ni vérification complète de durées de vie. Tests interactifs d’accessibilité/GUI nécessaires. La désinstallation conserve projets non enregistrés et état. MIT autorise utilisation, modification et redistribution avec avis, sans garantie. La disposition native vérifie les limites et chevauchements ; Linux nécessite GTK3 et un affichage. L’isolation Linux renforcée n’est pas un bac à sable de production audité. Pas de signature ni de garantie d’optimisation unboxed complète ou de compatibilité alpha.1.

~~~sh
inf cache prune
inf diagnostics prune
~~~

[RELEASE.md](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/RELEASE.md)

## Historique des versions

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

## Référence technique complète

[API (426)](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/REFERENCE.md) · [Spec](https://github.com/KBRDevUz/infinite/blob/main/docs/lang/LANGUAGE.md) · [MIT](https://github.com/KBRDevUz/infinite/blob/main/LICENSE)
