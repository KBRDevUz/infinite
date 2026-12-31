# INFINITE — engineering directive (operational synopsis)

The original user-supplied 1,168-line engineering directive is the project vision; this repository synopsis is not a verbatim copy. Consult GOAL.md, AGENTS.md, ROADMAP.md and the issue/PR context.

Build INFINITE as a real high-performance, memory-safe programming language with .infy sources, inf.toml projects, a unified inf CLI, compiler frontend/IR/backend, ownership and borrowing safety, native platform toolchains, restricted PHP/Python runtimes for hosting, standard library, packages, VS Code LSP, docs, secure deployment, conformance and reproducible benchmarks.

**Session protocol:** Read AGENTS.md, GOAL.md, STATUS.md, ROADMAP.md, TASKS.md, DECISIONS.md and language spec; inspect code and CI; implement the highest priority unfinished real feature; run relevant tests; document verified outcomes and any blockers; commit changes; update trackers and leave an exact continuation checkpoint. Never invent progress, benchmark numbers, build results, or feature completeness. Never mark a module complete merely because a directory exists. Protect memory safety and server isolation.

**Priority phases:** 0 foundation; 1 lexer/parser/AST/checker and executable demo; 2 ownership and types; 3 native IR and codegen; 4 PHP/Python runtime parity; 5 standard library/packages/CLI; 6 hosting deployment; 7 platform SDKs; 8 LSP/formatter/debugger; 9 documentation/security/performance/release. A stable 1.0.0 must wait for verified compatibility and stability criteria.

The canonical language documentation is docs/lang/. Maintain the build selector and input limits; do not misrepresent the current Rust-based runtime as a self-hosted compiler.
