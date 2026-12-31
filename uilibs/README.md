# INFINITE UI 1.5

MIT-licensed, dependency-free web design system using the original warm white / near-black INFINITE palette. The same CSS and progressive controls script power all ten portal locales. The default authenticated local INFINITE web UI session embeds this exact shared CSS at compile time and layers its own small layout stylesheet on top; existing native controls, CSP and authenticated event transport are preserved. Native Win32/GTK/AppKit widgets use their own renderers, not CSS layout; native INFINITE and optional Rust AOT builds share the CSS palette and spacing tokens.

- `infinite.css`: full light/dark design system, including HTML controls, typography, responsive layouts, accessible states, custom scrollbars and legacy compatibility.
- `controls.js`: single-select option popup with keyboard navigation, number steps, color and temporal pickers, range, media controls, local echo chat with multiline composer, explicit microphone recording and local file attachments, spinner/progress, local clock and dismissible notification. Native form controls remain the underlying values.
- **Component kit:** 27 downloadable, interactive sample families: button variants, groups, icon/segmented/split buttons, FABs and FAB menu, chips, search, sliders, temporal picker, navigation bar/rail/drawer, app bars, toolbars, menus, cards, carousel, bottom/side sheets, dialogs, lists/dividers, badges, five loaders, snackbar and tooltips. The custom calendar uses explicit month and weekday names for ten locales; the time dialog supports a 24-hour analog dial and exact keyboard input. Dialog actions stay visible on small screens.
- `tokens.json`, `components.json`: theme contract and component inventory.
- `example.html`, `example.infy`: complete HTML and equivalent real INFINITE source.
- `infinite-css.infy`: actual INFINITE program emitting the exact shared CSS.
- On each categorized portal UI Library page, each component example includes visible, copyable HTML/CSS/INFINITE source plus downloadable CSS, HTML, .infy and .infinite files.

## Shared application shell

The entire portal and installer use `ui-appbar`, `ui-navigation-surface`, `ui-navigation-link`, `ui-command-bar`, `ui-icon-action`, `ui-surface`, `ui-surface-link`, `ui-page-heading` and `ui-layout-grid` from the same CSS. The graphical installer bundles this exact stylesheet at compile time; its local control endpoint handles managed install/upgrade/recovery/removal and optional, explicitly selected editor downloads. No remote installer UI is loaded. Windows starts an Edge app window when available, otherwise the system browser; Linux/macOS use the system browser. Terminal automation retains the existing flags.

## Component catalog

The canonical entry point is `/<locale>/uilibs/`. Choose a category or search across every component from any catalog page; Ctrl/Cmd+K or / focuses the search, arrows navigate results, Enter opens a result and Escape clears the query. Ten documentation locales share the same canonical inventory.

- `buttons/`, `chips/`, `forms/`, `pickers/`, `sliders/`
- `navigation/`, `menus/`, `cards/`, `dialogs/`, `feedback/`
- `loading/`, `animations/`, `media/`, `typography/`, `chat/`
- `legacy/`, `resources/` (downloads, tokens, inventory and upstream notices)

`tools/portal-catalog.mjs` defines the unique sample-to-category mapping; the generated `assets/uilibs/catalog.json` exposes the localized catalog and compatibility aliases. Old `uilib/` URLs redirect to `uilibs/`, and former shared-page anchors redirect to their category. Older download names remain available for compatibility but are not duplicated in the new catalog. Eight animation examples support replay, pause and reduced-motion preferences. Site transitions also respect reduced motion. No third-party animation runtime is required.

Compile into an unused directory:

```sh
inf web-build uilibs/example.html uilibs/infinite.css -o ui-demo --script uilibs/controls.js
inf web-build uilibs/example.infy uilibs/infinite.css -o inf-ui-demo --script uilibs/controls.js
inf run uilibs/infinite-css.infy > infinite.css
```

For an individual downloadable `sample.infy`, use `inf web-build sample.infy infinite.css -o sample-demo --script controls.js`. CSS excerpts require the shared base stylesheet. Media and historical media examples additionally need the original `test-tone.wav` and `preview.webm` beside the resulting HTML; download them from the gallery. These are independent source examples, not a new native UI syntax or compiler.

Open the generated index.html. Themes follow the OS by default; set `data-theme="light"` or `data-theme="dark"` on HTML to override. All examples run locally without a backend. Chat is a local echo demonstration, not AI or a network service. Voice requires a secure context, explicit microphone permission and MediaRecorder; recording is capped at 60 seconds and 8 MiB. Files are limited to five, 8 MiB each, and remain on the device. Enter sends; Shift+Enter inserts a newline. File picker and browser-owned UI remain native; legacy examples are safe modern replacements, not obsolete scripting or plugin activation. The JSON compatibility catalog maps each old tag to its modern equivalent; SVG and MathML render natively where available. Never execute raw plaintext, xmp, framesets, applets or keygen as active obsolete markup. Never inject untrusted HTML.

Selected Material Web elevation code (Apache-2.0) and ReUI patterns (MIT) are adapted to the original INFINITE design. See [third-party notices](third-party/NOTICE.md) and preserved source/license files. No third-party runtime dependencies are required.

Copyright 2026 KBRDevUz and INFINITE contributors — [MIT](../LICENSE).

## INFINITE native UI (experimental)

Native desktop programs can import the INFINITE [uilibx](native-kit/) package. Its composable tree builders and theme tokens are generated from the same JSON design contract as the renderer’s [native-theme.rs](native-theme.rs) and [native-tokens.rs](native-tokens.rs).

`inf pkg add path/to/project uilibx path/to/uilibs/native-kit` attaches the local package. Use `uilibx.start()`, `uilibx.card(...)`, `uilibx.heading(...)` and `uilibx.button(event, role)` to compose views. Win32, GTK and AppKit retain the window and update compatible controls, including panel geometry. AppKit uses inline palette-styled buttons. Rebuilt Windows GUI EXEs launch without a console window; CLI binaries stay console-enabled.
The stylesheet stays web-only. No browser stylesheet is embedded in native executables.
The [native catalog](native-samples/catalog.json) lists 41 buildable examples and
explicit partial/web-only status for all 52 entries. In each native folder,
copy main.infy and ui/native.conf or download them from the gallery.
System widgets and layout differ from the CSS preview; browser-only components are explicitly listed.
The supported subset is listed in [native-components.json](native-components.json).
The existing HTML/CSS/JS gallery remains fully available.

Copy [main.infy](../examples/native_counter/main.infy) and
[ui/native.conf](../examples/native_counter/ui/native.conf) into a new folder:
```sh
inf build main.infy -o app.exe --engine infinite --ui native
inf build main.infy -o app.infapp --ui native
inf app-run app.infapp --no-open
inf emit-ui-rust main.infy ui/native.conf > app.rs
```
Run app.exe on Windows or build to an executable filename on Linux.
The executable embeds verified optimized INFINITE IR, configuration and the
precompiled native renderer. No external source files, browser, HTTP, Python,
Cargo or rustc are required to build or launch it. Explicit --engine rust
remains available and requires rustc. GTK 3 and a desktop are required on
Linux; Apple AppKit uses shared label colors and system appearance. Native custom chrome is Windows-only.
See [native UI build guide](../docs/lang/NATIVE_UI.md) for the manifest and limits.

Project tree and workflow controls are interactive web samples, with downloadable native selection and stage demos in the catalog. Number controls use separated decrement and increment buttons.
