# Native Rust UI — experimental

The web library remains available unchanged: HTML/CSS/JS via `web-build`
or local authenticated `ui-serve`. Native mode does not run HTML, arbitrary
CSS or JavaScript. It shares the bounded INFINITE UI tree, transactional typed
events, exact palette and spacing values generated as typed Rust constants from `uilibs/tokens.json`, and native
Win32, GTK 3 or AppKit widgets. See [inventory](../../uilibs/native-components.json).

## Build a native application

```sh
inf build examples/native_counter/main.infy -o counter.infapp --engine rust --ui native
inf app-run counter.infapp --no-open
inf emit-ui-rust examples/native_counter/main.infy examples/native_counter/ui/native.conf > counter.rs
```

Use `main.infinite` or `main.infy`; a checked project directory or manifest
also works. Place a UTF-8 `ui/native.conf` next to a single file, or in the
project root's `ui/` directory. Explicit `--ui native` selects Rust when
the engine is auto; explicit `--engine infinite --ui native` is rejected.
Auto selects native if the config exists **and** there is no `ui/index.html`;
otherwise the existing web/output viewer remains. Existing UI and source
limits, no-overwrite behavior, and game/large-app rejection apply.

Run `counter.infapp/program.exe` on Windows or `counter.infapp/program`
on Linux/macOS. The normal launcher also runs the compiled UI. The standalone
executable embeds the config, source functions as native Rust functions,
UI runtime, pure Rust design tokens, and platform adapter: no source/config files,
interpreter, browser, Python, HTTP, or rustc are needed at launch. Host Rust
is required at build time. `--describe` prints the initial form without a
display; `--event ID VALUE` runs one typed event and describes the result;
`--smoke` creates widgets and closes. The reactive entry invokes the declared
view/handlers, not main(); each invocation has fresh execution quotas.
Build validates signatures without executing guest code. Invalid runtime
views or events preserve the previous state.

## Manifest

Fields are separated by literal TABs, not spaces. Header is mandatory.
The example below shows tab-separated configuration.

```text
INFINITE-NATIVE 1
state	int	0
view	view
event	increment	increment	bool	Increment
event	add	add	int	Change counter
title	INFINITE Counter
width	640
theme	dark
chrome	custom
title-height	44
title-bg	#191b18
title-fg	#f0f1ed
minimize	true
maximize	true
minimize-label	−
maximize-label	□
close-label	×
```

State types: int, float, bool, string. View signature: (state) -> string.
Handler: (state, typed input) -> state. One to 32 unique events, view and
handler names explicitly allowlisted. Width 360–1200; title height 32–80.
Theme light/dark. System chrome is default; custom chrome is Windows-only.
Custom title bar supports caption text, foreground/background, height,
dragging, minimize, maximize/restore, close, and configurable button labels.
Close remains available. The title bar stays separate from scrolling content.
System chrome remains on other platforms. On Windows, maximizing expands
the viewport but does not yet continuously reflow the fixed-width form.
Window recreation after events remains a limitation.

## Components

The tree uses literal TAB separators. It is shared across all renderers.

| Node | Fields after node name |
| --- | --- |
| row, column, grid, card, panel, toolbar, navigation, list | Children terminated by `end` |
| heading, text, badge, caption, callout, code, list-item | Text |
| spacer, divider | None |
| progress | Integer 0–100 |
| action | Event ID, legacy generic typed input |
| button | Boolean event ID, optional role: primary / secondary / outline / ghost / danger / chip |
| checkbox, switch | Boolean event ID, true/false initial value |
| input | Event ID, typed initial value |
| password | String event ID (no secret initial value) |
| select | String event ID, initial choice, 1–20 distinct allowed choices |
| slider, number | Int event ID, initial 0–100 |
| date | String event ID, Gregorian YYYY-MM-DD (1601–9999) |
| time | String event ID, HH:mm |
| color | String event ID, #RRGGBB |

The UI session rejects invalid widget payloads before invoking user handlers.
Input fields use an Apply action; views are rebuilt from state after dispatch.
The underlying OS controls are Win32, GTK 3, AppKit; system metrics vary.
Windows and GTK provide native button variants and panel surfaces; macOS
uses system alert buttons and shared label/surface colors. GTK time uses a
validated text field; Windows/macOS switch uses a checkbox.

## Native catalog and design parity

Every one of the 50 web gallery entries has an explicit native support
record in [catalog.json](../../uilibs/native-samples/catalog.json). There
are 39 runnable INFINITE examples, including partial alternatives. Each
directory contains `main.infy` and `ui/native.conf`; the portal also
offers the equivalent `.infinite` source and the Rust emission command.
Run `node tools/native-samples.mjs --check` to verify generated sources.
Native build does not read, embed or interpret infinite.css. The web
stylesheet remains unchanged. `node tools/generate-native-tokens.mjs --check`
checks exact shared color, spacing and radius values. GTK uses a small
toolkit-specific theme constructed from Rust properties, not browser CSS.

Not pixel-identical: button placement, text metrics and OS-owned controls
differ. Carousel uses previous/next, menus/dialogs/sheets use inline
panels, local chat uses one message and loading uses determinate progress.
Media, animations, timers, tooltip overlays, file selection, SVG/canvas
and full HTML semantics remain web-only. Arbitrary custom titlebar child
composition, accessibility certification and cross-platform GUI binary
are not claimed.

Trusted local small apps only; the GUI is not an untrusted-code sandbox.
