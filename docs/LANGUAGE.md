# INFINITE 0.1.0 — draft language specification

**Experimental implementation subset, not a stable specification.**

## Grammar

```text
program := 'fn' 'main' '(' ')' '{' statement* '}' EOF
statement := 'let' IDENT '=' expression ';'
           | 'print' '(' expression ')' ';'
expression := INTEGER | STRING | 'true' | 'false' | IDENT
           | '(' expression ')' | '-' expression
           | expression ('+' | '-' | '*' | '/') expression
```

One main function, no parameters. Identifiers: ASCII letter or underscore followed by ASCII letters, digits or underscores. `//` comments end at newline. `*` and `/` bind before `+` and `-`; operators left-associative; prefix unary minus binds tighter. Both braces and semicolons are required.

## Semantics

- Integer literals are signed 64-bit; arithmetic is checked and overflow/division by zero are errors; integer division truncates toward zero.
- Strings use double quotes with `\\n`, `\\t`, `\\"`, and `\\\\` escapes. `string + string` concatenates.
- Boolean literals are `true` and `false`. No implicit conversions.
- Immutable `let` variables have program scope. Duplicate declarations and use before declaration are errors.
- `print(expression)` renders the value followed by newline. `inf check` evaluates expressions without emitting output; it is not a full static type checker.
- Lexical and syntax errors include line/column; not all evaluation errors have source spans.
- Modules, interfaces, generics, macros, type annotations, user functions, async and ownership are proposed, **unsupported**.

| Capability | Rust interpreter | Native backend | PHP | Python |
| --- | --- | --- | --- | --- |
| Basic expressions, variables, print | Authored, CI unverified | Unsupported | Unsupported | Unsupported |
| Functions, imports, async, ownership | Unsupported | Unsupported | Unsupported | Unsupported |

Treat all features outside this table as proposed unless code and tests prove otherwise.
