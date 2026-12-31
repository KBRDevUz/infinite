# INFINITE — next AI engineering handoff

## Latest desktop build / setup work (alpha.2.1.3)

Native UI source and web CSS remain separate; default Windows/Linux desktop build packages verified IR with the existing runtime. Three desktop examples, native installer wizard, and release asset verification are in this candidate. Follow STATUS/TASKS and exact release gates.


## Alpha.2.1.2 release candidate — editor improvements

Keep exact CI verification before merging/publishing. Version 0.1.0-alpha.2.1.2, VSIX 0.2.4 and five other editor packages 0.1.2. User explicitly requested release. The graphical UI is local browser-app based, not native WebView, and unsigned; do not claim otherwise. Existing main 41b317f28ad9e9aa80444241e15a4b15318c8310 contains tested UI 1.5. New changes must pass local static tests, hosted browser/editor checks and three-host strict package verification before exact version release.


## 2026-12-31 — UI 1.5 graphical installer candidate

The new `src/bin/installer/gui.rs` embeds the local wizard from `src/bin/installer/ui/` and the exact shared CSS/runtime. No-argument launch uses GUI; `--gui --no-open` emits a private local URL for headless tests. Explicit terminal flags still work. Keep all existing package/extension/recovery safeguards. Verify formatting, compilation, actual packaged graphical install/upgrade/remove (including Windows temporary worker), real browser behavior and deployed portal. Do not publish a compiler release without authorization.

## 2026-12-31 — UI 1.4 component catalog

The canonical mapping and localized category labels live in `tools/portal-catalog.mjs`. Generated portal routes are `/<locale>/uilibs/<category>/`, with singular `uilib/` redirects. Update the manifest, sample generator and browser/static tests together for any new component. Preserve one canonical gallery per sample, stable historical download aliases, palette, localized picker semantics, and motion accessibility. Verify exact CI and GitHub Pages revision; do not publish a binary release for website-only updates.

## 2026-12-31 — UI 1.3 continuation

Current UI-only candidate adds 27 component sample families and replaces anchored temporal pickers with top-layer calendar/clock modals. Verify exact branch CI, particularly `tools/test_portal_browser.cjs` (analog clock, month names, short viewport footer, all new interaction groups). Do not release the toolchain for this documentation-only change. Preserve the original CSS tokens, native form values, `.infy`/`.infinite` suffixes and immutable Pages revisions. Material Web and ReUI attribution is in `uilibs/third-party/NOTICE.md`.


