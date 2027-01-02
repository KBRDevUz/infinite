# INFINITE native UI — experimental

## Portable examples and Studio

In 0.1.0-alpha.2.1.7 the UI Kit .infinite downloads include a contiguous
header of `// @ui ` comments. Each comment contains one exact manifest line,
including its tabs. This preserves labels, handler bindings, initial state,
window dimensions and theme when moving the source alone. A sidecar
`ui/native.conf` overrides a valid header. For manifest projects continue
to use the sidecar. Auto configuration by signature is a fallback for
standalone native executables without either source of settings.

Studio uses the desktop Form layout at the selected width. It measures the
active tree again after a resize or event. Browser fonts, date pickers,
file dialogs, media backends and OS window decorations still vary. Compare
the same theme, width and settings before reporting a layout difference.
The GTK date control reserves room for a full calendar.

Windows and Linux standalone GUI payloads use a compact representation
when repeated byte sequences save space. The host also reads older raw
payloads. The macOS host has a fixed reserved payload slot.

## Generate and style a window

Run `inf ui-config main.infinite --state 0` alongside a source file with
`fn view(n: int) -> string` and at least one handler such as
`fn add(n: int, pressed: bool) -> int`. The command creates ui/native.conf
without overwriting a file. It derives IDs from matching function names,
including helpers of the same signature. Review these bindings for custom
IDs. Defaults are 0, 0.0, false or Ready according to state type.
A standalone executable build with explicit `--ui native` can infer missing
configuration in memory.

Add tab-separated rows to native.conf. Window colors use #RRGGBB for
background, surface, foreground, muted, raised, border, accent and on-accent.
Heights and spacing are integers in pixels. Height sets a minimum (100–2400).
Padding, gap and radius accept 0–48, control-height 32–128, font-size 10–32,
heading-size 12–48 and shadow 0–16. Use lowercase keys. Settings apply to
the window palette, with platform-specific widget metrics. The layout
accepts up to 256 nodes and eleven nested groups. See the portal UI guide
for a complete example.

The web library remains available unchanged: HTML/CSS/JS via `web-build`
or local authenticated `ui-serve`. Native mode does not run HTML, arbitrary
CSS or JavaScript. It shares the bounded INFINITE UI tree, transactional typed
events, shared palette and layout metrics generated from `uilibs/tokens.json` for both the INFINITE `uilibx` package and native typed constants, and native
Win32, GTK 3 or AppKit widgets. See [inventory](../../uilibs/native-components.json).

## Build a native application

```sh
inf build examples/native_counter/main.infy -o counter.exe --engine infinite --ui native
inf build examples/native_counter/main.infy -o counter.infapp --ui native
inf app-run counter.infapp --no-open
inf emit-ui-rust examples/native_counter/main.infy examples/native_counter/ui/native.conf > counter.rs
```

On Linux and macOS use a filename without .exe. A checked project, .infinite or .infy
source works. Put UTF-8 ui/native.conf next to the source or in the project
root's ui directory. Auto selects native if the config exists and no web
entry exists; explicit native selection overrides web UI. The default
INFINITE engine creates a single host executable containing verified optimized
IR, native UI config, and the dedicated precompiled `inf-app-host`. No rustc,
Cargo, browser, HTTP, Python or source files are needed to build/run an
individual app. Windows, Linux and Apple Silicon macOS are supported host
targets; Linux needs GTK3, macOS locally ad-hoc signs the image with the system
codesign tool (not notarization). Build all binaries with cargo build --bins
when developing INFINITE itself. Explicit `--engine rust` retains Rust AOT.

