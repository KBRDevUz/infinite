# Experimental projects and local packages

Create a project with `inf new my_app` (a new directory; no overwrite). The project is located with its directory or its `inf.toml` path. Commands `inf check`, `inf run`, `inf run-ir`, `inf run-opt`, `inf ir`, `inf ir-opt`, `inf emit-rust` accept either a standalone .infy file or a project directory; omitted path means the current directory. `inf build [project] -o output (legacy native)` compiles a host executable. Windows use .exe. For application bundles with an engine and UI, see [BUILD](BUILD.md). `inf doctor` reports environment/toolchain availability.

## Strict manifest subset

```toml
[package]
name = "my_app"
version = "0.1.0"
kind = "bin"
entry = "src/main.infy"

[dependencies]
calc = "vendor/calc"
```

Two tables only, bare ASCII identifier keys, plain quoted ASCII values, whole-line # comments and blank lines. Duplicate tables, duplicate keys, unknown package fields, escaped strings and inline comments are errors. Name and alias must be valid unreserved ASCII identifiers (up to 64 bytes); aliases cannot shadow built-in namespaces. Version is exactly three unsigned decimal u32 components without leading zeros; prerelease and range syntax are not implemented. Default kind is bin; default entry is src/main.infy for bin, src/lib.infy for lib.

Each path is portable slash-separated and strictly relative. No absolute, parent or dot components, backslashes, Windows device names, streams or whitespace. The resolved file must remain within its package directory. A dependency must be a child directory containing its own inf.toml with kind lib. Libraries have no main; root package must be bin. Dependency functions are available to a caller only as direct alias.function; all library functions are exported, library internal calls use unqualified names, transitive aliases are private to the declaring package. Nested vendored packages, recursion and type checking work across package boundaries. The loader itself remains offline; explicit leaf downloads are provided by the package commands below. No build scripts, dynamic linking, arbitrary module imports or automatic version selection.

## Lockfile

Run `inf lock [project]` to type-check the graph and create/refresh inf.lock. Root manifest SHA-256 and each dependency manifest/source SHA-256 are recorded in sorted traversal order. Fingerprints cover exact bytes (line endings matter); application source is not locked. Missing lock for dependencies or stale lock blocks loading until explicit refresh. Existing non-regular or unrecognized lockfile is not overwritten. Lockfile detects changed content; it does not authenticate publishers or defend against hostile concurrent filesystem modifications.

Limits: 64 KiB per manifest, 1 MiB per entry, 5,000,000 aggregate source/manifest bytes, 64 packages, depth at most 8, 512 functions. Symlink resolution cannot escape its declaring package; repeated canonical package roots are rejected. The project loader reads only declared entry and manifest files (and lockfile), but it is not a sandbox.

Project source positions are linked disjointly; interpreter diagnostics map back to original paths/lines. `inf source-map [project]` lists linked line ranges for IR/native diagnostics. The emitted executable reports linked positions, not embedded absolute file paths.

Explicit generic calls can cross direct dependency aliases, e.g. `calc.first::<int>(xs)`. The linker resolves package names before concrete specialization; `array` is reserved as a dependency alias. Expanded diagnostics retain linked source positions.

## Package installation

`inf pkg list` lists 28 optional bundled source libraries (including decimalx, geomx, mathx, statsx, textx, unitsx and vectorx). Install one with `inf pkg builtin path/to/project mathx`.
The library can then be called using its namespace, e.g.
`mathx.distance2(0.0,0.0,3.0,4.0)`.

For a local source-only leaf package:
`inf pkg add path/to/project calc path/to/library`.

For a remote leaf package use its immutable HTTPS directory URL, containing
`inf.toml` and the manifest's entry file, and independently obtained hashes:

```text
inf pkg install myapp calc https://example.org/packages/calc/1.0.0 <manifest-sha256> <source-sha256>
```

Curl is required for HTTPS downloads. Both files are individually hash-checked,
size-limited, UTF-8 and checked as an INFINITE project. No shell execution,
redirects, build scripts, native plugins, or archive extraction. Hashes prove
integrity, not publisher identity. The root manifest is rewritten canonically
(comments/formatting are not retained); existing aliases are not overwritten.
The installation vendors a leaf library and refreshes the deterministic lock
after checking the graph. A failed graph check restores the old manifest.
Do not concurrently modify the project while installing. Nested local package graphs remain supported. Remote transitive dependency
resolution, semver ranges and publisher signature verification are future work.

