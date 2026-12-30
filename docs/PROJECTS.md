# Experimental projects and local packages

Create a project with `inf new my_app` (a new directory; no overwrite). The project is located with its directory or its `inf.toml` path. Commands `inf check`, `inf run`, `inf run-ir`, `inf run-opt`, `inf ir`, `inf ir-opt`, `inf emit-rust` accept either a standalone .inf file or a project directory; omitted path means the current directory. `inf build [project] -o output` compiles a host executable. Windows use .exe. `inf doctor` reports environment/toolchain availability.

## Strict manifest subset

```toml
[package]
name = "my_app"
version = "0.1.0"
kind = "bin"
entry = "src/main.inf"

[dependencies]
calc = "vendor/calc"
```

Two tables only, bare ASCII identifier keys, plain quoted ASCII values, whole-line # comments and blank lines. Duplicate tables, duplicate keys, unknown package fields, escaped strings and inline comments are errors. Name and alias must be valid unreserved ASCII identifiers (up to 64 bytes); aliases cannot shadow built-in namespaces. Version is exactly three unsigned decimal u32 components without leading zeros; prerelease and range syntax are not implemented. Default kind is bin; default entry is src/main.inf for bin, src/lib.inf for lib.

Each path is portable slash-separated and strictly relative. No absolute, parent or dot components, backslashes, Windows device names, streams or whitespace. The resolved file must remain within its package directory. A dependency must be a child directory containing its own inf.toml with kind lib. Libraries have no main; root package must be bin. Dependency functions are available to a caller only as direct alias.function; all library functions are exported, library internal calls use unqualified names, transitive aliases are private to the declaring package. Nested vendored packages, recursion and type checking work across package boundaries. No remote downloads, build scripts, dynamic linking, arbitrary module imports or version selection.

## Lockfile

Run `inf lock [project]` to type-check the graph and create/refresh inf.lock. Root manifest SHA-256 and each dependency manifest/source SHA-256 are recorded in sorted traversal order. Fingerprints cover exact bytes (line endings matter); application source is not locked. Missing lock for dependencies or stale lock blocks loading until explicit refresh. Existing non-regular or unrecognized lockfile is not overwritten. Lockfile detects changed content; it does not authenticate publishers or defend against hostile concurrent filesystem modifications.

Limits: 64 KiB per manifest, 1 MiB per entry, 4 MiB aggregate source/manifest bytes, 64 packages, depth at most 8, 512 functions. Symlink resolution cannot escape its declaring package; repeated canonical package roots are rejected. The project loader reads only declared entry and manifest files (and lockfile), but it is not a sandbox.

Project source positions are linked disjointly; interpreter diagnostics map back to original paths/lines. `inf source-map [project]` lists linked line ranges for IR/native diagnostics. The emitted executable reports linked positions, not embedded absolute file paths.

Explicit generic calls can cross direct dependency aliases, e.g. `calc.first::<int>(xs)`. The linker resolves package names before concrete specialization; `array` is reserved as a dependency alias. Expanded diagnostics retain linked source positions.

## Package installation

`inf pkg list` lists the three optional bundled source libraries (mathx,
statsx, textx). Install one with `inf pkg builtin path/to/project mathx`.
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
Do not concurrently modify the project while installing. Nested local package
graphs remain supported; remote transitive dependency resolution, registry,
semver ranges, update/remove and signature verification are future work.

Bundled library functions:
- mathx: distance2, sigmoid, midpoint, celsius_to_kelvin;
- statsx: standard_error, zscore, cosine_similarity, rmse;
- textx: normalize, surround, is_blank, ends_and_starts.
