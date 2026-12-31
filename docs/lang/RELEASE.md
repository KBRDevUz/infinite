# Experimental release engineering

1. Choose an explicit prerelease version in Cargo.toml and Cargo.lock; no stable
   release before project acceptance criteria are satisfied.
2. Run strict push and PR checks on Windows x64, Linux x64 and macOS ARM64.
   Documentation tests compare the complete reference with the actual API catalog,
   execute valid expressions on AST, raw/optimized IR and reject negative examples.
   Native conformance independently exercises all registered builtins.
3. Push CI builds release-mode CLI and native installer on each host, retains all
   engine, application, native widget, HTTPS and editor smoke gates, tests the
   downloadable installer with two locale selections and actual uninstall,
   and checks persistence after a terminal error. Alpha.2.1 additionally tests localized setup, native yes, explicit managed overwrite, locale switch, collision refusal, private-data persistence, VSIX asset completeness and editor lexical/NLS tests. Each payload includes the
   pinned editor registry (no extension binaries), 28 bundled libraries and 11 start-guide locales. An independent
   job checks all three installer containers, complete payload SHA-256, CLI
   version, exact commit, platform, engine reports and documentation catalog.
4. With explicit maintainer approval, merge the verified PR to main with the exact
   first commit-message line `Release INFINITE vX.Y.Z-alpha.N` or `vX.Y.Z-alpha.N.P.Q` (or beta/rc).
   The main push runs every check and package verification again, on the exact
   merged SHA, not artifacts from a different commit.
5. The dedicated contents-write job runs only for an explicit release commit on
   main after all three builds and the cross-installer verification succeed. It
   checks the Cargo version, current main SHA and absence of the target tag,
   creates a draft prerelease, verifies uploaded names/sizes and publishes it.
   It never overwrites existing tags or assets. An interrupted upload may leave
   an unpublished draft; audit it before any manual recovery.
6. Verify the published release and tag SHA, six downloadable assets (3 installer
   + 3 checksum), and prerelease status. Never claim successful release from
   a queued/failed workflow.

Artifacts from non-release pushes are temporary. The release never uses
a token in source, forks cannot activate the publishing step on upstream main,
and only the release job gets repository contents-write permission.
Windows selectable-root native setup.exe and uninstall.exe; Linux native .run; macOS .command with separate signed-by-toolchain native runtime. No distribution signing, notarization or cross-compilation yet.

Application bundle smoke tests also run on each host. The Linux loopback TLS check validates registry downloads. A cancelled runner is not a passing release check.


Latest alpha.2 checkpoints additionally require state directory creation,
actual offline cache import/read and preservation on uninstall, local diagnostics
and Windows native minidump, verified engine command, and expanded library
conformance. Linux TLS integration verifies cached registry/packages offline
after shutting down the local test server, including cache corruption rejection.
No skipping previous engine, GUI, installer or independent verification gates.

## Incorrect merge-title recovery

A successful main workflow can skip release if GitHub uses its default merge title. Confirm the version, exact main SHA, all host and package checks, and absence of the tag/release. With maintainer approval, create a new tree-identical descendant commit with the exact required first line and advance main without overwriting concurrent work. The entire gated main workflow reruns. Never publish from the earlier artifacts, weaken the conditions or manually manufacture a tag. Alpha.2's verified trigger was 59317ccf03fd5faeb8477ae3c26cf64b8cb2f6ac (run 52896266465).

The current New section and canonical release notes are generated from docs/content.json. Before the next version, roll the prior New items into the existing-systems history with tools/docs-site.mjs --roll; see ../UPDATE_POLICY.md. All ten localized guides and independent package checks must pass.


Alpha.2.1.1 uses a separately uploaded editor artifact directory. The independent verifier compares every host's registry pins, catalog and package digests, then the release job publishes separately versioned editor prereleases before the six toolchain assets. Existing editor tags are reusable only if every downloaded byte matches the verified artifacts. No tag or asset is overwritten. Local builds run without signing credentials; production signing/notarization and full GUI resize/alpha.1 compatibility remain open.

Alpha.2.1.3 additionally packages Windows x64 and Linux x64 desktop examples (calculator, original Block Shift puzzle and typing practice) with source, per-file manifests, exact commit, archive SHA-256 and native smoke reports. The release job must verify these along with all three installers before publication.
