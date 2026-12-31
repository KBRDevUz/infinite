# INFINITE UI

MIT-licensed, dependency-free web design system. The same stylesheet is used by the INFINITE documentation portal.

- `infinite.css`: theme tokens, native HTML controls, layouts, typography, accessibility, selection, scrolling, cursors and compatibility styles.
- `tokens.json`: color, spacing, motion and typography contract.
- `components.json`: semantic HTML and component inventory, including legacy compatibility.
- `example.html`: complete trusted HTML document using the shared UI library.

Build with the installed INFINITE toolchain from the repository root, into a new directory:

```sh
inf web-build uilibs/example.html uilibs/infinite.css -o ui-demo
```

Open `ui-demo/index.html` locally. The CSS uses the operating-system appearance unless the root element has `data-theme="light"` or `data-theme="dark"`. Preserve normal browser keyboard and form behavior. The CSS does not activate legacy HTML or simulate native widget APIs; browser/OS-owned controls may differ. Do not inject untrusted HTML or execute untrusted code.

Copyright 2026 KBRDevUz and INFINITE contributors — [MIT](../LICENSE).

The same design system can render HTML produced by actual INFINITE code:

```sh
inf web-build uilibs/example.inf uilibs/infinite.css -o inf-ui-demo
```

The generated HTML references `app.css`, which is copied unchanged by web-build.
