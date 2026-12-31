# INFINITE

## New — v0.1.0-alpha.2.1.1

- Build projects from a checked snapshot: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build verifies the artifact receipt. Debug and direct/Rust backends are explicit.
- Eight source libraries in INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx and logx, bringing the bundled total to 28.
- Choose the installation folder with --dir PATH. Windows defaults to a per-user Programs folder and recognizes a managed legacy C:\infinite install.
- Eight separate editor releases: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs and Notepad++. Setup downloads only a consented, pinned package; the first three use the VSIX CLI, others require manual activation.
- Use inf update check, inf update download EXISTING-DIRECTORY, and inf menu. Updates are verified downloads, not automatic execution; terminal progress uses colored Braille frames only in interactive terminals.
- Native layout checks bounds and overlap; Linux forms still require GTK3/display. Linux namespace isolation has additional limits, not an audited production sandbox. Distribution remains unsigned; a full unboxed optimizer and complete alpha.1 compatibility are not guaranteed.

[Existing systems](SYSTEMS.md) · [Release history](https://github.com/KBRDevUz/infinite/releases)
