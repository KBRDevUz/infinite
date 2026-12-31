# INFINITE project goal

Build an original high-performance, portable, memory-safe programming language with `.infy` sources, `inf.toml` manifests, and a unified `inf` CLI. Long-term target: a modular Rust compiler with validated ownership/borrowing and native backend, optional restricted PHP and Python runtimes, cross-runtime conformance, and real Windows/Linux/macOS/Android/iOS/WASM toolchains.

Non-negotiable: code and passing tests before completion claims; never pretend a PHP interpreter has native OS capabilities; document platform restrictions and Apple SDK/signing requirements; no fabricated performance benchmarks; never compromise security for speed; stabilize before 1.0.0.

Prioritize a real executable engine, compiler components, safety and tests before website and optional SDKs. Progress is tracked in STATUS.md and TASKS.md.

Near-term: ship bounded VM-backed app bundles while host Rust AOT remains optional; replace Rust source code generation with an independent backend only after verified conformance.
