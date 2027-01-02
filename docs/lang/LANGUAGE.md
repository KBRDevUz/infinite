# INFINITE experimental language specification

## Standalone source imports

A standalone file may begin with zero or more declarations of the form
`use IDENTIFIER;`. Each identifier names one installed package or standard
extension. Imports must precede functions. Unknown and duplicate names are
errors. Calls use qualified names. Core intrinsics remain available. Projects
continue to use inf.toml and the project lock file. Desktop users can inspect
imports with `inf lib deps FILE` and install missing sources with `inf lib sync FILE`.
See [library installation](LIBRARIES.md).

~~~inf
use ringx;
use text;
fn main() {
    print(ringx.previous(0, 4));
    print(text.is_blank(" "));
}
~~~

App builds traverse calls from main, the configured view and handlers. This
removes unused guest functions from executable IR. The shared engine and its
built-in primitives remain in the host.

**Source filenames:** use `.infy` (primary) or `.infinite` (equivalent). Both are case-sensitive. The old `.inf` suffix is rejected; manually rename files and update `inf.toml` entry paths. The `inf` CLI, manifest, lockfile and `.infapp` application format retain their names.

## Syntax
A program contains one or more functions and exactly one zero-parameter, unit-returning `fn main()`. Function names are unique. User functions are declared `fn name(arg: type, ...) -> type { ... }`; omitted return annotation means unit. Declaration order is irrelevant; functions can recurse. Parameters are immutable.

Statements:
- `let name = expr;`, `let name: type = expr;`, `let mut name: type = expr;`
- `name = expr;` modifies the nearest mutable binding.
- `print(expr);`, `expr;`, `return expr;`, `return;`
- `if condition { ... } else { ... }` (else optional), `while condition { ... }`.

Semicolons are required after simple statements. Blocks create lexical scopes. Duplicate names in one scope are rejected; inner blocks can shadow outer names. Functions do not capture caller variables. Return paths are conservatively checked; loops are not assumed to return.

ASCII identifiers contain letters, digits and underscores and start with a letter/underscore. Comments begin with `//`. String escapes: newline, carriage return, tab, quote and backslash. Float literals require leading digit and decimal point and/or exponent. Operators by ascending precedence: `||`, `&&`, `== !=`, `< <= > >=`, `+ -`, `* / %`, unary `- !`. Binary operators associate left. Boolean AND/OR short-circuit. Calls and grouping parentheses bind tightly.

## Types
- `int`: signed i64, checked arithmetic, division truncates toward zero. Literal magnitude must fit positive i64 before unary minus (minimum value can be computed as -9223372036854775807 - 1).
- `float`: finite binary64, approximate floating arithmetic, invalid domain/non-finite result errors.
- `bool`: true/false.
- `string`: Unicode UTF-8, concatenation and exact equality.
- `floats`: immutable finite float vector; literal `[1.0, 2.0]` or empty `[]`; element types are strict, no coercions. Vector equality compares values.
- `unit`: return-only value, not storable or accepted as a parameter.

No implicit int/float conversions. Equality accepts same non-unit type; ordering accepts int, float, bigint, decimal and rational (not complex or matrices). Conditions must be bool. Function calls validate arity and arguments. Use `convert.float` or `convert.int` explicitly when needed. The [standard library](STDLIB.md) is built in; dotted names refer to builtins, direct linked dependency aliases, class methods or record fields as specified below.

`inf check` performs static checking only: even `1/0` type-checks, but running it fails. Error messages include source line/column. Runtime is bounded by source/token/nesting limits, 200,000 expression/statement/call steps, call depth 64, vector length 4096 and string/output size limits. These are reliability guards, not a security sandbox or complete resource accounting. Built-ins have their own domain and size limits.

Direct LLVM/Cranelift backend, nested generic arrays, general imports, full ownership, references, async, and PHP/Python parity remain unsupported.


`inf ir file.infy` parses/checks and lowers the program into verified typed stack instructions including source positions. `inf run-ir file.infy` executes verified IR using explicit call frames and operand stacks. `inf run file.infy` remains the reference AST interpreter. Both engines have bounded call depth 64 and 200,000 execution steps (steps are counted differently, so limits may be reached at different points). They share primitive arithmetic and standard-library semantics. These interpreter modes are not native code or a security sandbox.