`--describe` prints the form headlessly; `--event ID VALUE` runs a single
event; `--events ID VALUE ...` runs a sequence, and `--smoke` creates actual
native widgets and closes. State and events are checked, with transactional
updates and fresh quotas. The reactive entry invokes the declared view and
handlers, not main(). Build does not execute guest code. Rebuild existing Windows applications to receive the GUI subsystem (no extra console). Win32, GTK and AppKit keep their native windows alive while applying events; unchanged state does not rerender, and compatible widgets retain their identity even when panel geometry changes. Structural changes rebuild content only. AppKit uses inline buttons inside a scrollable NSWindow.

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
Handler: (state, typed input) -> state. One to 64 unique events, view and
handler names explicitly allowlisted. Width 360–1200; title height 32–80.
Theme light/dark. System chrome is default; custom chrome is Windows-only.
Custom title bar supports caption text, foreground/background, height,
dragging, minimize, maximize/restore, close, and configurable button labels.
Close remains available. The title bar stays separate from scrolling content.
System chrome remains on other platforms. On Windows, maximizing expands
the viewport but does not yet continuously reflow the fixed-width form.
Native controls remain fixed-width; arbitrary responsive browser layout is not implemented.

## Components

The tree uses literal TAB separators. It is shared across all renderers.

| Node | Fields after node name |
| --- | --- |
| row, inline, column, grid, card, panel, toolbar, navigation, list | Children terminated by `end`; inline wraps content-sized buttons and badges |
| heading, text, caption, callout, code, list-item | Text |
| badge | Text, or role followed by TAB and text: primary / success / warning / danger / outline |
| spacer, divider | None |
| progress | Integer 0–100 |
| action | Event ID, legacy generic typed input |
| button | Boolean event ID, optional role: primary / secondary / outline / ghost / danger / chip |
| checkbox, switch | Boolean event ID, true/false initial value |
| input | Event ID, typed initial value |
| timed-input | String event ID, initial text; elapsed milliseconds and text supplied on Apply |
| password | String event ID (no secret initial value) |
| select | String event ID, initial choice, 1–20 distinct allowed choices |
| slider, number | Int event ID, initial 0–100 |
| date | String event ID, Gregorian YYYY-MM-DD (1601–9999) |
| time | String event ID, HH:mm |
| color | String event ID, #RRGGBB |

The UI session rejects invalid widget payloads before invoking user handlers.
Use Enter in text fields. Checkboxes, switches, sliders and single selections dispatch their values directly. Timed actions still use Apply.
The underlying OS controls are Win32, GTK 3, AppKit; system metrics vary.
All three adapters use shared button roles and panel surfaces; Mac buttons are inline native controls with generated palette styling. GTK time uses a
validated text field. Windows draws a toggle and macOS uses NSSwitch.

## Native catalog and design parity

Every one of the 52 web gallery entries has an explicit native support
record in [catalog.json](../../uilibs/native-samples/catalog.json). There
are 52 runnable INFINITE examples, including partial alternatives. Each
directory contains `main.infy` and `ui/native.conf`; the portal also
offers the equivalent `.infinite` source and the Rust emission command.
Run `node tools/native-samples.mjs --check` to verify generated sources.
Native build does not read, embed or interpret infinite.css. The INFINITE VM and OS renderer are precompiled in the runtime, not self-hosted machine code. The web
stylesheet remains unchanged. `node tools/generate-native-tokens.mjs --check`
checks exact shared color, spacing and radius values. GTK uses a small
toolkit-specific theme constructed from Rust properties, not browser CSS.

Button placement, text metrics and OS controls differ. The carousel has
previous and next controls. Menus, dialogs and sheets use inline panels.
Local chat retains one message. Loading includes five motion examples and
a progress bar. The host accepts static outlines and local media as described
below. Remote frames, full HTML semantics and plugin execution are unsupported.

Trusted local small apps only; the GUI is not an untrusted-code sandbox.

### Trusted host wizard

Setup and uninstall retain the same native window across review, progress and result. The host reads all existing input values before review, uses a 200 ms native timer only while work is active, and ignores window-close until the worker completes. The progress indicator reports completed managed phases, not a time estimate. The native smoke exercises real review/back/confirm, progress timer and finish without changing files.

