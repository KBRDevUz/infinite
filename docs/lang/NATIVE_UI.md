# Native Rust UI — experimental

The web library remains available unchanged: HTML/CSS/JS via `web-build`
or local authenticated `ui-serve`. Native mode does not run HTML, arbitrary
CSS or JavaScript. It shares the bounded INFINITE UI tree, transactional typed
events, exact palette and spacing tokens from `uilibs/infinite.css`, and native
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
UI runtime, CSS tokens, and platform adapter: no source/config files,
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

The existing INFINITE-UI 1 tree supports row, column, grid, card, heading,
text, badge, divider, progress, and typed action. New leaves:

- `caption<TAB>text`: secondary label.
- `callout<TAB>text`: status/information label.
- `button<TAB>event-id`: direct button for a configured bool handler,
  sending true, without an input field.

The same tree works with the authenticated browser session, and is rendered
by the existing Python/Tk optional adapter. Native GTK and Win32 use shared
palette colors for supported controls; AppKit combines shared label colors,
system appearance and shared layout metrics. Platform-owned control states,
font metrics, card borders, DPI and window chrome differ. Arbitrary UI
library samples (calendar, carousel, media, chat, animation, advanced menus
and navigation, CSS grid/flex rules) still require the web renderer. No
pixel-identical CSS parity, complete native widget toolkit, arbitrary
custom titlebar child composition, accessibility certification or
cross-platform GUI binary is claimed.

Trusted local small apps only; the GUI is not an untrusted-code sandbox.
