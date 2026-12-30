pub mod ast;
mod checker;
pub mod ir;
pub mod lexer;
pub mod parser;
mod runtime;
pub mod stdlib;
pub mod value;

pub fn check(source: &str) -> ast::Result<()> {
    checker::check(&parser::parse(source)?)
}

pub fn run(source: &str) -> ast::Result<String> {
    let program = parser::parse(source)?;
    checker::check(&program)?;
    runtime::execute(&program)
}
