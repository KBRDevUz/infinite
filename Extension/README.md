# INFINITE editor extensions

Development candidate packages recognize `.infy` and `.infinite`; `.inf` is no longer associated. The tags below are not available until the new release is published.

Editor releases are independent of the toolchain. Their versions and asset names
are declared in extensions.json. VS Code, Cursor and VSCodium share a compatible
VSIX source but have their own release tags; other editors receive native syntax
packages. Setup contains only the version/tag/size/hash registry and never a
bundled extension binary. It downloads a selected compatible package only with
consent, verifies the pinned SHA-256, then uses the VS Code-family CLI or leaves
the other editor package in private downloads for documented manual installation.

| Editor | Tag | Install |
|---|---|---|
| VS Code | [vsc.0.2.3](https://github.com/KBRDevUz/infinite/releases/download/vsc.0.2.3/infinite-language.vsix) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vsc.0.2.3/infinite-language.vsix.sha256) | code --install-extension infinite-language.vsix --force |
| Cursor | [cursor.0.2.3](https://github.com/KBRDevUz/infinite/releases/download/cursor.0.2.3/infinite-language.vsix) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/cursor.0.2.3/infinite-language.vsix.sha256) | cursor --install-extension infinite-language.vsix --force |
| VSCodium | [vscodium.0.2.3](https://github.com/KBRDevUz/infinite/releases/download/vscodium.0.2.3/infinite-language.vsix) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vscodium.0.2.3/infinite-language.vsix.sha256) | codium --install-extension infinite-language.vsix --force |
| Sublime Text | [sublime.0.1.1](https://github.com/KBRDevUz/infinite/releases/download/sublime.0.1.1/Infinite.sublime-package) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/sublime.0.1.1/Infinite.sublime-package.sha256) | place Infinite.sublime-package in Installed Packages |
| Vim | [vim.0.1.1](https://github.com/KBRDevUz/infinite/releases/download/vim.0.1.1/infinite-vim.zip) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/vim.0.1.1/infinite-vim.zip.sha256) | unpack into ~/.vim/ (Windows: ~/vimfiles/) |
| Neovim | [nvim.0.1.1](https://github.com/KBRDevUz/infinite/releases/download/nvim.0.1.1/infinite-neovim.zip) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/nvim.0.1.1/infinite-neovim.zip.sha256) | unpack into stdpath('config') |
| Emacs | [emacs.0.1.1](https://github.com/KBRDevUz/infinite/releases/download/emacs.0.1.1/infinite-mode.el) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/emacs.0.1.1/infinite-mode.el.sha256) | load infinite-mode.el using load-file |
| Notepad++ | [notepadpp.0.1.1](https://github.com/KBRDevUz/infinite/releases/download/notepadpp.0.1.1/infinite-udl.xml) · [SHA-256](https://github.com/KBRDevUz/infinite/releases/download/notepadpp.0.1.1/infinite-udl.xml.sha256) | Language > User Defined Language > Define your language > Import |

Syntax highlighting is available in all listed packages. Advanced diagnostics,
completions, navigation and debugging are currently VS Code-family features;
other editors can invoke the CLI or the optional stdio Python LSP manually.
No editor is automatically installed. Editor packages are not Marketplace
publications. MIT license; no auto-executing project code.
