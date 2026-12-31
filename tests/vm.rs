use infinite::{run, run_ir};

fn equivalent(source: &str) {
    assert_eq!(run(source).unwrap(), run_ir(source).unwrap(), "{source}");
}

#[test]
fn example_programs() {
    equivalent(include_str!("../examples/science.infy"));
    equivalent("fn main(){print(\"Hello, INFINITE\");print(42);}");
}

#[test]
fn calls_and_recursion() {
    equivalent("fn fib(n:int)->int{if n<2{return n;}else{return fib(n-1)+fib(n-2);}}fn main(){print(fib(12));}");
    equivalent("fn one()->int{return 1;}fn add(x:int,y:int)->int{return x+y;}fn main(){print(add(one(),add(2,3)));}");
}

#[test]
fn loops_and_short_circuit() {
    equivalent("fn main(){let mut x=0;let mut y=0;while x<20{let z=x*x;y=y+z;x=x+1;}print(y);print(false&&(1/0==1));print(true||(1/0==1));}");
}

#[test]
fn lexical_scopes_and_unit() {
    equivalent(
        "fn f(){print(7);return;}fn main(){let x=1;if true{let x=2;print(x);f();}print(x);}",
    );
}

#[test]
fn vectors_strings_and_nested_calls() {
    equivalent("fn main(){let x=[1.0,2.0,3.0];print(list.dot(x,x));print(text.upper(\"salom\")+\"!\");print(stats.mean(x));print(math.sqrt(16.0));}");
}

#[test]
fn errors_agree_on_semantics_and_span() {
    for expr in [
        "1/0",
        "9223372036854775807+1",
        "math.sqrt(-1.0)",
        "list.get([],0)",
        "stats.mean([])",
        "int.factorial(21)",
    ] {
        let source = format!("fn main(){{print({expr});}}");
        let a = run(&source).unwrap_err();
        let b = run_ir(&source).unwrap_err();
        assert_eq!(a.span, b.span, "{expr}");
        assert_eq!(a.message, b.message, "{expr}");
    }
}

#[test]
fn resource_limits() {
    assert!(run_ir("fn main(){while true{}}")
        .unwrap_err()
        .message
        .contains("step limit"));
    assert!(run_ir("fn f(){f();}fn main(){f();}")
        .unwrap_err()
        .message
        .contains("depth limit"));
}

#[test]
fn vm_rejects_malformed_ir() {
    let mut module = infinite::ir::compile("fn main(){print(1);}").unwrap();
    module.functions[0].code[0].kind = infinite::ir::Kind::Jump(usize::MAX);
    assert!(infinite::vm::execute(&module).is_err());
}

#[test]
fn vm_cli() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_inf"))
        .args(["run-ir", "examples/science.infy"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        run(include_str!("../examples/science.infy")).unwrap()
    );
}

#[test]
fn generated_integer_programs() {
    for i in 1..=80 {
        let source = format!(
            "fn main(){{let mut a={i};let mut b=1;while a>0{{b=(b+a*7)%12345;a=a-1;}}print(b);}}"
        );
        equivalent(&source);
    }
}