## Convert an HTML fragment

Use the [UI translator guide](UI_TRANSLATOR.md) for a two-button example,
the supported CSS subset and the combined catalog review application.

## Local widgets in alpha.2.1.5

A leaf consists of `widget`, a tab and one identifier. A widget owns its
platform state. It has no event payload and never gives the program a path,
file bytes or network access. The parser rejects any extra argument.

| Identifier | Behavior |
| --- | --- |
| clock, utc | Show the system time in local time or UTC. |
| file | Select a single local file and display the selection. |
| scroll | Select and scroll the built-in seven-line example independently. |
| tone | Play the bundled WAV on demand. Linux requires a PulseAudio-compatible server. |
| poster, video | Show the stopped or playing silent demo. GTK and AppKit use a 240 × 135 animation. Win32 draws the time grid. |
| vector | Display the infinity mark using native text or drawing. |
| motion | Use the platform motion indicator. Swap out this leaf to stop. |

Use these fixed presentations for local demos. They cannot load arbitrary
video, web frames, plugins or SVG source. Font coverage controls Japanese
annotations. Tooltips follow GTK and AppKit defaults. Windows uses visible
button text. Group containers, the view function and typed events remain
available for composing these leaves. For runnable examples see
[clock](../../uilibs/native-samples/clock/main.infy) and
[media](../../uilibs/native-samples/media/main.infy).

The motion gallery uses fixed leaves named fade, slide, scale, pulse, spin,
bounce, flip and shimmer. Switch to still to stop the effect. Native adapters
share a 1.8 second transform cycle. AppKit uses text size for the horizontal
flip and system controls can render at a different refresh rate.

## Native drawing and selected media in alpha.2.1.6

The draw: widget accepts paths separated by slash. Separate points with
spaces and write each point as x,y using integers from 0 to 1000. Each
path needs at least two points. The renderer accepts up to 256 points
across all paths. GTK uses Cairo, Win32 uses GDI and AppKit uses NSBezierPath.
The [translator](UI_TRANSLATOR.md) creates these values from SVG.

The media widget opens a system file picker. Install ffplay separately at
/usr/bin/ffplay, /usr/local/bin/ffplay, /opt/homebrew/bin/ffplay,
C:\ffmpeg\bin\ffplay.exe or C:\Program Files\ffmpeg\bin\ffplay.exe.
The host streams the selected file to the player on stdin. Guest code cannot
supply a path. Playback opens a separate window. It requires an installed
decoder and a streamable file. Formats requiring seeks or linked resources
may fail. The bundled demo remains usable without this player.

## Reusable native components

Place `use ui;` above the first function. Each helper returns tree rows.
Join fragments with a newline and add the header once. Labels and values
are single-line fields. The gauge clamps its percentage to 0–100.

~~~inf
use ui;
fn view(n: int) -> string {
    return "INFINITE-UI 1\n" + ui.metric("Count", convert.int_string(n))
        + "\n" + ui.gauge("Power", n) + "\nbutton\tadd";
}
fn add(n: int, b: bool) -> int { return n + 1; }
fn main() {}
~~~

Other fragments include `ui.profile(name, description, status)`,
`ui.timeline_entry(time, title, detail)`, `ui.loading(message)`,
`ui.breadcrumb(parent, current)`, `ui.empty_state(title, reason)` and
`ui.key_value(key, value)`. All arguments in this list are strings.

### Compact controls

Rows and toolbars containing only single-symbol buttons use square controls
and wrap when space runs out. Named HTML radio groups translate to mutually
exclusive buttons. Their selected state is stored independently of checkboxes
and switches. Native symbols depend on the installed font. Platform file
choosers, calendars and media controls retain their system behavior.

Windows date/time fields use a themed keyboard-accessible parts menu with explicit Apply. Date choices use the Gregorian range 1601–9999; changing a month or year clamps the day to a valid date. The multiline example retains selection and clipboard support while drawing its own scroll track.
