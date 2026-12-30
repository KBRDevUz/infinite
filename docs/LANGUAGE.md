# INFINITE experimental language specification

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

No implicit int/float conversions. Equality accepts same non-unit type; ordering accepts same numeric type. Conditions must be bool. Function calls validate arity and arguments. Use `convert.float` or `convert.int` explicitly when needed. The [standard library](STDLIB.md) is built in; dotted names refer to registered namespaces, not user modules.

`inf check` performs static checking only: even `1/0` type-checks, but running it fails. Error messages include source line/column. Runtime is bounded by source/token/nesting limits, 200,000 expression/statement/call steps, call depth 64, vector length 4096 and string/output size limits. These are reliability guards, not a security sandbox or complete resource accounting. Built-ins have their own domain and size limits.

Native backend, arbitrary precision decimal, generic arrays, user modules, ownership, references, async, and PHP/Python parity remain unsupported.


`inf ir file.inf` parses/checks and lowers the program into verified typed stack instructions including source positions. The IR is an inspection and compiler-development interface, not native code and not yet executable.