## Extended numeric types
- `bigint`: signed arbitrary-precision integer (bounded to 16384 decimal digits); construct from a decimal string or explicit int conversion. Operators +, -, *, /, %, unary minus, and comparisons are exact within bounds. Division truncates toward zero and remainder has dividend sign.
- `decimal`: exact decimal coefficient and canonical scale up to 4096 fractional digits, with coefficient limited like bigint. Operators +, -, *, negation and comparisons are exact within bounds. Division and rounding require explicit `decimal.div(a,b,scale)` / `decimal.round(a,scale)`, using round-half-to-even. Intermediate coefficient or scale overflow errors; no implicit float conversion. Canonical display removes insignificant trailing zeros.
- `matrix`: immutable dense finite binary64 matrix (1..128 rows/columns); construct with `matrix.new(rows,cols,values)` in row-major order. +, -, * perform shape-checked matrix operations; unary minus scales by -1. Equality is exact value/shape equality; ordering is unsupported. Linear algebra uses partial pivoting; ill-conditioned problems may have substantial floating-point error.

- `rational`: reduced signed bigint numerator with strictly positive bigint denominator (each bounded to 16384 decimal digits). Operators +, -, *, /, unary minus, comparisons; no remainder or implicit conversions. Cross-cancellation reduces intermediate overflow; exact comparison uses continued fractions.
- `complex`: finite binary64 real and imaginary components. Operators +, -, *, /, unary minus and equality; ordering unsupported. Elementary functions use principal branches, reject invalid domains or nonfinite components, and may reject overflow-prone intermediates.

## Optimized IR

`inf ir-opt file.infy` displays verified optimized IR; `inf run-opt file.infy` executes it. Opt-in block-local literal folding preserves checked operations and source diagnostics; unreachable code and unused literal drops are pruned, branch targets remapped and verifier rerun. It does not evaluate calls or rearrange arithmetic. Resource instruction counts can differ; no wall-time or security-isolation guarantees.

Polynomial and sampled numerical functions use ascending coefficient float vectors (up to 256 coefficients), degree -1 for the zero polynomial, interpolation of up to 64 distinct nodes, and grids up to 4096 samples. These algorithms use approximate floating point; ill-conditioned systems and extreme inputs may lose precision or fail. See [STDLIB](STDLIB.md).

## Experimental host-native build

`inf emit-rust file.infy` emits standalone Rust source from verified optimized IR. `inf build file.infy -o output` defaults to the INFINITE backend (Windows use .exe); native UI embeds optimized IR with the installed runtime. Use `--engine rust` explicitly to compile with host rustc. It does not run the compiled program and does not overwrite existing output paths. Native code uses direct Rust function calls, statically emitted basic blocks and shared checked values and built-ins. It retains optimized IR instruction budget, call depth, output limit and diagnostic spans; no claim of sandboxing, cross-target toolchains, direct LLVM API, ownership or guaranteed native performance.

## Explicit move (experimental)

`move name` is an expression transferring the current value out of the nearest binding. Its result has the same type as the binding. The source cannot be read or moved again, including through aliases of its *name*, until a mutable binding is assigned a new value. Ordinary reads retain backward-compatible copy/reference-counted behavior (not implicit move); no unique allocation or aliasing proof is claimed. The flow checker conservatively joins availability across both branches and short-circuit paths and requires previously available bindings to be restored before a loop backedge. Returning branches do not poison a continuing path. This conservative analysis may reject safe programs; full borrow references, lifetimes and automatic ownership remain future work. IR Take invalidates the slot during verification and execution; native generated code takes the local value instead of cloning.

See [PROJECTS](PROJECTS.md) for local package manifests and lockfile behavior.

## Scientific computing extensions

Special functions, probability distributions, radix-2 FFT, bounded signal processing, robust statistics and fixed-step differential equation solvers are available on existing finite float/vector types. See [SCIENCE](SCIENCE.md) for parameters, work bounds, error behavior and accuracy limitations. No new type or syntax; these are approximate binary64 algorithms, not general callbacks, exact special functions or tensor types. Adaptive IVP methods are described below.

## Generic functions and arrays

Explicit generic functions and flat homogeneous `array<T>` values are supported with concrete specialization and 21 typed collection operations. See [GENERICS](GENERICS.md) for syntax, limits, mutation semantics and current restrictions. No automatic type inference, traits, nested arrays or full borrowing/lifetimes yet.

## General differential equations and application embedding

