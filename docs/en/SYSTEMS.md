# INFINITE

## Existing systems

- Static language checking, checked arithmetic, explicit generics, value semantics and move-flow checks.
- Bounded AST interpreter, stack VM, optimized IR, legacy host Rust AOT and small .infapp bundles.
- Scientific and general-purpose standard library, local packages, lockfiles and hash-pinned HTTPS catalogs.
- Local web assets and typed backend routes; debugger, VS Code extension, optional LSP and explicit host capabilities.

### v0.1.0-alpha.2

- Host-native runtime-assisted AOT for every concrete language type, with independently checked machine image and no runtime Rust compiler.
- Independent scalar ELF64, PE32+ and Apple Silicon Mach-O code generation; existing VM and Rust AOT remain.
- Native Win32, GTK3 and AppKit forms with typed transactional events, responsive width layout and no Python/HTTP.
- Directly runnable native installers, one selected documentation locale, consent-only offline editor extension and managed uninstall.
- Persistent isolated-command shell, IR inspection, AST/VM/native output verification and local redacted crash diagnostics.
- Hash-pinned offline package cache and eight additional bundled libraries (20 total); private state survives uninstall.

### v0.1.0-alpha.2.1

- Setup and uninstaller interface in all eleven languages, with local confirmation responses and readable paths.
- Explicit in-place upgrade and repair of managed files, staged backup, rollback and interrupted-update recovery; projects and private state remain.
- Cursor aliases are deduplicated; consented extension updates use --force, bounded execution and localized results.
- New INFINITE file and extension icons, syntax highlighting, optional light/dark themes and code snippets.
- Editor navigation, scope-aware lexical completion, hover, signature help, document symbols, project checks and explicit compiler commands.

### v0.1.0-alpha.2.1.1

- Build projects from a checked snapshot: inf build-project demo -o demo-build --profile release --backend native; inf verify-build demo-build verifies the artifact receipt. Debug and direct/Rust backends are explicit.
- Eight source libraries in INFINITE: buildx, validatex, algox, timex, budgetx, geometryx, layoutx and logx, bringing the bundled total to 28.
- Choose the installation folder with --dir PATH. Windows defaults to a per-user Programs folder and recognizes a managed legacy C:\infinite install.
- Eight separate editor releases: VS Code, Cursor, VSCodium, Sublime Text, Vim, Neovim, Emacs and Notepad++. Setup downloads only a consented, pinned package; the first three use the VSIX CLI, others require manual activation.
- Use inf update check, inf update download EXISTING-DIRECTORY, and inf menu. Updates are verified downloads, not automatic execution; terminal progress uses colored Braille frames only in interactive terminals.
- Native layout checks bounds and overlap; Linux forms still require GTK3/display. Linux namespace isolation has additional limits, not an audited production sandbox. Distribution remains unsigned; a full unboxed optimizer and complete alpha.1 compatibility are not guaranteed.

### v0.1.0-alpha.2.1.2

- Breaking source filename migration: .infy is the primary extension, .infinite is equivalent, and .inf is rejected. Rename files and update inf.toml entries. Existing  Alpha 2.1.1 binaries use the old format.
- INFINITE UI 1.2: safe historical HTML replacements, native SVG/MathML, full HTML/CSS/INFINITE examples, two-column component gallery, resizeable sidebar, localized calendar, voice and file chat demo, and licensed brand icons.
- INFINITE UI 1.4–1.5: 17 searchable component catalogs, 50 live examples, eight animations, ten localized portal languages and shared graphical setup/uninstall (11 languages).
- Eight original editor brand marks on the portal and setup. VSIX 0.2.4 adds local references, occurrence highlighting, brace folding, IR run/inspection and improved snippets; other extensions 0.1.2 improve syntax and explicit editor CLI integration.

### v0.1.0-alpha.2.1.3

- Standalone native desktop apps for Windows, Linux and macOS use a smaller dedicated host and retained controls; no rustc or browser required at app launch.
- Three downloadable original desktop demos: Calculator, Block Shift and Typing Practice, with INFINITE sources, separate SHA-256 checksums and native widget/behavior smoke tests.
- Native setup and uninstall use INFINITE UI system widgets, explicit managed-operation review, localized language/path selection and consented editor options; legacy browser setup remains opt-in.
- 39 native component samples and all 50 catalog support records; shared pure Rust design properties preserve the existing web CSS library.
- Setup and uninstall stay in one native window through language, destination, review, progress and result. Progress tracks completed stages; closing cannot interrupt a managed transaction.
- Portal-wide localized keyboard search finds pages, UI categories and 28 libraries. Editor packages add a native desktop build command in VSIX and explicit IR tools in supported modes.
- Cached VM call resolution and completed-stage build reporting; a separate confirmation prompt for a silent external compiler, not a temperature monitor.

### v0.1.0-alpha.2.1.4

- Independently sized UI catalog cards, redesigned number controls, clearer header, footer and searchable component index.
- Interactive project tree and workflow steps with downloadable web code and partial native examples.
- Native reactive sessions reuse a validated unchanged view even when internal state changes, avoiding redundant layout parsing.
- Calculator, Block Shift and Typing Practice fixes; standalone demo archives built and verified on Windows x64, Linux x64 and Apple Silicon macOS.
- Windows setup and uninstall are GUI-subsystem executables with hidden helper processes, compact localized stages and clipped, buffered repainting; scrolling repositions real widgets instead of copying pixels.

### v0.1.0-alpha.2.1.5

- All 52 UI Kit entries now include native examples. Try local file selection, a live clock and bundled media. Platform differences are listed per example.
- Studio 0.3 imports source files and native.conf. The converter supports grouped CSS selectors, form labels and ruby annotations.

### v0.1.0-alpha.2.1.6

- Studio and the translator have separate pages, syntax highlighting and direct code transfer. The translator accepts 128 KiB of input and descendant selectors.
- Native examples draw SVG outlines, display MathML expressions and build local panels. Play selected files with an installed ffplay decoder.

### v0.1.0-alpha.2.1.7

- Studio Run executes console and interactive apps in a local VM. Translate JavaScript for loops and integer functions.
- inf ui-config infers events. Native UI supports 64 actions, 256 elements, custom colors and shadows.
- Import libraries with use. Add 30 packages and prune unused functions during application builds.

[New](NEW.md) · [Documentation](GUIDE.md)
