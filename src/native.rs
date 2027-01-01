//! Host-native ahead-of-time backend via self-contained Rust source and rustc.
//! Emits direct Rust calls and basic blocks, with no runtime IR opcode decoder.
//! Only verified optimized IR is emitted; target is the installed rustc host.
use crate::{
    ast::{Diagnostic, Result, Span, Type},
    ir::{Kind, Module},
    optimizer, stdlib,
    value::Value,
};
use std::{
    collections::HashMap,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

const MAX_INSTRUCTIONS: usize = 50_000;
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

fn span(s: Span) -> String {
    format!("Span{{line:{},column:{}}}", s.line, s.column)
}
fn ty(t: Type) -> String {
    match t {
        Type::Array(element) => format!("Type::Array(Scalar::{element:?})"),
        Type::Record(id) => format!("Type::Record({id})"),
        _ => format!("Type::{t:?}"),
    }
}
fn types(ts: &[Type]) -> String {
    format!(
        "&[{}]",
        ts.iter().map(|&t| ty(t)).collect::<Vec<_>>().join(",")
    )
}
fn rust_float(x: f64) -> String {
    format!("f64::from_bits({}u64)", x.to_bits())
}
fn floats(xs: &[f64]) -> String {
    format!(
        "vec![{}]",
        xs.iter()
            .map(|&x| rust_float(x))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn literal(value: &Value) -> String {
    match value{
        Value::Int(x)=>format!("Value::Int({x}i64)"),
        Value::Float(x)=>format!("Value::Float({})",rust_float(*x)),
        Value::Bool(x)=>format!("Value::Bool({x})"),
        Value::String(x)=>format!("Value::String({:?}.into())",x.as_ref()),
        Value::Floats(x)=>format!("Value::Floats({}.into())",floats(x)),
        Value::BigInt(x)=>format!("Value::BigInt(numeric::bigint::BigInt::parse({:?}).expect(\"verified literal\").into())",x.to_string()),
        Value::Decimal(x)=>format!("Value::Decimal(numeric::decimal::Decimal::parse({:?}).expect(\"verified literal\").into())",x.to_string()),
        Value::Rational(x)=>format!("Value::Rational(numeric::rational::Rational::parse({:?}).expect(\"verified literal\").into())",x.to_string()),
        Value::Complex(x)=>format!("Value::Complex(numeric::complex::Complex::new({},{}).expect(\"verified literal\"))",rust_float(x.real()),rust_float(x.imag())),
        Value::Matrix(x)=>format!("Value::Matrix(numeric::matrix::Matrix::new({},{},{}).expect(\"verified literal\").into())",x.rows(),x.cols(),floats(x.data())),
        Value::Array(_) | Value::Record(_)=>unreachable!("IR aggregate constants are rejected"),
        Value::Unit=>"Value::Unit".into(),
    }
}
fn module(out: &mut String, name: &str, source: &str) {
    writeln!(out, "mod {name} {{\n{source}\n}}").unwrap();
}
fn prelude(out: &mut String) {
    out.push_str("#![allow(dead_code, unused_imports, unused_variables, unused_mut, unused_assignments, unreachable_code)]\n");
    for line in include_str!("../LICENSE").lines() {
        writeln!(out, "// {line}").unwrap();
    }
    module(out, "ast", include_str!("ast.rs"));
    out.push_str("mod numeric {\npub type NumericResult<T> = std::result::Result<T,String>;\n");
    for (name, source) in [
        ("bigint", include_str!("numeric/bigint.rs")),
        ("decimal", include_str!("numeric/decimal.rs")),
        ("matrix", include_str!("numeric/matrix.rs")),
        ("complex", include_str!("numeric/complex.rs")),
        ("rational", include_str!("numeric/rational.rs")),
        ("polynomial", include_str!("numeric/polynomial.rs")),
        ("sampled", include_str!("numeric/sampled.rs")),
        ("special", include_str!("numeric/special.rs")),
        ("dist", include_str!("numeric/dist.rs")),
        ("signal", include_str!("numeric/signal.rs")),
        ("robust", include_str!("numeric/robust.rs")),
        ("ode", include_str!("numeric/ode.rs")),
        ("ivp", include_str!("numeric/ivp.rs")),
    ] {
        writeln!(out, "pub mod {name} {{\n{source}\n}}").unwrap();
    }
    out.push_str("}\n");
    module(out, "value", include_str!("value.rs"));
    module(out, "web", include_str!("web.rs"));
    module(out, "stdlib", include_str!("stdlib.rs"));
    module(out, "collections", include_str!("collections.rs"));
    module(out, "primitives", include_str!("primitives.rs"));
    out.push_str(include_str!("native_support.rs.txt"));
}

fn leaders(code: &[crate::ir::Instruction]) -> Vec<bool> {
    let mut leader = vec![false; code.len()];
    leader[0] = true;
    for pc in (64..code.len()).step_by(64) {
        leader[pc] = true;
    }
    for (pc, inst) in code.iter().enumerate() {
        match inst.kind {
            Kind::Jump(target) | Kind::BranchFalse(target) | Kind::BeginCatch(target, _) => {
                leader[target] = true;
                if pc + 1 < code.len() {
                    leader[pc + 1] = true;
                }
            }
            Kind::Return(_) | Kind::Unreachable | Kind::Throw | Kind::EndCatch
                if pc + 1 < code.len() =>
            {
                leader[pc + 1] = true
            }
            _ => {}
        }
    }
    leader
}

/// Emit a standalone, auditable Rust program using verified optimized IR.
/// Source names never become Rust identifiers; string literals are escaped.
pub fn emit(module_ir: &Module) -> Result<String> {
    emit_program(module_ir, None)
}

fn emit_program(module_ir: &Module, ui: Option<&str>) -> Result<String> {
    let (m, _) = optimizer::optimize(module_ir)?;
    let total: usize = m.functions.iter().map(|f| f.code.len()).sum();
    if total > MAX_INSTRUCTIONS {
        return Err(Diagnostic::new(
            Span { line: 1, column: 1 },
            "native IR instruction limit exceeded",
        ));
    }
    let indices: HashMap<_, _> = m
        .functions
        .iter()
        .enumerate()
        .map(|(i, f)| (f.name.as_str(), i))
        .collect();
    let mut out = String::new();
    if ui.is_some() {
        out.push_str("#![cfg_attr(target_os = \"windows\", windows_subsystem = \"windows\")]\n");
    }
    prelude(&mut out);
    for (id, function) in m.functions.iter().enumerate() {
        writeln!(
            out,
            "fn inf_f{id}(ctx:&mut Context, actual:Vec<Value>, entry_span:Span)->Result<Value>{{"
        )
        .unwrap();
        writeln!(out,"ctx.enter(entry_span)?;\nlet result=(||->Result<Value>{{\nlet mut locals=vec![None;{}];\nfor (slot,value) in locals.iter_mut().zip(actual){{*slot=Some(value);}}\nlet mut stack=Vec::<Value>::new();\nlet mut block=0usize;\nlet mut handlers=Vec::<(usize,usize,bool)>::new();\n'machine:loop{{\nmacro_rules! recover{{($r:expr)=>{{match $r{{Ok(v)=>v,Err(e)=>{{if e.recoverable{{if let Some((target,base,binding))=handlers.pop(){{stack.truncate(base);if binding{{stack.push(Value::String(e.message.into()));}}block=target;continue 'machine;}}}}return Err(e);}}}}}};}}\nmatch block{{",function.locals.len()).unwrap();
        let leader = leaders(&function.code);
        for (pc, inst) in function.code.iter().enumerate() {
            if leader[pc] {
                writeln!(out, "{pc}=>{{").unwrap();
            }
            writeln!(out, "{{let s={};ctx.step(s)?;", span(inst.span)).unwrap();
            let terminal = match &inst.kind {
                Kind::Push(v) => {
                    writeln!(out, "stack.push({});", literal(v)).unwrap();
                    false
                }
                Kind::Load(slot) => {
                    writeln!(out,"stack.push(locals[{slot}].as_ref().ok_or_else(||Diagnostic::new(s,\"IR load before initialization\"))?.clone());").unwrap();
                    false
                }
                Kind::Take(slot) => {
                    writeln!(out,"stack.push(locals[{slot}].take().ok_or_else(||Diagnostic::new(s,\"IR take before initialization\"))?);").unwrap();
                    false
                }
                Kind::Store(slot) => {
                    writeln!(
                        out,
                        "locals[{slot}]=Some(pop(&mut stack,{},s)?);",
                        ty(function.locals[*slot])
                    )
                    .unwrap();
                    false
                }
                Kind::Neg(t) => {
                    writeln!(
                        out,
                        "let v=pop(&mut stack,{},s)?;let v=recover!(primitives::negate(s,v));stack.push(v);",
                        ty(*t)
                    )
                    .unwrap();
                    false
                }
                Kind::Not => {
                    out.push_str("let v=pop(&mut stack,Type::Bool,s)?;stack.push(Value::Bool(v==Value::Bool(false)));\n");
                    false
                }
                Kind::Binary(op, input, result) => {
                    writeln!(out,"let r=pop(&mut stack,{0},s)?;let l=pop(&mut stack,{0},s)?;let v=recover!(primitives::binary(s,Op::{op:?},l,r));if v.ty()!={1}{{return Err(Diagnostic::new(s,\"IR binary result mismatch\"));}}stack.push(v);",ty(*input),ty(*result)).unwrap();
                    false
                }
                Kind::Vector(count) => {
                    writeln!(out, "let v=vector(&mut stack,{count},s)?;stack.push(v);").unwrap();
                    false
                }
                Kind::Array(op, element, count) => {
                    let (params, result) = op
                        .signature(*element, *count)
                        .expect("verified array instruction");
                    writeln!(out,"let a=args(&mut stack,{},s)?;let v=recover!(collections::call(ArrayOp::{op:?},Scalar::{element:?},a,s));if v.ty()!={}{{return Err(Diagnostic::new(s,\"IR array result mismatch\"));}}stack.push(v);",types(&params),ty(result)).unwrap();
                    false
                }
                Kind::RecordNew(id) => {
                    let record = &m.records[*id as usize];
                    let ts = types(&record.types());
                    writeln!(out, "let a=args(&mut stack,{ts},s)?;stack.push(value::RecordValue::create({id},{:?},{ts},a,s)?);", record.name).unwrap();
                    false
                }
                Kind::RecordGet(id, index) => {
                    let ty = ty(m.records[*id as usize].fields[*index].1);
                    writeln!(out,"let base=pop(&mut stack,Type::Record({id}),s)?;stack.push(value::RecordValue::get(base,{id},{index},{ty},s)?);").unwrap();
                    false
                }
                Kind::RecordSet(id, index) => {
                    let ty = ty(m.records[*id as usize].fields[*index].1);
                    writeln!(out,"let item=pop(&mut stack,{ty},s)?;let base=pop(&mut stack,Type::Record({id}),s)?;stack.push(value::RecordValue::set(base,{id},{index},item,s)?);").unwrap();
                    false
                }
                Kind::Call(name, params, result) => {
                    writeln!(out, "let a=args(&mut stack,{},s)?;", types(params)).unwrap();
                    if let Some((entry, recovering)) = stdlib::resolve(name) {
                        let index = stdlib::BUILTINS
                            .iter()
                            .position(|b| b.name == entry.name)
                            .expect("resolved builtin");
                        writeln!(
                            out,
                            "let v=recover!(builtin(ctx,{index},a,{},s,{recovering}));stack.push(v);",
                            ty(*result)
                        )
                        .unwrap();
                    } else {
                        writeln!(
                            out,
                            "let v=recover!(inf_f{}(ctx,a,s));stack.push(v);",
                            indices[name.as_str()]
                        )
                        .unwrap();
                    }
                    false
                }
                Kind::BeginCatch(target, binding) => {
                    writeln!(out, "handlers.push(({target},stack.len(),{binding}));").unwrap();
                    false
                }
                Kind::EndCatch => {
                    out.push_str("handlers.pop().expect(\"verified catch\");\n");
                    false
                }
                Kind::Jump(target) => {
                    writeln!(out, "block={target};").unwrap();
                    true
                }
                Kind::BranchFalse(target) => {
                    writeln!(out,"block=if pop(&mut stack,Type::Bool,s)?==Value::Bool(false){{{target}}}else{{{}}};",pc+1).unwrap();
                    true
                }
                Kind::Throw => {
                    out.push_str("let Value::String(message)=pop(&mut stack,Type::String,s)? else{unreachable!()};recover!(Err::<(),Diagnostic>(Diagnostic::domain(s,message.to_string())));unreachable!();\n");
                    true
                }
                Kind::Print(t) => {
                    writeln!(out, "ctx.print(pop(&mut stack,{},s)?,s)?;", ty(*t)).unwrap();
                    false
                }
                Kind::Drop(t) => {
                    writeln!(out, "pop(&mut stack,{},s)?;", ty(*t)).unwrap();
                    false
                }
                Kind::Return(t) => {
                    writeln!(out,"let v=pop(&mut stack,{},s)?;if !stack.is_empty()||v.ty()!={}{{return Err(Diagnostic::new(s,\"invalid IR return\"));}}return Ok(v);",ty(*t),ty(function.result)).unwrap();
                    true
                }
                Kind::Unreachable => {
                    out.push_str(
                        "return Err(Diagnostic::new(s,\"reached unreachable IR instruction\"));\n",
                    );
                    true
                }
            };
            out.push_str("}\n");
            if terminal {
                out.push_str("}\n");
            } else if leader.get(pc + 1) == Some(&true) {
                writeln!(out, "block={};\n}}", pc + 1).unwrap();
            }
        }
        out.push_str("_=>return Err(Diagnostic::new(entry_span,\"invalid native block\")),\n}}})();ctx.depth-=1;result\n}\n");
    }
    if let Some(config) = ui {
        emit_ui_main(&mut out, &m, &indices, config)?;
    } else {
        writeln!(out,"fn main(){{let mut ctx=Context{{remaining:200_000,work:stdlib::BuiltinBudget::new(),depth:0,output:String::new()}};match inf_f{}(&mut ctx,Vec::new(),Span{{line:1,column:1}}){{Ok(_)=>print!(\"{{}}\",ctx.output),Err(e)=>{{eprintln!(\"error: {{e}}\");std::process::exit(1);}}}}}}",indices["main"]).unwrap();
    }
    Ok(out)
}

/// Emit a real standalone Rust GUI program. The verified source functions
/// are directly called by the shared transactional model, not by the VM.
pub fn emit_ui(module: &Module, config: &str) -> Result<String> {
    emit_program(module, Some(config))
}

fn emit_ui_main(
    out: &mut String,
    m: &Module,
    indices: &HashMap<&str, usize>,
    config: &str,
) -> Result<()> {
    use crate::ui_config;
    let error = |message: String| Diagnostic::new(Span { line: 1, column: 1 }, message);
    let ui = ui_config::parse(config).map_err(error)?;
    let check = |name: &str, params: &[Type], result: Type| -> Result<()> {
        let f = m
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| error(format!("unknown UI export {name}")))?;
        if f.params != params || f.result != result {
            return Err(error(format!("invalid UI signature for {name}")));
        }
        Ok(())
    };
    check(&ui.view, &[ui.state.ty()], Type::String)?;
    for e in &ui.events {
        check(&e.handler, &[ui.state.ty(), e.input], ui.state.ty())?;
    }
    module(out, "ui_core", include_str!("ui_core.rs"));
    module(out, "ui_layout", include_str!("ui_layout.rs"));
    module(out, "ui_config", include_str!("ui_config.rs"));
    let theme = include_str!("../uilibs/native-theme.rs").replace(
        "include!(\"native-tokens.rs\");",
        include_str!("../uilibs/native-tokens.rs"),
    );
    module(out, "ui_theme", &theme);
    let mut widgets = include_str!("native_ui.rs").replace("\r\n", "\n");
    for (name, code) in [
        ("native_ui_win.rs", include_str!("native_ui_win.rs")),
        ("native_ui_gtk.rs", include_str!("native_ui_gtk.rs")),
        ("native_ui_mac.rs", include_str!("native_ui_mac.rs")),
    ] {
        widgets = widgets.replace(
            &format!("#[path = \"{name}\"]\nmod platform;"),
            &format!("mod platform {{\n{code}\n}}"),
        );
    }
    for (path, bytes) in [
        (
            "ui_assets/preview.gif",
            &include_bytes!("ui_assets/preview.gif")[..],
        ),
        (
            "../page/assets/media/test-tone.wav",
            &include_bytes!("../page/assets/media/test-tone.wav")[..],
        ),
    ] {
        widgets = widgets.replace(&format!("include_bytes!({path:?})"), &format!("&{bytes:?}"));
    }
    module(out, "native_ui", &widgets);
    writeln!(out, "fn ui_invoke(name: &str, actual: Vec<Value>) -> std::result::Result<Value, String> {{let mut ctx=Context{{remaining:200_000,work:stdlib::BuiltinBudget::new(),depth:0,output:String::new()}};let s=Span{{line:1,column:1}};match name {{").unwrap();
    let mut exports = std::collections::BTreeSet::from([ui.view.as_str()]);
    exports.extend(ui.events.iter().map(|e| e.handler.as_str()));
    for name in exports {
        let f = &m.functions[indices[name]];
        writeln!(out, "{name:?} if actual.len()=={} && actual.iter().zip({}).all(|(v,t)|v.ty()==*t) => inf_f{}(&mut ctx,actual,s).map_err(|e|e.to_string()),", f.params.len(), types(&f.params), indices[name]).unwrap();
    }
    out.push_str("_=>Err(\"invalid native UI invocation\".into()),}}\n");
    writeln!(out, "const UI_CONFIG: &str = {config:?};").unwrap();
    out.push_str(include_str!("native_ui_entry.rs.txt"));
    Ok(())
}

pub fn build_ui(module: &Module, config: &str, output: &Path) -> std::result::Result<(), String> {
    let rust = emit_ui(module, config).map_err(|e| e.to_string())?;
    build_rust(&rust, output)
}

pub fn compile_source(source: &str) -> Result<String> {
    emit(&crate::ir::compile(source)?)
}

struct TempBuild(PathBuf);
impl Drop for TempBuild {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn workspace(parent: &Path) -> std::result::Result<TempBuild, String> {
    for _ in 0..64 {
        let id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(".inf-build-{}-{id}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(TempBuild(path)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("create native build directory: {e}")),
        }
    }
    Err("cannot allocate native build directory".into())
}

/// Compile an original INFINITE program to a native executable for rustc's
/// host platform. Never executes the result; never overwrites an output file.
pub fn build(source: &str, output: &Path) -> std::result::Result<(), String> {
    let rust = compile_source(source).map_err(|e| e.to_string())?;
    build_rust(&rust, output)
}

pub fn build_module(module: &Module, output: &Path) -> std::result::Result<(), String> {
    let rust = emit(module).map_err(|e| e.to_string())?;
    build_rust(&rust, output)
}

/// Resolve and check the configured Rust compiler before invoking native compilation.
pub fn compiler() -> std::result::Result<std::ffi::OsString, String> {
    let compiler = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(&compiler)
        .arg("--version")
        .output()
        .map_err(|e| {
            format!("Rust compiler unavailable: {e}. Install Rust via rustup and run inf doctor.")
        })?;
    if !output.status.success() || !output.stdout.starts_with(b"rustc ") {
        return Err(
            "Rust compiler unavailable or invalid; install Rust via rustup and run inf doctor"
                .into(),
        );
    }
    Ok(compiler)
}

/// Run the real Rust type and borrow checker on emitted source without linking
/// or publishing an executable. The INFINITE language itself has no references.
pub fn check_rust(rust: &str) -> std::result::Result<(), String> {
    let compiler = compiler()?;
    let temp = workspace(&std::env::temp_dir())?;
    let input = temp.0.join("program.rs");
    fs::write(&input, rust).map_err(|e| format!("write generated Rust: {e}"))?;
    let result = Command::new(compiler)
        .args([
            "--edition=2021",
            "--crate-name",
            "infinite_native",
            "--emit=metadata",
            "--color",
            "never",
        ])
        .arg(&input)
        .arg("-o")
        .arg(temp.0.join("program.rmeta"))
        .output()
        .map_err(|e| format!("start Rust checker: {e}"))?;
    if !result.status.success() {
        return Err(format!(
            "Rust check failed: {}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    Ok(())
}

fn build_rust(rust: &str, output: &Path) -> std::result::Result<(), String> {
    if output.file_name().is_none() {
        return Err("native output must be a file path".into());
    }
    if fs::symlink_metadata(output).is_ok() {
        return Err("native output already exists".into());
    }
    let compiler = compiler()?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let temp = workspace(parent)?;
    let input = temp.0.join("program.rs");
    let executable = temp.0.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    fs::write(&input, rust).map_err(|e| format!("write generated Rust: {e}"))?;
    let mut command = Command::new(compiler);
    command
        .args([
            "--edition=2021",
            "--crate-name",
            "infinite_native",
            "--color",
            "never",
            "-C",
            "opt-level=2",
            "-C",
            "overflow-checks=yes",
        ])
        .arg(&input)
        .arg("-o")
        .arg(&executable);
    let result = crate::build_watch::run(&mut command, &temp.0)?;
    if !result.status.success() {
        let message = String::from_utf8_lossy(&result.stderr);
        return Err(format!("rustc native build failed: {message}"));
    }
    // Publishing with a hard link is atomic and refuses even a concurrently
    // created destination or symlink. The temporary directory is on the same filesystem.
    fs::hard_link(&executable, output).map_err(|e| format!("publish native executable: {e}"))?;
    Ok(())
}
