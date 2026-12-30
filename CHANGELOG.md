# Changelog

## 0.1.0 — experimental groundwork, 2026-12-30 (not released)

- Added Rust lexical scanner, parser, AST, limited evaluator and `inf run` / `inf check` CLI.
- Added 13 unit tests, example and Rust CI pipeline.
- Added initial technical architecture, language specification and AI agent continuation skill.
- No previous implementation behavior was removed. Build/test results must be verified in Actions.

## Unreleased — typed frontend and scientific library

- Split lexer, parser, AST, checker, value, runtime and CLI; add reusable library API.
- Add typed functions, scoped mutable variables, loops, conditionals, return statements, short-circuit operators, finite floats and immutable float vectors.
- Replace evaluation-based check with static checking. Division by zero, overflow and domain violations now correctly fail during run, not check.
- Add 154 built-ins across ten namespaces, scientific example, generated library documentation, builtin catalog, and per-function tests plus language and CLI regressions.
- Add Linux, Windows and macOS CI matrix; verify outcome before claiming platform support.

- Add typed stack IR lowering and verifier for scoped locals, calls, jumps, return types, stack joins and initialization; expose `inf ir` and dedicated tests.
- Verified final formatted implementation on Windows, macOS and Linux: 182 tests per OS, strict rustfmt, Clippy, examples and optimized builds (run 52701119083).

## Unreleased — independent IR execution and extended numeric library

- Add explicit-frame verified IR VM with `inf run-ir`, shared checked operand rules, differential tests against AST reference execution.
- First-class bigint, exact bounded decimal and dense binary64 matrix types and operators; 68 new documented built-ins (222 total).
- Add per-function dual-engine tests, i128 oracle, long-division invariants, decimal scaled-integer oracle, numerical matrix residual tests and domain limits.
- Add precision example and extended CI smoke tests. Final formatted code commit 2b9c364 verified in PR run 52702822455: Linux, Windows and macOS passed strict rustfmt, Clippy, 268 tests per OS, smoke examples and optimized builds.
