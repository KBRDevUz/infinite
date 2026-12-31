# INFINITE documentation and New policy

The living source is [content.json](content.json). Ten complete **user guides**:
English, Uzbek, Russian, Chinese (Simplified), Spanish, Hindi, Arabic, French,
Portuguese and German. Japanese remains an existing installer START guide;
we do not remove the eleventh installer language. Exact signature-level
technical references are canonical in [docs/lang](lang/README.md), primarily
English, with the original Uzbek tutorial/error catalog. Source syntax,
CLI flags, paths and sample code are deliberately unchanged across languages.

## Each prerelease

1. Update Cargo.toml and Cargo.lock to the new prerelease. Prepare a JSON file
   (for example next.json) with a different version and localized feature
   arrays (same item count in all ten languages):

   ```json
   {
     "version": "0.1.0-alpha.3",
     "features": {
       "en": ["Actual new feature in English"],
       "uz": ["Haqiqiy yangi imkoniyat"]
     }
   }
   ```

   This is a shortened format example. The real file MUST contain all ten
   locale keys: en, uz, ru, zh, es, hi, ar, fr, pt, de. Never list planned or
   unverified features as released. Do not reuse the preceding release's New
   items for the new version.

2. Run `node tools/docs-site.mjs --roll next.json`. This automatically moves
   every previous New item into immutable versioned history, shown under
   **Existing systems** in every language. The new translated list becomes
   the only **New** section. Existing baseline systems remain in place.
   For an addition within the same unreleased version, edit that version's
   New array in every locale, rather than introducing another release.
3. For explanations, update the localized guide sections in content.json.
   Run `node tools/docs-site.mjs` and commit its complete generated output.
   Do not hand-edit generated README, START, GUIDE, SYSTEMS, NEW, page HTML or
   release notes. Generated docs use explicit versioned download URLs (not
   GitHub's latest endpoint, which excludes prereleases); downloads become
   active only once the verified release is published.
4. Run `node tools/docs-site.mjs --check` and
   `node tools/test_docs_site.mjs`. CI also verifies transitions against
   the preceding Git SHA, ensuring old New items cannot be silently dropped,
   duplicate items are rejected, all 10 locales match, and Cargo version is
   synchronized. The publication pipeline still requires all three host tests,
   independent installer verification and explicit maintainer approval.
5. GitHub Pages: repository Settings → Pages → Build and deployment →
   Source: GitHub Actions. The **INFINITE documentation and Pages** workflow
   publishes the static `page/` directory from main. The website has static
   relative locale routes, keyboard navigation, light/dark system appearance,
   responsive layouts, right-to-left Arabic, a direct download/checksum pair
   for each supported host, a repository Star link (not automatic starring),
   issue tracker and MIT license. It requires no remote framework, JS or API.

## Local preview

```sh
node tools/docs-site.mjs --check
python -m http.server 8080 --directory page
```

Open http://127.0.0.1:8080/; use language links. Validate all 10 paths and
mobile/desktop content before release. Browser links and translations need
human review when changing product behavior.
