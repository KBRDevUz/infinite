# INFINITE 0.1.0-alpha.1 — experimental first prerelease

INFINITE is an original typed language written in Rust. This is an experimental
prerelease for learning, trusted local applications, and numerical experiments,
not a stable production platform.

## Download

- Windows x64: ZIP, includes inf.exe and standalone native .exe examples.
- Linux x86_64: tar.gz, includes inf and executable native examples.
- macOS ARM64 (Apple Silicon): tar.gz, includes inf and executable native examples.

Verify the accompanying SHA-256 checksum, extract the archive and read START-HERE.txt.
Each package contains the MIT license, documentation, complete built-in catalog,
engine report, example .inf files, three native executable examples and static web demo.

## Highlights

- Static typing, checked integers, scalar/array types, explicit generics and move-flow.
- AST reference interpreter, independent verified typed IR VM, conservative optimized
  VM and experimental host-native AOT compiler through Rust source and host rustc.
- 404 fixed standard-library operations plus 21 generic array operations (425 total).
- Bounded exact bigint, decimal and rational, matrix/complex operations, numerical,
  polynomial, probability, FFT, robust statistics and ODE/PDE algorithms.
- Explicit coupled IVP, adaptive RK4, implicit Euler, linear BVP, bracketed two-state
  shooting, 1D heat/wave and rectangular 2D heat.
- Strict offline local packages and SHA-256 lockfiles, static HTML/CSS/SCSS packaging
  (SCSS requires external Sass), allowlisted typed VM embedding, trusted local HTTP.
- Uzbek programming guide, complete API reference and verified correct/incorrect examples.
- Strict cross-platform Rustfmt, Clippy, tests, release-mode builds and packaged
  four-path output comparison required before publishing release assets.

## Documentation

- [Uzbek coding guide](https://github.com/KBRDevUz/infinite/blob/v0.1.0-alpha.1/docs/GUIDE_UZ.md)
- [Complete API reference](https://github.com/KBRDevUz/infinite/blob/v0.1.0-alpha.1/docs/REFERENCE.md)
- [Correct and incorrect code](https://github.com/KBRDevUz/infinite/blob/v0.1.0-alpha.1/docs/ERRORS_UZ.md)
- [Language specification](https://github.com/KBRDevUz/infinite/blob/v0.1.0-alpha.1/docs/LANGUAGE.md)

## Limitations

Not a full borrow checker or security sandbox. No direct LLVM/Cranelift,
public HTTP server, production auth/TLS/database, native GUI toolkit, mobile
toolchain, cross-compilation, general symbolic solver or all possible
differential equations. Native AOT build of new source requires host rustc;
standalone native examples do not. No Apple notarization or Windows installer.
macOS ARM64 and Windows x64/Linux x64 only; other architectures unverified.
MIT licensed. No stability or universal numerical accuracy guarantee.
