# INFINITE UI 1.1

MIT-licensed, dependency-free web design system using the original warm white / near-black INFINITE palette. The same CSS and progressive controls script power all ten portal locales.

- `infinite.css`: full light/dark design system, including HTML controls, typography, responsive layouts, accessible states, custom scrollbars and legacy compatibility.
- `controls.js`: single-select option popup with keyboard navigation, number steps, color and temporal pickers, range, media controls, local echo chat, spinner/progress, local clock and dismissible notification. Native form controls remain the underlying values.
- `tokens.json`, `components.json`: theme contract and component inventory.
- `example.html`, `example.infy`: complete HTML and equivalent real INFINITE source.
- `infinite-css.infy`: actual INFINITE program emitting the exact shared CSS.
- On the portal UI Library page, each component example includes visible CSS and INFINITE source plus downloadable CSS, HTML and .infy files.

Compile into an unused directory:

```sh
inf web-build uilibs/example.html uilibs/infinite.css -o ui-demo --script uilibs/controls.js
inf web-build uilibs/example.infy uilibs/infinite.css -o inf-ui-demo --script uilibs/controls.js
inf run uilibs/infinite-css.infy > infinite.css
```

For an individual downloadable `sample.infy`, use `inf web-build sample.infy infinite.css -o sample-demo --script controls.js`. CSS excerpts require the shared base stylesheet. The media example additionally needs the original `test-tone.wav` and `preview.webm` beside the resulting HTML; download them from the gallery. These are independent source examples, not a new native UI syntax or compiler.

Open the generated index.html. Themes follow the OS by default; set `data-theme="light"` or `data-theme="dark"` on HTML to override. All examples run locally without a backend. Chat is an echo demonstration, not AI. File picker and browser-owned UI remain native; legacy examples are safe styling, not obsolete scripting or plugin activation. Never inject untrusted HTML.

Copyright 2026 KBRDevUz and INFINITE contributors — [MIT](../LICENSE).
