# Desktop libraries in 0.1.0-alpha.2.1.7

Desktop setup supplies a version catalog. Install source libraries separately.
Core intrinsics work without downloads. Browser Studio carries its own snapshot.

Put imports before functions in a standalone file such as demo.infy.

```infy
use geomx;
use text;
fn main() {
    print(geomx.rectangle_area(3.0, 4.0));
    print(text.is_blank(" "));
}
```

```sh
inf lib deps demo.infy
inf lib sync demo.infy
inf run demo.infy
inf lib list
inf lib verify geomx
```

The first command checks names and reports installed or missing versions locally.
Sync validates the whole header, then fetches missing libraries individually.
It never runs the file or upgrades existing versions. If interrupted, rerun sync.
Verified libraries persist in the libraries directory under the user state root.
Clearing the cache preserves them. Running a file never downloads imports.

Use `inf lib install geomx` to install one package. For a manifest project,
follow this with `inf pkg builtin demo geomx` and `inf lock demo`.
A vendored project keeps its own copy. Global updates leave that copy alone.

## Updates and repair

`inf lib update geomx` selects the toolchain pin and can repair a damaged copy.
For a newer release, copy the exact command from the trusted Pages catalog.
The form is `inf lib update NAME VERSION INDEX_SHA256`. The last argument pins
the entire registry, either index.tsv or stdlib.tsv. Review the version and
digest before using a new catalog. Each entry pins the manifest and source.
Downloads require curl and HTTPS unless both verified objects are cached.
Use INFINITE_CACHE_MODE=offline to prohibit downloads. A failed transfer leaves
the previous file in place. Older versions and same-version replacements are refused.

Maintainers should change the version comment and manifest together, then run
`node tools/portal-libraries.mjs --refresh` and review both registry diffs.
Pages publishes sources at packages/NAME/VERSION/src/lib.infy with an adjacent
package manifest at packages/NAME/VERSION/inf.toml. Extension paths use ext_
before the name. In source, write `use text;` for ext_text.
