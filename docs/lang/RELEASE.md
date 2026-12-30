# Experimental release engineering

1. Choose an explicit prerelease version in Cargo.toml and Cargo.lock; no stable
   release before project acceptance criteria are satisfied.
2. Run strict push and PR checks on Windows x64, Linux x64 and macOS ARM64.
   Documentation tests compare the complete reference with the actual API catalog,
   execute valid expressions on AST, raw/optimized IR and reject negative examples.
   Native conformance independently exercises all registered builtins.
3. Push CI builds release-mode CLI on each runner, tests three native executables and static web output, then packages one installer payload,
   source examples, setup/uninstall scripts, documentation under docs/lang/, seven bundled packages and catalog. All four engine outputs
   must match. Downloaded archives' SHA-256, embedded version, exact commit,
   platform, report, and binary hashes are reverified by a separate job.
4. With explicit maintainer approval, merge the verified PR to main with the exact
   first commit-message line `Release INFINITE vX.Y.Z-alpha.N` (or beta/rc).
   The main push runs every check and package verification again, on the exact
   merged SHA, not artifacts from a different commit.
5. The dedicated contents-write job runs only for an explicit release commit on
   main after all three builds and the cross-archive verification succeed. It
   checks the Cargo version, current main SHA and absence of the target tag,
   creates a draft prerelease, verifies uploaded names/sizes and publishes it.
   It never overwrites existing tags or assets. An interrupted upload may leave
   an unpublished draft; audit it before any manual recovery.
6. Verify the published release and tag SHA, six downloadable assets (3 archive
   + 3 checksum), and prerelease status. Never claim successful release from
   a queued/failed workflow.

Artifacts from non-release pushes are temporary. The release never uses
a token in source, forks cannot activate the publishing step on upstream main,
and only the release job gets repository contents-write permission.
Per-user installers are included; no signing, notarization or cross-compilation yet.

Application bundle smoke tests also run on each host. The Linux loopback TLS check validates registry downloads. A cancelled runner is not a passing release check.