Bundled library functions:
- mathx: distance2, sigmoid, midpoint, celsius_to_kelvin;
- statsx: standard_error, zscore, cosine_similarity, rmse;
- textx: normalize, surround, is_blank, ends_and_starts.

### Installed packages and explicit updates

`inf pkg installed myapp` outputs tab-separated alias, package name, exact
version and location for the direct dependencies in a validated locked project.
`inf pkg update-local myapp calc path/to/library` and
`inf pkg update myapp calc HTTPS_BASE MANIFEST_SHA SOURCE_SHA` replace a direct
dependency reference with a freshly checked leaf of the same package name.
An update requires the current locked graph to be valid, checks the resulting
graph and changes the manifest/lock only on success. Exact versions are chosen
by the maintainer; downgrades are allowed. Updates preserve old vendor files;
reinstalling is allowed without deleting them. `inf pkg remove myapp calc`
detaches the alias and regenerates the lock; it refuses a removal that breaks
the program. Old files remain for manual review or cleanup. These operations
are not crash-atomic across two files and do not support concurrent editors.

### Hash-pinned package catalog

A static HTTPS registry (or a local snapshot) can list up to 512 exact package
versions. Its format is UTF-8, header `INFINITE-REGISTRY 1`, then one row per
version: name, version, HTTPS base URL, manifest SHA-256, source SHA-256,
separated by tabs. Duplicate name/version, invalid URLs, malformed versions and
digest mismatches are rejected. The registry itself must be independently
SHA-256 pinned. The downloaded manifest must match the indexed name/version.
No redirects, no remote executable scripts or implicit update decisions.

```sh
python tools/generate_registry.py https://your-host.example/packages registry.tsv
inf pkg registry registry.tsv INDEX_SHA256
inf pkg fetch myapp geometry registry.tsv INDEX_SHA256 geomx 1.0.0
inf pkg fetch-update myapp geometry registry.tsv INDEX_SHA256 geomx 1.0.0
```

Generate a snapshot for your own static host; publish the exact package
directories and the index and distribute the index hash through a trusted
channel. The index location may instead be its HTTPS URL. The example domain
is a placeholder, not an available server. No official hosted registry or
publisher authentication is provided yet.

New optional library exports:
- geomx: rectangle_area, circle_area, triangle_area, distance3;
- unitsx: km_to_m, m_to_km, celsius_to_fahrenheit, fahrenheit_to_celsius;
- decimalx: ratio_percent, percent_of, average, minor_units;
- vectorx: squared_norm, euclidean_distance, unit_vector, projection_length.
All are ordinary INFINITE source, with existing numeric limits and recovery.

Linux package CI includes a loopback TLS registry with an ephemeral test CA,
exact-version installation, tampered package rejection and a successful update.
This is not a public registry deployment.

## Verified offline package cache

Registry snapshots, remote manifests and source files can be reused only against
their exact supplied SHA-256; no cached object weakens lock or identity checks.
INFINITE_CACHE_MODE=offline refuses transport on a miss. See [STATE](STATE.md).
Bundled libraries include anglesx, colorx, combinx, decimalx, geomx, integerx,
interpx, mathx, metricx, motionx, physicsx, probx, rangesx, scalex, seriesx,
statsx, textx, unitsx, vec2x, vectorx. Each is an exact-version leaf library
using checked INFINITE functions. Bounds and domains remain enforced.

## Project builds
Run `inf build-project demo -o demo-build --profile release --backend native` to build a checked and locked project snapshot, then `inf verify-build demo-build`. The output directory must not exist; the receipt records toolchain, project, profile, backend, target, source fingerprint, artifact SHA-256 and IR counts. Debug uses verified raw IR; release applies verified optimization. The direct backend is scalar-only and can target supported x64/ARM64 formats. Rust is optional and only the legacy Rust backend needs rustc. The receipt establishes consistency, not authenticity.
