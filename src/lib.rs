pub mod app_build;
pub mod app_image;
pub mod ast;
pub mod backend;
pub mod build_project;
pub mod build_watch;
mod checker;
mod collections;
pub mod console;
pub mod debugger;
pub mod digest;
pub mod direct;
pub mod direct_arm;
pub mod distribution;
pub mod host;
pub mod host_ffi;
pub mod http;
pub mod ir;
pub mod lexer;
pub mod libraries;
mod monomorphize;
mod namespace;
pub mod native;
pub mod native_image;
pub mod native_ui;
pub mod numeric;
pub mod optimizer;
pub mod packages;
pub mod parser;
mod primitives;
pub mod project;
mod runtime;
pub mod sandbox;
pub mod source;
pub mod state;
pub mod stdlib;
pub mod tooling;
pub mod ui_config;
pub mod ui_core;
pub mod ui_infer;
pub mod ui_layout;
pub mod ui_session;
#[path = "../uilibs/native-theme.rs"]
pub mod ui_theme;
pub mod value;
pub mod vm;
pub mod web;
pub mod web_build;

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
