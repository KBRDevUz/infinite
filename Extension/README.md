# INFINITE editor extensions

These extension packages recognize `.infy` and `.infinite`; `.inf` is no longer associated. Download from the versioned releases once published.

Editor releases are independent of the toolchain. Their versions and asset names
are declared in extensions.json. VS Code, Cursor and VSCodium share a compatible
VSIX source but have their own release tags; other editors receive native syntax
packages. Setup contains only the version/tag/size/hash registry and never a
bundled extension binary. It downloads a selected compatible package only with
consent, verifies the pinned SHA-256, then uses the VS Code-family CLI or leaves
the other editor package in private downloads for documented manual installation.

| Editor | Tag | Install |
|---|---|---|
| VS Code | [vsc.0.2.5](https://github.com/KBRDevUz/infinite/releases/download/vsc.0.2.5/infinite-language.vsix) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vsc.0.2.5/infinite-language.vsix.sha256) | code --install-extension infinite-language.vsix --force |
| Cursor | [cursor.0.2.5](https://github.com/KBRDevUz/infinite/releases/download/cursor.0.2.5/infinite-language.vsix) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/cursor.0.2.5/infinite-language.vsix.sha256) | cursor --install-extension infinite-language.vsix --force |
| VSCodium | [vscodium.0.2.5](https://github.com/KBRDevUz/infinite/releases/download/vscodium.0.2.5/infinite-language.vsix) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vscodium.0.2.5/infinite-language.vsix.sha256) | codium --install-extension infinite-language.vsix --force |
| Sublime Text | [sublime.0.1.3](https://github.com/KBRDevUz/infinite/releases/download/sublime.0.1.3/Infinite.sublime-package) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/sublime.0.1.3/Infinite.sublime-package.sha256) | place Infinite.sublime-package in Installed Packages |
| Vim | [vim.0.1.3](https://github.com/KBRDevUz/infinite/releases/download/vim.0.1.3/infinite-vim.zip) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vim.0.1.3/infinite-vim.zip.sha256) | unpack into ~/.vim/ (Windows: ~/vimfiles/) |
| Neovim | [nvim.0.1.3](https://github.com/KBRDevUz/infinite/releases/download/nvim.0.1.3/infinite-neovim.zip) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/nvim.0.1.3/infinite-neovim.zip.sha256) | unpack into stdpath('config') |
| Emacs | [emacs.0.1.3](https://github.com/KBRDevUz/infinite/releases/download/emacs.0.1.3/infinite-mode.el) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/emacs.0.1.3/infinite-mode.el.sha256) | load infinite-mode.el using load-file |
| Notepad++ | [notepadpp.0.1.3](https://github.com/KBRDevUz/infinite/releases/download/notepadpp.0.1.3/infinite-udl.xml) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/notepadpp.0.1.3/infinite-udl.xml.sha256) | Language > User Defined Language > Define your language > Import |

Syntax highlighting is available in all listed packages. Advanced diagnostics,
completions, navigation and debugging are currently VS Code-family features;
other editors can invoke the CLI or the optional stdio Python LSP manually.
No editor is automatically installed. Editor packages are not Marketplace
publications. MIT license; no auto-executing project code.

### Editor tools

- VS Code, Cursor and VSCodium: verified IR run/inspect, local references and occurrence highlighting, brace folding, syntax themes, diagnostics, and snippets. Navigation is lexical and within one document; the compiler remains authoritative.
- Vim and Neovim: explicit buffer-local `:InfiniteCheck`, `:InfiniteRun` and `:InfiniteRunOptimized` commands for saved files; no automatic execution. Source names are shell-quoted.
- Sublime Text: use Tools > Build System > INFINITE for check, and Build With for Run, Run optimized and Inspect IR; additional snippets.
- Emacs: `M-x infinite-check`, `infinite-run` and `infinite-run-optimized` (C-c C-c and C-c C-r for check/run); Imenu outline, four-space indentation.
- Notepad++: expanded UDL colors for qualified library names, numbers, keywords, strings, braces and comments. UDL is a lexical highlighter, not a language server.

The CLI commands need the INFINITE executable on PATH. All running/building is explicit; only use code you trust.
