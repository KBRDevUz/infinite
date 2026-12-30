pub mod ast;
mod checker;
mod digest;
pub mod ir;
pub mod lexer;
pub mod native;
mod monomorphize;
mod collections;
pub mod numeric;
pub mod optimizer;
pub mod parser;
mod primitives;
pub mod project;
mod runtime;
pub mod stdlib;
pub mod value;
pub mod vm;

pub fn check(source: &str) -> ast::Result<()> {
    checker::check(&monomorphize::expand(&parser::parse(source)?)?)
}

pub fn run(source: &str) -> ast::Result<String> {
    let program = monomorphize::expand(&parser::parse(source)?)?;
    checker::check(&program)?;
    runtime::execute(&program)
}

/// Compile and execute typed stack IR.
pub fn run_ir(source: &str) -> ast::Result<String> {
    vm::execute(&ir::compile(source)?)
}

/// Execute verified and conservatively optimized typed stack IR.
pub fn run_optimized(source: &str) -> ast::Result<String> {
    let (module, _) = optimizer::optimize(&ir::compile(source)?)?;
    vm::execute(&module)
}
