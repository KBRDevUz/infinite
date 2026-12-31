# INFINITE engineering instructions

1. Read HANDOFF.md, GOAL.md, STATUS.md, ROADMAP.md, TASKS.md, DECISIONS.md, and docs/lang/LANGUAGE.md before modifying code.
2. Inspect the current branch, code and CI status; preserve existing behavior.
3. Select the highest-priority incomplete task and define acceptance tests first.
4. Implement real working behavior: no placeholders as final functionality, no invented completion percentages.
5. Maintain consistent language semantics; update the specification and conformance cases when changing syntax.
6. Validate using `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, and `cargo run -- run examples/hello.infy` wherever the toolchain exists.
7. Explicitly identify unexecuted tests and unsupported platforms; do not assert unverified guarantees.
8. Never run untrusted `.infy` or `.infinite` source on public multi-user endpoints without isolation and quotas.
9. Record architecture changes in DECISIONS.md, behavior changes in CHANGELOG.md, and update STATUS.md, TASKS.md before ending a development session.
10. Do not release stable 1.0.0 without verified stability and compatibility acceptance criteria.

For a focused continuation workflow, read `.agents/skills/infinite-goal/SKILL.md`.
