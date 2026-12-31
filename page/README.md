# INFINITE developer portal

Static, multipage, ten-language site. No remote frontend runtime, font or analytics dependencies.

From the repository root:

```sh
node tools/docs-site.mjs
node tools/test_docs_site.mjs
python -m http.server 8080 --directory page
```

Open http://localhost:8080/. The root and locale landing pages are committed; the generator emits the other 170 localized routes and copies the public library assets before Pages upload. Do not hand-edit generated HTML. Portal templates and translations live in `tools/portal*.mjs`; release and guide content comes from `docs/content.json`. The existing New/history rollover policy remains unchanged. `uilibs/infinite.css` and JSON files are the shared source design system. Site-specific layout is in `page/style.css`. Package signatures are extracted from `packages/*/src/lib.infy`.

Runtime CSS/JS and UI downloads use a deterministic content-derived revision path under `assets/revisions/` to avoid stale browser/CDN assets after a deployment. Stable canonical assets remain available. Do not hand-edit generated HTML or these revision directories.