**Owner:** KBRDevUz  
**Latest verified website baseline:** `60de7bfcfd87fbf787966e43551aa1f49937c3ca` (PR #11)  
**Repository:** https://github.com/KBRDevUz/infinite  
**Live site:** https://kbrdevuz.github.io/infinite/uz/  
**Live component gallery:** https://kbrdevuz.github.io/infinite/uz/uilibs/  
**Date:** 2026-12-31 (Asia/Tashkent)

## Live Pages cache correction — 2026-12-31

The owner explicitly requested merging PR #12. Exact e355ef9 passed all three host jobs and package verification (run 52936508917). PR merged as 9eadd9fa547dc065dcc24947e1c7ad9d5bb25506 and Pages deployment 52938123082 succeeded. A live browser exposed OLD CSS and JS with the NEW HTML because runtime paths were unchanged; three columns and overflow appeared despite hosted tests passing. Content-addressed UI revisions now bind every generated page and its downloadable assets to matching bytes. Local checks passed (181 routes, CSS-change regression). Check corrected Pages deployment and live gallery before claiming success. Binary release remains separate, not authorized.

## Current checkpoint — owner resumed work

Continue PR #12, branch `feature/source-extensions-infy-infinite-20261231`. The source-extension migration including the LSP fix passed push CI 52934184292 at `e8da7477a184bfde575f999958fe0681991af76b`. UI 1.2 implementation now covers sections 1–9 and 11 in code (catalog, safe modern replacements, icons, localized temporal pickers, actual local chat recording, source downloads, sidebar, hosting status). The 10-locale docs generator and static portal checks passed: 357 generated files and 181 localized pages. Hosted Chromium / docs / VSIX job 163889763960 on fd0a33bf12591edf6bb8a96695054f979790ec74 passed, including the real microphone recording using an explicitly fake test device. The follow-up improved historical media player layout; hosted job 163890909893 (run 52936213748, dacdbd1565c3717348fd3e7677cc5aaf842a1c71) passed all ten localized month checks, actual sidebar width and real media rate/volume/fullscreen, alongside all previous portal checks. The default authenticated local web UI session additionally embeds the shared UI stylesheet, with its existing CSP, native control semantics and trusted style layering preserved. Full latest candidate CI and package verification still required; local Chromium binary unavailable. Use hosted verification. No release or merge to main yet. Preserve published Alpha 2.1.1 until the owner approves the new release.

## Start here — important

The maintainer asked the next AI to implement the work below because their current usage limit is nearly exhausted. This document records the original requirements and the checkpoint below; distinguish implemented code from verified features. Read AGENTS.md, HANDOFF.md, GOAL.md, STATUS.md, TASKS.md, ROADMAP.md, DECISIONS.md and docs/lang/LANGUAGE.md. Fetch the actual newest main and inspect CI before editing. Continue from the current implementation; do not start the site over. Work in one focused branch/PR from latest main. Preserve user code and existing tests.

**Do not replace the original INFINITE UI.** It was restored in PR #11: warm white `#fafaf8`, near-black slightly olive `#111210`, monochrome infinity brand, existing original geometry and accent system. Keep the original light/dark design, ten fully localized portal languages, RTL Arabic, 181 routes/pages, download links, release history, New-to-existing rollover, shared CSS/JS and real code samples. Do not return to the blue design. Keep Japanese installer locale and existing translations. Do not publish a new toolchain release without explicit owner authorization.

Verified baseline: branch Actions #179 (run 52916707152) and #180 (run 52916712961) passed documentation/Chromium and Linux, Windows, macOS Rust jobs; independent package verification passed on push. Main Actions #181 (52917310382) passed all required jobs. Pages #5 (52917310345) built and deployed successfully. Browser confirmed both exact palette values, 69 download links, and both original 5-second test media assets loading with duration 5. These results apply to the previous baseline only. That is historical baseline evidence; see the current checkpoint before acting.

## 1. Home / navigation card layout — screenshot 1 (P0)

User screenshot shows three route cards ("O‘rnatish", "Til va ma’lumot turlari", "Dvigatellar va native kompilyatsiya") in one row. The longest description forces the whole row excessively tall; the first two short cards vertically center their content and have large empty gaps.

- Inspect the actual route card markup in `tools/portal.mjs` and `.route-grid`, `.route-card`, `.route-card p` in `page/style.css`.
- Use natural, balanced card layout, top-aligned icon/title/description/action; provide appropriate gap and readable text. Keep link target and full documentation reachable; do not hide substantive content. Condense card summaries where appropriate in **all ten locales**, with full details remaining on destination pages.
- Avoid fixed-height card hacks, clipping and overflow. Use responsive 2-column card sections where appropriate, 1 column on narrow screens, maintain spacious rhythm and RTL.
- Browser acceptance: test real home at desktop/tablet/mobile in dark/light; shortest and longest cards do not have excessive dead space; heading and description start consistently, arrows are aligned, all links work.

## 2. Truly custom scrollbars (P0)

Screenshots show browser-default looking sidebar and code-block scrollbars. Style the full portal and actual reusable UI library, not only the main document or one demo.
- Shared `uilibs/infinite.css`: custom track, thumb, hover/active state, minimal rounded edge, correct contrast for original dark/light palette; support Chromium/WebKit pseudo-elements and Firefox `scrollbar-width` / `scrollbar-color`. Beware standards declarations overriding WebKit pseudo-element rules on Chromium; verify actual computed and visible results rather than only checking selector strings.
- Apply to document, sidebar, code panes, data tables, textareas, dropdown/options, date/time popovers, chat log, modals, all scroll containers (vertical AND horizontal).
- Do not remove usable scrolling, block wheel/touch/keyboard or make thumbs too narrow to use. Respect forced-colors/reduced motion and platform scrollbar preferences. Native inaccessible browser/OS overlays are a limitation, not a claim of universal styling.
- Acceptance: manually visually inspect scroll thumb/track/hover on sidebar, long code and horizontal table, light/dark; automated horizontal and vertical scrolling, no unintended page overflow.

## 3. Brand icons and consistent SVG icon system (P0)

Use real brand icons (Font Awesome Free Brands, e.g. the appropriate `fab` icons, or another legitimately licensed brand icon set). Use local bundled SVG/assets rather than third-party CDN dependencies; preserve original INFINITE infinity logo and existing icon style. Include license/attribution, use only relevant permitted brand marks (GitHub, Windows, Linux, Apple/macOS, Python/PHP, VS Code/Cursor/etc where a legitimate icon exists). Do not invent trademark affiliations. Use generic icons if no suitable licensed brand asset is available.
- Replace Unicode-glyph stand-ins in interactive controls with accessible SVG line icons: calendar, clock, date/time picker previous/next, play/pause, mute/volume, fullscreen, send, microphone, attachment/plus, chevrons, sidebar collapse/expand, etc.
- Buttons need human-readable localized `aria-label`, visible focus, tooltips where useful, and correct state-dependent icons. No icon-only unlabeled actions. Keep sizes, stroke weights and spacing consistent.
- Update the reusable control implementation (`uilibs/controls.js`), portal icon catalog (`tools/portal.mjs`), shared CSS, inventory and examples. Test both themes and RTL.

## 4. Backend documentation — in development, normal hosting (P0)

In the portal's backend section, roadmap and related docs, explicitly state **backend hosting support is under development** for:
- ordinary/shared hosting supporting PHP, and
- hosting environments supporting Python.

Translate in all ten portal/documentation languages. Explain the goal (deployment adapters/bridges for common hosting environments) and separate it from already-existing locally hosted backend/runtime capabilities. Do not claim PHP/Python integration is implemented, that INFINITE runs directly on every shared host, or that arbitrary untrusted code is safely sandboxed; shared hosting often cannot run persistent native binaries. Keep existing local backend documentation accurate. This request is for truthful planned-status messaging, not a fabricated supported feature or unapproved public service. If the owner later explicitly asks for real bridges, design and test them separately with a documented security model.

## 5. Date / month / week / time UX (P0)

Current custom temporal controls exist in `uilibs/controls.js` (`enhanceTemporal`, `isoWeek`, `weekDate`), gallery markup in `tools/portal.mjs`, styles in `uilibs/infinite.css`. Improve the actual widgets.
- Replace ending glyphs in date/time inputs with a proper SVG calendar or clock icon; distinct datetime affordance as appropriate.
- Month picker must display localized full month names (e.g. January in English, Yanvar in Uzbek, not M01 or bare month number). Use `Intl.DateTimeFormat` with month:'long', locale-aware labels and appropriate formatting for every portal language; internally retain valid ISO date/month/week values. Do not store translated date text as native input values.
- Improve calendar nav, year/month selection, today/clear/apply/cancel, selected/today/disabled states, sensible min/max, leap years, ISO week and month boundaries, and off-screen popup placement. Use native actual form values and events; no hard-coded replacement month list for a single locale. Time picker should be a polished hour/minute/seconds UI with keyboard input and step buttons, correct configured steps, 12/24-hour localized presentation without corrupting the value. Focus/keyboard/Escape/Tab, RTL and reduced motion must work.
- Acceptance: January/December and locale changes (including Uzbek, English, Russian, Arabic and Chinese), date rollover, disabled/respect constraints, time including seconds, exact native value and form reset. Check 390px mobile and desktop. Popup must not be covered by other cards.

## 6. Fieldset and file input alignment (P0)

User reports Fieldset and file control heights do not align with other form controls. Audit `.input-grid`, `.ui-field`, `fieldset`, `legend`, `input[type=file]` and `::file-selector-button` in shared CSS and gallery markup.
- Match label rhythm and control-height tokens. File selector should have a polished button, filename/empty state, multiple/disabled/error states where applicable, preserve real native input/selection and keyboard accessibility. The OS chooser itself is native and cannot be universally restyled.
- Fieldset with legend and checkbox should be intentionally aligned with adjacent grid items, with reasonable min-height for same-row controls rather than huge padding or clipped contents. Retain actual grouping semantics.
- Check keyboard, long filenames on mobile, no layout overflow, both themes.

## 7. Audio/video and HTML copy (P0)

Current `enhanceMedia` has actual playback, seeking, volume/mute, speed and fullscreen; demo WAV/WebM are original local assets in `page/assets/media/`. Polish actual controls instead of just adding a skin.
- Replace all text/glyph control symbols with SVG icons (play/pause state, muted/unmuted volume, seek, fullscreen enter/exit). Match old monochrome UI and custom select/range styling. Make video responsive, aspect-ratio correct, controls not overlaying/obscuring the image inappropriately, playable via explicit user action; handle errors and loading with localized messages. Preserve fallback native controls when enhancement unavailable. Do not autoplay sound.
- Test real video frame progress, play/pause, seek, speed, volume, mute and fullscreen, not just presence of icons or duration. Verify real GitHub Pages assets, MIME, duration and supported codecs on browser; supply alternate source only if necessary with verified assets. Test audio and video at mobile and desktop widths. No copyrighted sample media.
- Every component example should have visible copyable **HTML code** as well as CSS and INFINITE source; retain downloadable HTML/CSS/source and shared JS. Extend `tools/portal-ui-samples.mjs`, sample UI in `tools/portal.mjs`, source highlighting and existing copy handler (`page/assets/portal.js`). Copy must yield exact source, not only CSS or a rendered demo. Keep generated sample programs executable and downloads self-contained or document necessary assets.

## 8. Resizable/collapsible sidebar (P0)

Implement true expand and collapse control and an actual draggable/keyboard-accessible resizing boundary for desktop navigation. Use `page/style.css` (currently `--sidebar`, `.sidebar`, `.site-shell`) and portal markup/JS. Persist user width and collapsed state in localStorage with safe bounds and sensible default. Use real buttons with accessible labels/expanded states, icon-only mode with accessible tooltips, visible handles, keyboard arrow control and reset. RTL drag direction must work. On mobile keep accessible existing menu/drawer; no broken width or horizontal overflow. When resized, main content and gallery grids adapt.

## 9. UI Library width, many more components, textbox and chat (P0)

User screenshot 2 shows a very narrow Button component card: only about 310px wide, nested code card is narrower, code header breaks "Buttons · CSS" into tiny fragments and copy control consumes the available width. Three cards per row are too dense.
- Give gallery a dedicated responsive grid: **maximum 2 component cards per desktop row**, 1 at narrow width/when sidebar consumes space. Do not change unrelated catalogue grids globally. Limit nested horizontal padding/borders; title/copy header uses purposeful wrapping (title can use one or two readable lines, not character-by-character). Code content can scroll horizontally when necessary, but its header and buttons always stay inside. Allow full-width source panel for long samples, readable font, custom scrollbar, no full-page horizontal overflow. Ensure a narrow screen does not break nested `.ui-card`, `.code`, `.code-head` etc.
- Improve textbox and textarea: plain, email/search/password (show/hide password where appropriate), read-only/disabled/focus/error, helper/counter, leading/trailing icons, clear/search controls, multi-line editing, auto-grow and validation. Implement real interactions; preserve native field semantics.
- Improve Chatbox: proper accessible composer with auto-growing **textarea**, attachment plus icon, microphone voice-send control, and send icon **inside the composer area** (not externally beside a plain input). Provide send with Enter and Shift+Enter newline (document behavior), disabled empty state, keyboard navigation, message layout and overflow, optional attachments preview/remove, and message time. Voice sends must be real functionality only if implemented: explicitly requested microphone permission on user click, actual local recording with MediaRecorder where supported, preview/play, cancel/remove and explicit send; fallback honest unsupported state. Keep current chat as clearly marked local demo/echo unless there is a real backend; no invented AI, no upload to remote server, no background microphone. Handle permission denial, insecure contexts, unsupported browsers and resource cleanup. Local attachments must not be uploaded without user consent.
- Add meaningful working examples (suggested groups: breadcrumbs, pagination, tabs, accordion, tooltip, toast/notification, modal, command/search field, segmented control, badges, skeleton/loading, avatar, progress/stepper, alert, file dropzone, timeline, keyboard, list/table, calendar, media, form states). Reuse actual shared CSS/JS, and show/download corresponding CSS, HTML and INFINITE samples. Do not add decorative placeholders or lose existing legacy safe examples.
- Acceptance: wide desktop and 1024/768/390px, expanded/collapsed/dragged sidebar, long translated labels, RTL, source expanded and copied; 2-col maximum with no overlap; all input, attach, voice permission denial/recording, send and keyboard paths tested.

## 10. Language file extensions — .infy and .infinite (P0, cross-cutting)

Owner requests `.infy` and `.infinite`, rather than making `.inf` the primary source format. This is a real language/toolchain compatibility change, not only renaming website downloads.
- Adopt `.infy` as the primary/new file extension in new project templates, documentation, visible source samples and downloads; support `.infinite` as equivalent source extension. Owner explicitly chose a breaking migration on 2026-12-31: reject `.inf` everywhere as source input, with no legacy fallback. Preserve old release assets and unmanaged user files. Do not rename or conflate `.infapp` application artifacts, project manifests, binaries or unrelated extensions. Existing published releases/assets stay unchanged. Identify which changes require a future toolchain release; don't imply Alpha 2.1.1 already has new extensions.
- Audit all path/extension checks and discovery in compiler/CLI, project entry, package resolver/build, run/check/IR/optimizer/AOT/native/web-build/backend, examples, generated UI sample exporters, docs, installer/uninstaller file associations, Windows/Linux/macOS launchers, registry/package manifests and every editor extension (`Extension/vscode`, cursor, vscodium, sublime, vim, nvim, emacs, notepadpp). Search the actual repository for literal .inf, path.extension checks and filename assumptions before edits. Preserve case/path security, source-size and encoding validation, and explicit project manifests. Do not blindly replace every occurrence of ".inf".
- Update editor grammar language associations, icons, file patterns, snippets, editor distribution packaging and checksums with all supported aliases. Keep separate extension release plan and tag names; no release until authorized. Installer associations should be user-consented, reversible, and not overwrite unmanaged user file associations. Only implement platform associations with safe verified behavior.
- Tests: same valid and invalid source bytes with both supported extensions and negative rejection of .inf; parser/check/run/run-opt, build/native/direct as supported, web-build, backend routes and package/project resolution; exact equivalent output/diagnostics, filenames with spaces/non-ASCII, negative unsupported extensions, project scaffolding and syntax highlighting/editor association. Migrated conformance tests must remain green; old .inf paths must fail. Update docs/lang/LANGUAGE.md, localized guide/generator and current source code export links. Update project manifests/generated docs consistently; do not reconstruct previously published assets. If alias support is incomplete, explicitly label it planned and do not advertise it as delivered.

## Implementation map and verification gate

Key tracked sources (never hand-edit generated routes as the only fix):
- `tools/portal.mjs`, `tools/portal-locales.mjs`, `tools/portal-ui-samples.mjs`, `tools/docs-site.mjs`, `docs/content.json`
- `page/style.css`, `page/assets/appearance.js`, `page/assets/portal.js`, `uilibs/infinite.css`, `uilibs/controls.js`, `uilibs/tokens.json`, `uilibs/components.json`, `uilibs/example.html`
- `tools/test_docs_site.mjs`, `tools/test_portal_browser.cjs`, `tools/test_vscode_extension.mjs`, `tools/test_extensions.py`, `.github/workflows/ci.yml`, `.github/workflows/pages.yml`
- Actual Rust source/project/build/editor extension entry points — inspect newest tree before deciding exact files for extensions.

1. Implement grouped changes with tests first; retain the original design. Do not merely leave TODOs or placeholders as finished code. Separate portal fixes from genuine language alias compatibility where appropriate, keeping the PR scoped and reviewable.
2. Run `node tools/docs-site.mjs`, `node tools/docs-site.mjs --check`, `node tools/test_docs_site.mjs`; extend tests for HTML copy, actual custom scrollbar styles, home/2-column gallery, icon labels, date locale values, forms, resize/sidebar, chat and media. Real Playwright Chromium hosted job uses Ubuntu 24.04; do not revert to ubuntu-latest for pinned Playwright 1.51.1. Test Firefox/WebKit when available, otherwise explicitly report missing coverage. Validate screenshots at 1440/1024/768/390 px (dark/light and RTL) and real interactions. Browser QA tests must not use forced clicks to evade overlaps.
3. Verify real shared stylesheet emitter with actual INFINITE CLI and generated source; keep byte-for-byte LF consistency. Use actual documented CLI order: `inf web-build ENTRY CSS -o OUTPUT --script SCRIPT`.
4. Run strict Rust fmt/Clippy/all-target tests/example, cross-host extensions, installer/package/recovery verification if touching source extension support. Use real GitHub Actions for Linux, Windows, macOS and independent package verification. Do not disable/skip broken tests or weaken release safeguards.
5. Only merge tested exact candidate after checks pass; verify main tree and Pages deployment. Open live site and confirm both themes, real controls and no clipping. Do NOT create toolchain or extension release tags unless owner explicitly authorizes. Update CHANGELOG/DECISIONS/STATUS/TASKS/HANDOFF with real outcomes and remaining limitations, not claims of 100% completeness.

**Prompt for the next AI:** "Read NEXT_AI_HANDOFF.md and repository AGENTS.md first. Implement every pending requirement in order, preserve the original INFINITE monochrome identity and existing localized portal, test actual controls and source-extension compatibility, fix failures without weakening the tests, and only merge a verified candidate. Do not publish a new toolchain release without my permission."

## 11. Complete legacy and modern HTML element gallery (owner request, 2026-12-31)

The owner renewed their usage allowance and requested continuing this work directly. Keep this checklist as a durable engineering handoff; update completed tasks and actual evidence as work progresses. Source files are ONLY `.infy` and `.infinite`; old `.inf` is intentionally rejected. Continue from existing PR #12 until its cross-platform CI and package verification are green; do not release without authorization.

### Required elements (all names must appear in searchable inventory, with a usable demo and corresponding downloadable code)

- Text and semantics: `acronym` → `abbr`; `strike` → `s` / `del`; `tt` → `code` / `kbd` / `samp` / `var`; `nobr`, `center`, `big`, `font`, `basefont`, `ruby`, `rb`, `rtc`, `rt`, `rp`, `pre`, `listing`, `xmp`, `plaintext`.
- Layout and lists: `spacer`, `multicol`, `dir`, `ul`, `ol`, `menu`, `layer`, `ilayer`, `nolayer`.
- Interactions: `button`, native `dialog`, `menuitem`, `command`, `keygen`, `isindex`, `nextid`.
- Embedding and media: `iframe`, `canvas`, `object`, `embed`, `noembed`, `param`, `frame`, `frameset`, `noframes`, `applet`, `bgsound`, `audio`, `video`.
- Graphics and maths: actual inline SVG and MathML (`svg`, `math` with real children).
- Historical animation: `blink`, `marquee`. Show static, reduced-motion-friendly modern equivalents; do not activate obsolete continuous flashing or forced scrolling.

### Implementation rules

1. Obsolete tags that the browser ignores, parses dangerously or requires unavailable plugins must not be interpreted as active document markup. In particular never insert raw `plaintext`, `xmp`, `frameset`, `frame`, obsolete Java/Flash applets, autoplay bgsound, keygen or global basefont on the live portal. Use semantic equivalents (pre/code escaped text, grids, details, local media with explicit play, inert examples) with tag-labelled safe demonstrations. Distinguish native support from compatibility emulation. Include escaped historical snippets where useful, not active untrusted HTML.
2. Maintain old warm monochrome theme, CSS variables, contrast, keyboard focus, light/dark, Arabic RTL and reduced motion. Keep component cards max 2 per row and one on small viewports. Use real interactive modern controls and accessibility semantics. SVG and MathML use no remote resources or unsafe scripts.
3. Every demo must have visible syntax-highlighted, copyable HTML, CSS and INFINITE code; downloads in both `.infy` and `.infinite` produce the identical HTML. Keep JSON inventory complete, link to actual shared CSS/JS, document required assets and API limitations. Modern demo code uses explicit local/sandboxed content; no external embeds, executables, autoplay or credential gathering.
4. Include search/filter and clearly distinguish historical elements, current native elements, and emulated replacements in all ten site locales. Test each required tag is covered, both downloads match, real dialog works, SVG and MathML render, no raw dangerous legacy elements in DOM, no page overflow/overlaps at 1440/1024/768/390 px, and source output still generates byte-identical HTML/CSS.
5. Preserve all preceding tasks. Fix verified CI failures; do not skip checks. No release tag until owner authorizes.
