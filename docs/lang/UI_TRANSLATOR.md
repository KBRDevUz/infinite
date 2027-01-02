# HTML + CSS to INFINITE · preview 0.7.0

## Studio Run and script translation

Run executes checked INFINITE IR locally in a dedicated WebAssembly worker.
Use Stop to discard the session. The worker has a 128 MiB memory ceiling and
a 30 second timeout per operation. Host I/O, native extensions and desktop
processes require the installed tools. Run and Render use the same checked VM. For UI programs the worker also
calculates desktop layout boxes. Run prints console output literally. Render
can display the restricted HTML and CSS produced for .infy.
Auto .conf uses the same inference as the CLI. Ctrl+Enter runs the current
source. Choose Console to run main when a file also declares a view, or
choose Native UI to use the configured view. The expanded editor closes
with Escape. The editor inserts a tab in configuration fields and four
spaces in source. Shift+Tab moves keyboard focus out of the editor.

Clear HTML and CSS for console translation. Use explicit semicolons,
declarations with initializers, numeric arithmetic, comparisons, if/else,
while blocks, standalone increments and console.log with one expression.
Counted for loops require a declared mutable counter, a condition, an
assignment or increment and a braced body. Named functions use immutable
integer parameters and return an integer. Define them before use. Top-level
const arrow functions use the same integer signature. For example,

~~~js
const twice = n => n * 2;
const add = (a, b) => a + b;
console.log(Math.max(0, twice(add(10, 11)), 8));
~~~

Chained string operations include trim, toLowerCase, toUpperCase, startsWith,
endsWith, includes, repeat, replaceAll and length. INFINITE counts Unicode
scalar values, so the result can differ from JavaScript UTF-16 length.
Use else if for several conditions. Compound assignments include %=.
 Math.abs,
Math.min, Math.max and Math.pow map to checked integer operations. No
closures, var hoisting, break, continue or implicit type conversion.
INFINITE type and division semantics apply. JavaScript coercion, async,
imports and general DOM manipulation are unsupported. Translation is a
source transformation and Run checks the generated code.

~~~js
let n = 0;
while (n < 6) { n++; }
console.log(n * 7);
~~~

For a native counter use HTML `<output id="v">0</output><button id="up">+</button>`
with the following JavaScript. Multiple buttons can increment or decrement
the same integer. Use one output and no form inputs. ID-only querySelector,
onclick assignments and function() callbacks are supported. A handler
may reset to an unsigned integer literal or apply +=, -= or *= before
assigning the counter to textContent or innerText. The initial integer may
be negative. A const alias can refer to an element selected by ID. Prefix
increments and assignments such as n = n + 2 are also supported.

~~~js
let n = 0;
document.getElementById("up").addEventListener("click", () => {
  n++;
  document.getElementById("v").textContent = n;
});
~~~

Set root group background, color, border-color and accent-color in hex.
Padding, gap, border-radius, font-size and height use whole pixel values.
Dialog maps to a card, meter to progress and output to a callout.

