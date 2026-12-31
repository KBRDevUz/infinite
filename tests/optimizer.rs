use infinite::{ir, optimizer, run, run_ir, run_optimized};

fn equivalent(source: &str) {
    let original = run(source).unwrap();
    assert_eq!(original, run_ir(source).unwrap());
    assert_eq!(original, run_optimized(source).unwrap());
}

#[test]
fn folds_arithmetic_and_removes_dead_branches() {
    let source =
        "fn main(){print((2+3)*4);if false{print(1/0);}else{print(9);}while false{print(7);}}";
    let module = ir::compile(source).unwrap();
    let (optimized, stats) = optimizer::optimize(&module).unwrap();
    optimized.verify().unwrap();
    assert!(stats.instructions_after < stats.instructions_before);
    assert!(stats.constants_folded >= 2);
    assert!(stats.branches_simplified >= 2);
    assert!(stats.unreachable_removed > 0);
    assert_eq!(infinite::vm::execute(&optimized).unwrap(), "20\n9\n");
    equivalent(source);
}

#[test]
fn preserves_runtime_errors_and_original_source_span() {
    for expr in [
        "1/0",
        "9223372036854775807+1",
        "1.0/0.0",
        "-(-9223372036854775807-1)",
        "math.sqrt(-1.0)",
    ] {
        let source = format!("fn main(){{print(123);print({expr});}}");
        let a = run_ir(&source).unwrap_err();
        let b = run_optimized(&source).unwrap_err();
        assert_eq!(a.span, b.span, "{expr}");
        assert_eq!(a.message, b.message, "{expr}");
    }
}

#[test]
fn preserves_evaluation_order_and_short_circuit() {
    equivalent("fn f(x:int)->int{print(x);return x;}fn main(){print(f(1)+f(2));print(false&&(1/0==0));print(true||(f(3)==3));}");
}

#[test]
fn retains_calls_and_mutation() {
    equivalent("fn f(n:int)->int{if n<2{return n;}else{return f(n-1)+f(n-2);}}fn main(){let mut i=0;while i<12{print(f(i));i=i+1;}}");
}

#[test]
fn preserves_negative_zero_and_non_reassociation() {
    equivalent("fn main(){print(-0.0);print(-(0.0));print((10000000000000000.0 + 1.0)-10000000000000000.0);print(10000000000000000.0+(1.0-10000000000000000.0));}");
}

#[test]
fn preserves_cfg_join_and_shadowing() {
    equivalent("fn f(x:bool)->int{let mut a=2;if x{a=4;let b=5;print(b);}else{a=7;}return a;}fn main(){print(f(true));print(f(false));if true{let a=9;print(a);}}");
}

#[test]
fn rejects_invalid_input_and_handles_unreachable_malformed_code() {
    let mut m = ir::compile("fn main(){print(1);}").unwrap();
    m.functions[0].code[0].kind = ir::Kind::Jump(usize::MAX);
    assert!(optimizer::optimize(&m).is_err());
    let mut bad = ir::compile("fn main(){print(1.0);}").unwrap();
    bad.functions[0].code[0].kind = ir::Kind::Push(infinite::value::Value::Float(f64::NAN));
    assert!(optimizer::optimize(&bad).is_err());
    let mut m = ir::compile("fn main(){return;print(1);}").unwrap();
    let last = m.functions[0].code.last_mut().unwrap();
    last.kind = ir::Kind::Jump(usize::MAX);
    let (m, _) = optimizer::optimize(&m).unwrap();
    assert_eq!(infinite::vm::execute(&m).unwrap(), "");
}

#[test]
fn bounded_infinite_loop_remains_infinite() {
    assert!(run_optimized("fn main(){while true{}}")
        .unwrap_err()
        .message
        .contains("step limit"));
}

#[test]
fn generated_programs_agree() {
    for n in 1..=100 {
        let source = format!("fn main(){{let mut x={n};let mut total=0;while x>0{{if (2+3)==5{{total=total+x*(3+4);}}else{{total=999;}}x=x-1;}}print(total);}}");
        equivalent(&source);
    }
}

#[test]
fn optimizer_is_idempotent_on_examples() {
    for source in [
        include_str!("../examples/science.infy"),
        include_str!("../examples/precision.infy"),
    ] {
        let (first, _) = optimizer::optimize(&ir::compile(source).unwrap()).unwrap();
        let (second, _) = optimizer::optimize(&first).unwrap();
        assert_eq!(first.dump(), second.dump());
        equivalent(source);
    }
}

#[test]
fn optimizer_cli_commands() {
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_inf"))
        .args(["run-opt", "examples/precision.infy"])
        .output()
        .unwrap();
    assert!(run.status.success());
    assert_eq!(
        String::from_utf8(run.stdout).unwrap(),
        run_ir(include_str!("../examples/precision.infy")).unwrap()
    );
    let ir = std::process::Command::new(env!("CARGO_BIN_EXE_inf"))
        .args(["ir-opt", "examples/precision.infy"])
        .output()
        .unwrap();
    assert!(ir.status.success());
    assert!(String::from_utf8(ir.stdout).unwrap().contains("fn main"));
}
