# INFINITE Programming Language

INFINITE is an experimental, original typed programming language with a modular Rust frontend, interpreter and built-in standard library. It includes an experimental host-native compiler backend via Rust source generation and rustc. Not a stable 1.0 release.

## Quick start

```sh
cargo test --all-targets
cargo run -- run examples/hello.inf
cargo run -- run examples/science.inf
cargo run -- check examples/science.inf
cargo run -- builtins
cargo run -- ir examples/science.inf
cargo run -- run-ir examples/science.inf
cargo run -- run-ir examples/precision.inf
cargo run -- ir-opt examples/advanced.inf
cargo run -- run-opt examples/advanced.inf
cargo run -- emit-rust examples/advanced.inf
cargo run -- build examples/advanced.inf -o advanced-native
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

The standard library provides 303 functions in 17 namespaces: math, int, bits, convert, list, stats, geometry, finance, units, text, bigint, decimal, matrix, rational, complex, poly and numeric. See [STDLIB](docs/STDLIB.md) for exact signatures and tested examples. Int arithmetic is checked; floating arithmetic uses finite IEEE-754 binary64, not arbitrary-precision decimals (use decimal or bigint explicitly). No implicit numeric conversions.

The checker validates all function definitions, call signatures, scoped names, mutability, operators and return paths without executing programs. Runtime domain errors occur only during execution. Functions, recursion, if/else, while, mutable bindings and floating vectors are supported. Execution resources have bounds but the runtime is not a security sandbox.

See [language specification](docs/LANGUAGE.md), [architecture](ARCHITECTURE.md), [status](STATUS.md), [tasks](TASKS.md) and [roadmap](ROADMAP.md). The typed stack IR is generated with `inf ir` and runs in an independent, bounded stack VM with `inf run-ir`. `inf run` keeps the AST reference interpreter. First-class bigint (4096 decimal digit cap), decimal (1024 fractional digit cap, half-even division/rounding), and matrix (64×64 finite binary64) types are explicit. Rational fractions are exact within bigint bounds, and complex values use finite binary64. Polynomial and sampled numerical algorithms have explicit size and domain limits. `inf ir-opt` displays verified optimized IR; `inf run-opt` executes it. The experimental `inf build file.inf -o output` backend emits and compiles host-native Rust code, requires rustc, and refuses to overwrite output. On Windows use an .exe filename. Direct LLVM/Cranelift lowering, cross-compilation, proof of ownership/borrowing, package management, hosted runtimes and mobile SDKs remain future work.


## License

INFINITE is licensed under the [MIT License](LICENSE), matching the existing Cargo package metadata.
