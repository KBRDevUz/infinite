use infinite::{
    ast::Type,
    ir::{compile, Kind},
    value::Value,
};

#[test]
fn lower_scientific_example() {
    let module = compile(include_str!("../examples/science.infy")).unwrap();
    let main = module.functions.iter().find(|f| f.name == "main").unwrap();
    assert!(main
        .code
        .iter()
        .any(|i| matches!(&i.kind, Kind::Call(name, _, Type::Float) if name == "stats.mean")));
    assert!(main
        .code
        .iter()
        .any(|i| matches!(&i.kind, Kind::BranchFalse(_))));
    assert!(main.code.iter().any(|i| matches!(&i.kind, Kind::Jump(_))));
    module.verify().unwrap();
    assert_eq!(
        module.dump(),
        compile(include_str!("../examples/science.infy"))
            .unwrap()
            .dump()
    );
}

#[test]
fn short_circuit_lowering() {
    let ir = compile("fn main(){print(false && (1/0==0));print(true || false);}").unwrap();
    let code = &ir.functions[0].code;
    assert_eq!(
        code.iter()
            .filter(|i| matches!(i.kind, Kind::BranchFalse(_)))
            .count(),
        2
    );
    ir.verify().unwrap();
}

#[test]
fn typed_returns_and_scope_slots() {
    let ir = compile(
        "fn f(x:int)->int{if x>0{let x=2;return x;}else{return x;}} fn main(){print(f(1));}",
    )
    .unwrap();
    assert_eq!(ir.functions[0].locals, vec![Type::Int, Type::Int]);
    ir.verify().unwrap();
}

#[test]
fn reject_bad_target() {
    let mut ir = compile("fn main(){if true{print(1);}}").unwrap();
    let code = &mut ir.functions[0].code;
    let branch = code
        .iter_mut()
        .find(|i| matches!(i.kind, Kind::BranchFalse(_)))
        .unwrap();
    branch.kind = Kind::BranchFalse(usize::MAX);
    assert!(ir.verify().is_err());
}

#[test]
fn reject_bad_stack_type() {
    let mut ir = compile("fn main(){print(1);}").unwrap();
    ir.functions[0].code[0].kind = Kind::Push(Value::Bool(true));
    assert!(ir.verify().is_err());
}

#[test]
fn reject_uninitialized_load() {
    let mut ir = compile("fn main(){let x=1;print(x);}").unwrap();
    ir.functions[0].code[0].kind = Kind::Load(0);
    assert!(ir.verify().is_err());
}

#[test]
fn reject_bad_source_before_lowering() {
    assert!(compile("fn main(){print(math.sqrt(1));}").is_err());
}
