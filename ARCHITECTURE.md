# Current architecture (experimental)

Rust `src/main.rs` contains lexical scanning (tokens with line/column), Pratt expression parsing into an AST, simple semantic prechecking through evaluation, a deterministic interpreter, and a command-line interface.

The project does **not** yet have separate modules, real static type inference, high/low intermediate representations, optimization, native code generation or an ownership checker. Splitting the compiler into independent, testable components is the next architectural milestone.
