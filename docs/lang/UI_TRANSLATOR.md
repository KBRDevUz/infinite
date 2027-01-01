# HTML + CSS to INFINITE · preview 0.1.0

Open [UI Kit → Resources](https://kbrdevuz.github.io/infinite/en/uilibs/resources/#convert-ui).
Paste a fragment and a stylesheet into separate fields. Conversion runs locally.
The editor treats input as text. It neither mounts a page nor runs scripts.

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

The initial subset supports sections, containers, headings, short text, code,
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
Use a new output directory. The script builds the two native conversion
fixtures, runs the web fixture and checks bounds and intersections across
every initial sample and review page. On Linux the review workflow also
captures GTK windows under Xvfb. The generated gallery uses numbered controls
with a legend because a single form supports 32 event IDs. Previous and Next
navigate snapshots. Use the original standalone apps for interactive tests.
Web-only pages display the unsupported feature. A successful build does not
confer visual approval. Record versioned approval only after comparison with
the matching web card at the same scale and theme.

## INFINITE in Shared Host · planned

The proposed adapter would load a prebuilt package for a single request on
limited hosting. A host adapter would supply request data, return a bounded
response and dispose of request state. Initial design goals include no root,
no resident daemon, explicit file access, disabled subprocesses and per-request
time, output and memory limits. Host capabilities and isolation must be
verified before enabling execution. No shared-host engine ships in this preview.
