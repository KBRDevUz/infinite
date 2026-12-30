# Current architecture

- `ast.rs`: source span, diagnostics, syntax and type definitions.
- `lexer.rs`: positioned tokens, literals, lexical errors, source/token limits.
- `parser.rs`: functions, statement blocks, Pratt expressions and nesting limits.
- `checker.rs`: separate static name/type/arity/control-flow checking, no evaluation.
- `value.rs`: typed runtime values, reference-counted immutable strings and vectors.
- `runtime.rs`: interpreter with function-local scopes, bounded calls/steps, short-circuit logic and checked arithmetic.
- `stdlib.rs`: signature and implementation registry, numerical algorithms, validated data transforms, catalog.
- `ir.rs`: typed stack instructions, local slots, source spans, explicit branches/loops and short-circuit lowering, control-flow verification of stack joins, call signatures and definite initialization.
- `lib.rs`: reusable `check` and `run` APIs; `main.rs`: CLI.
- `tests/`: language regression, CLI, domain/limit tests and per-builtin examples.

The runtime operates on AST after static validation; the verified typed stack IR can be inspected using `inf ir` and executed independently by `inf run-ir`. No ownership checker, optimizer or machine-code backend yet. Next: semantics-preserving IR optimization, native backend investigation and ownership model.


- `vm.rs`: iterative stack VM for verified IR, local slots, calls, branches, explicit operand stacks, bounded frames/instructions/output. Uses shared checked primitive operations and builtin implementations, but never traverses AST.
- `numeric/`: dependency-free signed arbitrary-precision integer (base 10^9 limbs), exact decimal coefficient/scale with ties-to-even rounding, and dense approximate matrices (partial pivoting solve/determinant, rank tolerance). Typed immutable Rc values are shared by both engines.
- Differential tests exercise all 222 built-ins in both engines plus generated recursive/loop programs and errors. Independent numeric tests compare bigint arithmetic to i128 and check residuals and exact decimal arithmetic.
