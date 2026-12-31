# INFINITE UI 1.1

MIT-licensed, dependency-free web design system using the original warm white / near-black INFINITE palette. The same CSS and progressive controls script power all ten portal locales.

- `infinite.css`: full light/dark design system, including HTML controls, typography, responsive layouts, accessible states, custom scrollbars and legacy compatibility.
- `controls.js`: single-select option popup with keyboard navigation, number steps, color and temporal pickers, range, media controls, local echo chat, spinner/progress, local clock and dismissible notification. Native form controls remain the underlying values.
- `tokens.json`, `components.json`: theme contract and component inventory.
- `example.html`, `example.inf`: complete HTML and equivalent real INFINITE source.
- `infinite-css.inf`: actual INFINITE program emitting the exact shared CSS.
- On the portal UI Library page, each component example includes visible CSS and INFINITE source plus downloadable CSS, HTML and .inf files.

Compile into an unused directory:

```sh
inf web-build uilibs/example.html uilibs/infinite.css --script uilibs/controls.js -o ui-demo
inf web-build uilibs/example.inf uilibs/infinite.css --script uilibs/controls.js -o inf-ui-demo
inf run uilibs/infinite-css.inf > infinite.css
```

For an individual downloadable `sample.inf`, use `inf web-build sample.inf infinite.css --script controls.js -o sample-demo`. CSS excerpts require the shared base stylesheet. The media example additionally needs the original `test-tone.wav` and `preview.webm` beside the resulting HTML; download them from the gallery. These are independent source examples, not a new native UI syntax or compiler.

Open the generated index.html. Themes follow the OS by default; set `data-theme="light"` or `data-theme="dark"` on HTML to override. All examples run locally without a backend. Chat is an echo demonstration, not AI. File picker and browser-owned UI remain native; legacy examples are safe styling, not obsolete scripting or plugin activation. Never inject untrusted HTML.

Copyright 2026 KBRDevUz and INFINITE contributors — [MIT](../LICENSE).
