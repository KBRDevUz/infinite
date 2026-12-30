# INFINITE Programming Language

INFINITE is a new experimental programming language. This repository currently contains an **experimental Rust interpreter**, not yet a production native compiler.

## Build and run

Install Rust stable and Cargo:

```sh
cargo test
cargo run -- run examples/hello.inf
cargo run -- check examples/hello.inf
cargo run -- help
cargo install --path .
inf run examples/hello.inf
```

## Supported experimental language subset

```inf
fn main() {
    let language = "INFINITE";
    let answer = 6 * 7;
    print("Hello, " + language);
    print(answer);
}
```

Supports a single `fn main()`, immutable `let`, signed i64 arithmetic with overflow checking, strings, booleans, `print`, parentheses, semicolons, and line comments. The current `check` command evaluates expressions without printing. **It is not yet a real static type or ownership checker.**

No LLVM/native machine code, modules, generics, async, ownership/borrowing checker, package manager, mobile SDK, PHP runtime or Python runtime is implemented yet. The interpreter is not sandboxed.

See [GOAL.md](GOAL.md), [ROADMAP.md](ROADMAP.md), [STATUS.md](STATUS.md), [TASKS.md](TASKS.md), [docs/LANGUAGE.md](docs/LANGUAGE.md), and [ARCHITECTURE.md](ARCHITECTURE.md). CI validates compile, Clippy, tests and smoke example; passing status must be checked in GitHub Actions.
