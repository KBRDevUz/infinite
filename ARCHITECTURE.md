# Current architecture

- `ast.rs`: source span, diagnostics, syntax and type definitions.
- `lexer.rs`: positioned tokens, literals, lexical errors, source/token limits.
- `parser.rs`: functions, statement blocks, Pratt expressions and nesting limits.
- `checker.rs`: separate static name/type/arity/control-flow checking, no evaluation.
- `value.rs`: typed runtime values, reference-counted immutable strings and vectors.
- `runtime.rs`: interpreter with function-local scopes, bounded calls/steps, short-circuit logic and checked arithmetic.
- `stdlib.rs`: signature and implementation registry, numerical algorithms, validated data transforms, catalog.
- `lib.rs`: reusable `check` and `run` APIs; `main.rs`: CLI.
- `tests/`: language regression, CLI, domain/limit tests and per-builtin examples.

The runtime operates on AST after static validation; no typed IR, ownership checker, optimizer or machine-code backend yet. Next: lower checked functions into an explicit typed IR with stable test snapshots; differential interpreter/IR conformance, then backend evaluation.

