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

The runtime operates on AST after static validation; the verified typed stack IR can be inspected using `inf ir` and executed independently by `inf run-ir`. No ownership checker or direct LLVM/Cranelift backend yet. The opt-in IR optimizer is verified before and after each pass. Next: validate the host-native backend and investigate specialized native lowering/ownership.


- `vm.rs`: iterative stack VM for verified IR, local slots, calls, branches, explicit operand stacks, bounded frames/instructions/output. Uses shared checked primitive operations and builtin implementations, but never traverses AST.
- `numeric/`: dependency-free signed arbitrary-precision integer (base 10^9 limbs), exact decimal coefficient/scale with ties-to-even rounding, and dense approximate matrices (partial pivoting solve/determinant, rank tolerance). Typed immutable Rc values are shared by both engines.
- Differential tests exercise all 303 built-ins in both engines plus generated recursive/loop programs and errors. Independent numeric tests compare bigint arithmetic to i128 and check residuals and exact decimal arithmetic.

- `optimizer.rs`: basic-block-local folding of successful primitive operations, constant branch simplification, reachability pruning, unused literal/drop and fallthrough-jump elimination; branch indices remapped and IR reverified. Calls and failing operations are preserved; no reassociation or speculation.
- `numeric/rational.rs`: canonical reduced exact fractions, positive denominator, continued-fraction comparison and cross-cancellation.
- `numeric/complex.rs`: finite binary64 complex arithmetic and principal elementary functions.
- `numeric/polynomial.rs` and `numeric/sampled.rs`: bounded normalized ascending coefficient vectors, Horner evaluation, polynomial division, interpolation, root bracketing, sampled integration and finite differences.

- `primitives.rs`: checked arithmetic used by AST, IR VM, optimizer and generated native runtime.
- `native.rs`: AOT source generation from verified optimized IR; basic block dispatch and direct Rust user-function calls without IR opcode interpretation. All built-ins use embedded shared implementations, literal text safely escaped. `rustc` compiles a standalone executable for its host. Temporary build directory is removed, result is published via non-overwriting hard link. Direct object emission, cross-target SDKs, full native specialization and ownership are future work.

- `project.rs`: strict offline manifest subset, bounded canonical path-contained package graph, scoped mangling of function names, cross-package type check and linked source map, deterministic SHA-256 lockfile. `digest.rs`: internal SHA-256 verified against known vectors.
- Explicit `move name`: binding availability in checker (branch joins, short-circuit joins, loop backedge check); AST Option slots, IR Take invalidation and native local.take(). Plain reads remain unchanged; no alias/borrow lifetime proof.

## Application and numerical foundations (Phase 2)

General formula systems compile bounded postfix programs independent of the host language; fixed/adaptive explicit and implicit steps share the validated evaluator. The VM exposes a host-selected typed export interface (fresh frames, bounded host payload), and the static UI builder packages trusted HTML/CSS/JS or INFINITE-generated HTML. These are explicit application boundaries, not public hosting or native windowing. All execution engines apply a shared aggregate builtin work policy in addition to per-call checks.

### Local HTTP adapter

The host-side http module is not emitted inside native programs. It receives strictly framed UTF-8 HTTP/1.1 requests on 127.0.0.1, enforces exact routing and optional all-route bearer checks (mandatory for POST), and invokes precompiled typed Backend exports. Only query/body strings cross the boundary; the host controls statuses and headers. No public listening or request-selected code.

## Small application bundles

The app builder snapshots checked project inputs, selects VM (default) or Rust AOT, distributes one copied host runtime and a launcher, and renders escaped output to a bounded local UI. See [BUILD](docs/lang/BUILD.md). It does not execute the source during build or provide native GUI/game support.
