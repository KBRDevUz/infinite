# HTML + CSS to INFINITE · preview 0.3.0

Open [UI Kit → Resources](https://kbrdevuz.github.io/infinite/en/uilibs/resources/#convert-ui).
Paste a fragment and a stylesheet into separate fields. Conversion runs locally.
The editor treats input as text. It neither mounts a page nor runs scripts.

## INFINITE Studio

[Open Studio](https://kbrdevuz.github.io/infinite/en/uilibs/resources/#ui-studio)
and choose an example or translate a fragment. Edit `main.infinite` and its
matching `ui/native.conf` in the same workspace. Press **Render** or Ctrl /
Command + Enter. Each render restores the initial state. Click a button,
change a field, then drag the width control. The pixel counter shows the
actual viewport. **Save code** prepares both downloads for the current edits.
Changing the example or translating again replaces the editors.

For a first test, open [Checks](https://kbrdevuz.github.io/infinite/en/uilibs/resources/#studio-checks).
Change the heading in the view string, render, then toggle the switch. The
checkbox must keep its previous state. Open [Workflow](https://kbrdevuz.github.io/infinite/en/uilibs/resources/#studio-workflow)
to exercise typed callbacks and progress. The browser uses the UI Kit CSS
for the preview. Desktop fonts, window chrome and toolkit behavior may vary.

Studio interprets a bounded subset locally. It supports functions, simple
scalar declarations and assignment, conditions, returns, arithmetic,
comparisons, print and the string helpers used by the examples. It rejects
unsupported syntax, unknown calls and excessive nesting. No shell, external
services, local files or native binaries are available to preview code.
For the full language use the CLI. Printed converter fragments are displayed
using restricted elements and styles. Plain printed text stays text.

## Forms and sizing

```html
<form>
  <h2>Preferences</h2>
  <input type="checkbox" name="Enable feature">
  <input type="checkbox" role="switch" name="Notifications" checked>
  <select name="Plan"><option>Basic</option><option>Pro</option></select>
  <button>Save</button>
</form>
```

```css
form { width: 480px; color-scheme: dark }
```

Use integral root widths from 360 to 1200 pixels. The native generator
supports single-line text, email, telephone, URL, search, masked passwords,
checkboxes, switches, numbers and ranges (0–100), dates, times, colors and
single selections. Submit text with Enter on GTK. Each generated field owns
a separate 64-character slot. Longer edits leave its saved value unchanged.
Whitespace at the edges is trimmed for display. Passwords cannot be prefilled
and are never echoed into view state. Email and URL use text widgets with no
network validation. The supported structure also includes lists, table rows,
headers and cells, preformatted code, progress, cards, columns and grids.
Use explicit closing tags except for input, br and hr. Arbitrary CSS and scripts
remain unsupported.

## Create a native app

Choose `.infinite`. Save `main.infinite` next to the `ui` directory and put
`native.conf` inside it. Both files are required. The generated view returns
an INFINITE-UI tree. A button has a typed handler that displays its label
in the status line. Replace the handler body with application logic.

```html
<article>
  <h1>Projects</h1>
  <div class="actions"><button>Save</button><button id="back">Back</button></div>
</article>
```

```css
.actions { display: flex }
#back { background: #191b18 }
```

On Windows run `inf build main.infinite -o app.exe --engine infinite --ui native`.
On Linux or macOS use `-o app`. Run the executable with `--describe` to inspect
native layout or `--event action0 true` to check Save. Normal launch uses
OS widgets. No HTML, JSON, JavaScript, web server or browser is required.

The subset also supports sections, containers, headings, short text, code,
badges, buttons, dividers and progress. Use quoted attributes, close each
element except hr, and keep text inside leaf elements. Use a single tag,
class or ID per CSS rule. ID overrides class, then tag. Inline declarations
win. The editor lists accepted values. Flex rows/columns, grids, bold text,
visibility, theme and selected button colors map to native roles. Arbitrary
colors, spacing, media queries, scripts and full browser layout are outside
this preview. OS metrics can differ. Check the generated result before shipping.

## Emit web content

Choose `.infy` and run `inf run main.infy > index.html`. The program prints the
stylesheet and fragment. Open that output in a browser or embed it in a
trusted page. The optional source.json contains the two strings html and css.
Do not treat emitted web content as sanitized third-party markup. The profiles
control generated code. Existing compiler projects still accept both suffixes.

## Review the catalog

From the repository root run `python tools/review-ui.py /path/to/inf new-review`.
Use a new output directory. The script builds the native conversion
fixtures, runs the web fixture and checks bounds and intersections across
every initial sample and review page. On Linux the review workflow also
captures GTK windows under Xvfb. The generated gallery uses numbered controls
with a legend because a single form supports 32 event IDs. Previous and Next
navigate snapshots. Use the original standalone apps for interactive tests.
All 52 entries include native source and configuration. A successful build does not
confer visual approval. Record versioned approval only after comparison with
the matching web card at the same scale and theme.

## INFINITE in Shared Host · planned

The proposed adapter would load a prebuilt package for a single request on
limited hosting. A host adapter would supply request data, return a bounded
response and dispose of request state. Initial design goals include no root,
no resident daemon, explicit file access, disabled subprocesses and per-request
time, output and memory limits. Host capabilities and isolation must be
verified before enabling execution. No shared-host engine ships in this preview.

## Open a saved example

Select the source and its matching native.conf together using the Studio file
picker. For a print program, select only the source. File contents stay in
the page. Opening a new sample replaces the editor contents. Save changes
before switching samples. Studio limits code to 64 KiB and settings to 16 KiB
on import.

The converter accepts a label wrapping a single input or select, a local
file picker, an empty time element for the live clock, ruby with rt readings,
and semantic elements including figure, figcaption and blockquote. Group
selectors with commas or combine a tag, classes and an ID. Descendant
selectors, scripts and external resources remain unsupported.
