# INFINITE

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

[New — Nouveautés](NEW.md) · [Documentation](GUIDE.md)
