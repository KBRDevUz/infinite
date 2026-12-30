# INFINITE Programming Language

INFINITE is an experimental, original typed programming language with a modular Rust frontend, interpreter and built-in standard library. This is not a native compiler or stable 1.0 release.

## Quick start

```sh
cargo test --all-targets
cargo run -- run examples/hello.inf
cargo run -- run examples/science.inf
cargo run -- check examples/science.inf
cargo run -- builtins
cargo run -- ir examples/science.inf
cargo install --path .
```

```inf
fn area(radius: float) -> float {
    return geometry.circle_area(radius);
}

fn main() {
    let samples: floats = [1.0, 2.0, 3.0];
    print(stats.mean(samples));
    print(area(5.0));
    print(int.factorial(10));
}
```

The standard library provides 154 functions in ten namespaces: math, int, bits, convert, list, stats, geometry, finance, units and text. See [STDLIB](docs/STDLIB.md) for exact signatures and tested examples. Int arithmetic is checked; floating arithmetic uses finite IEEE-754 binary64, not arbitrary-precision decimals. No implicit numeric conversions.

The checker validates all function definitions, call signatures, scoped names, mutability, operators and return paths without executing programs. Runtime domain errors occur only during execution. Functions, recursion, if/else, while, mutable bindings and floating vectors are supported. Execution resources have bounds but the runtime is not a security sandbox.

See [language specification](docs/LANGUAGE.md), [architecture](ARCHITECTURE.md), [status](STATUS.md), [tasks](TASKS.md) and [roadmap](ROADMAP.md). The experimental typed stack IR is generated and verified with inf ir; the AST interpreter remains the execution engine. Native code generation, proof of ownership/borrowing, package management, hosted runtimes and mobile SDKs remain future work.