Open [Translator](https://kbrdevuz.github.io/infinite/en/translator/).
Paste a fragment and a stylesheet into separate fields. Select a target and convert.
Use the Studio arrow to transfer the result once in the current tab. This
requires session storage. Download both files if storage is blocked.
The editor treats input as text. It neither mounts a page nor runs scripts.

## INFINITE Studio

[Open Studio](https://kbrdevuz.github.io/infinite/en/studio/)
and choose an example or translate a fragment. Edit `main.infinite` and its
matching `ui/native.conf` in the same workspace. Press **Render** or Ctrl /
Command + Enter. Each render restores the initial state. Click a button,
change a field, then drag the width control. The pixel counter shows the
actual viewport. **Save code** prepares both downloads for the current edits.
Changing the example or translating again replaces the editors.

For a first test, open [Checks](https://kbrdevuz.github.io/infinite/en/studio/#studio-checks).
Change the heading in the view string, render, then toggle the switch. The
checkbox must keep its previous state. Open [Workflow](https://kbrdevuz.github.io/infinite/en/studio/#studio-workflow)
to exercise typed callbacks and progress. The browser uses the UI Kit CSS
for the preview. Desktop fonts, window chrome and toolkit behavior may vary.

Studio executes checked IR in a bounded worker. Use Ctrl+S or Command+S to
prepare downloads. The width control recalculates the active layout without
rerunning main or resetting the current form. It rejects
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

Use integral root widths from 360 to 1200 pixels. Colors accept opaque
three- or six-digit hex and integer rgb(). One rem maps to 16 pixels.
A shared button/input height maps to control-height, and a heading size
maps to heading-size. These settings apply to the entire window. Conflicting
control heights produce a translation error. A reset button restores the
initial fields of the generated single-state form. The native generator
supports single-line text, email, telephone, URL, search, masked passwords,
checkboxes, switches, numbers and ranges (0–100), dates, times, colors and
single selections. Submit text with Enter. Link a separate label to its input with for and id. Large vertical gaps in columns, lists and cards map to discrete spacers. Horizontal gaps use the native theme. Each generated field owns
a separate 64-character slot. Longer edits leave its saved value unchanged.
Whitespace at the edges is trimmed for display. Passwords cannot be prefilled
and are never echoed into view state. Email and URL use text widgets with no
network validation. The supported structure also includes lists, table rows,
headers and cells, preformatted code, progress, cards, columns and grids.
Use explicit closing tags except for input, br and hr. Arbitrary CSS and scripts
remain unsupported.

## Create a native app

Choose `.infinite`. The downloaded source carries settings as leading
`// @ui ` comments. Keep the header when copying the file. A separate
`ui/native.conf` takes precedence when present. The generated view returns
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
element except hr, and keep text inside leaf elements. Combine tags, classes and IDs in selectors. ID overrides class, then tag. Inline declarations
win. Flex rows/columns, grids, bold text,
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
with a legend because a single form supports 64 event IDs. Previous and Next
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

Open the portable source alone, or select both the source and native.conf
in Studio. For a two-file project, the selected configuration takes priority. For a print program, select only the source. File contents stay in
the page. Opening a new sample replaces the editor contents. Save changes
before switching samples. Studio limits code to 1,000,000 bytes and settings to 32 KiB
on import.

The converter accepts a label wrapping a single input or select, a local
file picker, an empty time element for the live clock, ruby with rt readings,
and semantic elements including figure, figcaption and blockquote. Group
selectors with commas or combine a tag, classes and an ID. Descendant and direct child selectors are supported. Inline script tags and external resources remain unsupported.

## Local documents and media

The native translator accepts 128 KiB of combined input, up to 320 parsed
elements per document, 512 selectors and 2,048 UTF-8 bytes per text leaf.
The generated UI must fit 256 nodes, eleven nested groups and 64 events.

~~~html
<article>
  <svg viewBox="0 0 200 100"><path d="M10 50 Q100 0 190 50"/></svg>
  <math><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></math>
  <iframe srcdoc="&lt;p&gt;Local panel&lt;/p&gt;"></iframe>
  <video controls></video>
</article>
~~~

SVG supports monochrome outlines of lines, polylines, polygons, rectangles,
circles, ellipses, groups and M/L/H/V/C/S/Q/Z paths. Coordinates are scaled
to fit a 2:1 drawing area. Curves are sampled. The limit is 256 points and
2,048 bytes per drawing. Paint attributes, rounded corners, transforms,
filters and animation are outside this profile. MathML supports scripts and roots. A final fraction is stacked when depth allows. Nested fractions use grouped linear notation. Native frames, objects and embeds use
static srcdoc, inline fallback or percent-encoded data:text/html and
data:image/svg+xml. Remote documents and executable plugins are excluded.

Empty audio and video elements emit a local media picker. Select a file
in the running app. Studio uses browser codecs and releases local blob URLs
when the preview changes. Desktop playback uses [ffplay](NATIVE_UI.md).
These document and media extensions apply to the native target only.