General explicit coupled IVP, adaptive RK4 and implicit backward Euler use validated bounded postfix equations, rather than dynamically evaluated .infy source. A linear Dirichlet BVP, bracketed two-state shooting, 1D heat/wave and rectangular 2D heat stencils are available. See [SCIENCE](SCIENCE.md).
The application embedding API and static UI tooling are specified in [APPLICATIONS](APPLICATIONS.md). Execution across AST, VM, optimized VM and native also consumes a conservative aggregate built-in work quota. This distinct policy counter is not a time or memory sandbox.

Larger matrices can be constructed with zeros, identity, diagonal and set.
The general floats vector remains limited to 4096 entries, so matrix.new and
matrix.flatten cannot transfer more than 4096 elements at once. Use row/col
access for larger matrices. The integer power exponent cap remains 4096.

## Nominal record and class types (experimental)

Declare record types before functions that use them. A name starts with an
uppercase ASCII letter. Up to 128 records in a linked project, with 1–8
unique fields each; fields are concrete scalar or flat array types. Records
are nominal: two declarations with identical layouts remain distinct types.
Construction supplies positional field values in declaration order.
Classes additionally support statically resolved methods with an explicit
first parameter `self: ClassName`.

```inf
class User {
    name: string;
    age: int;
    fn birthday(self: User) -> User {
        let mut copy = self;
        copy.age = copy.age + 1;
        return copy;
    }
}
fn main() {
    let mut user = User("Ali", 20);
    let original = user;
    user.age = 21;
    let updated = User.birthday(user);
    print(updated.age);
}
```

Use a named binding for field access on a returned value, e.g.
`let updated = User.birthday(user); print(updated.age);`.
The named class call `User.birthday(user)` is static dispatch, not a
virtual receiver. Fields can be read directly (`user.name`) and updated
through mutable named bindings (`user.age = 21`); the previous record remains
unchanged in other aliases. Classes support returns, equality and explicit
generic specialization as a type argument. No implicit constructors,
inheritance, polymorphic interfaces, nested record fields, arrays of records,
dynamic dispatch or shared mutable references. Linked package classes have
distinct record identities, even when their unqualified names match; class
names themselves are local to their declaration module. Returned library
records can be inferred and accessed by field in a caller. No record
data crosses the trusted primitive host embedding boundary.

## Typed recovery and throw

```inf
fn quotient(n: int) -> int {
    if n == 0 { throw { "invalid denominator" }; }
    return 10 / n;
}
fn main() {
    print(try { quotient(0) } catch (error) { text.len(error) });
    print(try { 1 / 0 } catch { 42 });
}
```

The protected expression and fallback must have identical types; the optional
catch binding is an immutable string containing a domain-error message, scoped
only to the fallback. The fallback is evaluated only on failure. Errors from
checked operators, builtin operations, array operations and called user
functions (including explicit `throw { string_expression };`) can propagate
to the nearest catch across frames. Resource step, call-depth, aggregate
builtin work and output quotas, structural IR errors and native process
crashes are never caught. Domain-specific numeric/collection size failures
can be recovered but quotas are not refunded. Printing performed before a
caught error is retained. Explicit move in a protected expression is
rejected; fallback flow is conservatively joined. No general Result type,
statement-block exception handling, or finally syntax is provided yet.

## Application builds

See [BUILD](BUILD.md) for bounded application packaging, automatic UI selection, and the host Rust AOT alternative.

See [runtime-assisted AOT and Python-independent native UI](DIRECT_UI.md) for `build-native` and `ui-native`. The former supports all concrete language types via a checked value ABI; the latter uses native OS widgets without Python.

Native Rust GUI builds use the existing declarative tree and typed callbacks, with no new source grammar; see [NATIVE_UI](NATIVE_UI.md).

## UI export profiles

The [UI translator](UI_TRANSLATOR.md) generates an HTML-printing program
and optional JSON source pair for .infy, or a typed native view with
ui/native.conf for .infinite. Existing source parsing stays compatible.

The bounded INFINITE-UI 1 tree accepts a standalone `widget` leaf followed
by a tab and one of clock, utc, file, scroll, tone, video, poster, motion
or vector. See [native UI](NATIVE_UI.md) for the closed set of local
presentations. Program syntax and scalar types are unchanged.

The widget vocabulary also accepts the built-in motion names fade, slide,
scale, pulse, spin, bounce, flip, shimmer and still. No additional arguments
are accepted.
