use infinite::{check, run};

#[test]
fn hello() {
    assert_eq!(run("fn main(){print(\"Hello!\");}").unwrap(), "Hello!\n");
}
#[test]
fn precedence() {
    assert_eq!(run("fn main(){let x=2+3*4;print(x);}").unwrap(), "14\n");
}
#[test]
fn parentheses() {
    assert_eq!(run("fn main(){print((2+3)*4);}").unwrap(), "20\n");
}
#[test]
fn booleans() {
    assert_eq!(
        run("fn main(){print(true);print(false);}").unwrap(),
        "true\nfalse\n"
    );
}
#[test]
fn strings() {
    assert_eq!(
        run("fn main(){print(\"hello\"+\" world\");}").unwrap(),
        "hello world\n"
    );
}
#[test]
fn comments() {
    assert_eq!(run("// hi\nfn main(){print(42);}").unwrap(), "42\n");
}
#[test]
fn unknown_variable() {
    assert!(check("fn main(){print(x);}").is_err());
}
#[test]
fn duplicates() {
    assert!(check("fn main(){let x=1;let x=2;}").is_err());
}
#[test]
fn runtime_errors_do_not_execute_during_check() {
    for expr in [
        "1/0",
        "9223372036854775807+1",
        "math.sqrt(-1.0)",
        "int.factorial(21)",
        "math.log(1.0, 1.0)",
        "list.get([], 0)",
        "stats.mean([])",
        "list.dot([1.0], [])",
        "stats.quantile([1.0], 1.1)",
        "int.pow(2, 64)",
        "convert.int(9.223372036854776e18)",
        "math.clamp(2.0, 4.0, 1.0)",
        "text.repeat(\"x\", 1048577)",
        "list.range(0.0, 5000.0, 1.0)",
        "stats.sample_variance([1.0])",
        "stats.correlation([1.0, 1.0], [2.0, 3.0])",
        "finance.payment(1.0, 0.1, 1.5)",
        "text.slice(\"x\", 0, 5)",
        "text.replace(\"aaa\", \"\", \"b\")",
    ] {
        let source = format!("fn main(){{print({expr});}}");
        assert!(check(&source).is_ok(), "{expr}");
        assert!(run(&source).is_err(), "{expr}");
    }
}
#[test]
fn malformed_program() {
    for src in [
        "fn main(){print(2)}",
        "fn main(){print(\"wrong);}",
        "fn main(){} fn main(){}",
        "fn test(){}",
        "fn main(x: int){}",
        "fn main()->int{return 0;}",
        "fn main(){print(1e);}",
        "fn main(){print(1e999);}",
    ] {
        assert!(check(src).is_err(), "{src}");
    }
}
#[test]
fn static_types_and_scopes() {
    for src in [
        "fn main(){let x: bool=1;}",
        "fn main(){let x=1; x=2;}",
        "fn main(){let mut x=1;x=true;}",
        "fn main(){if 1 {print(1);}}",
        "fn main(){print(1+2.0);}",
        "fn main(){print(math.sqrt(1));}",
        "fn main(){print(math.sqrt(1.0,2.0));}",
        "fn main(){print([1]);}",
        "fn main(){if true {let x=1;} print(x);}",
        "fn f()->int{if true{return 1;}} fn main(){}",
        "fn f(x:int,x:int){} fn main(){}",
        "fn f()->int{return true;} fn main(){}",
        "fn f(x:int){} fn main(){f(true);}",
        "fn main(){print(nonexistent(1));}",
    ] {
        assert!(check(src).is_err(), "{src}");
    }
}
#[test]
fn recursive_functions_and_conditionals() {
    let src = "fn fact(n:int)->int {if n<=1{return 1;}else{return n*fact(n-1);}} fn main(){print(fact(10));}";
    assert_eq!(run(src).unwrap(), "3628800\n");
}
#[test]
fn loop_mutation_and_scope_shadowing() {
    let src = "fn main(){let mut x:int=0;while x<5 {let y=x; x=y+1;} if true {let x=99; print(x);} print(x);}";
    assert_eq!(run(src).unwrap(), "99\n5\n");
}
#[test]
fn logical_short_circuit() {
    let src = "fn main(){print(false && (1/0==0)); print(true || (1/0==0)); print(!false);}";
    assert_eq!(run(src).unwrap(), "false\ntrue\ntrue\n");
}
#[test]
fn lexical_float_and_type_annotation() {
    let src = "fn main(){let x:float=1.2e2;print(x/3.0);print(-2.5);print(7%3);}";
    assert_eq!(run(src).unwrap(), "40\n-2.5\n1\n");
}
#[test]
fn execution_limits() {
    assert!(run("fn main(){while true{}}")
        .unwrap_err()
        .message
        .contains("step limit"));
    assert!(run("fn f(){f();}fn main(){f();}")
        .unwrap_err()
        .message
        .contains("depth limit"));
    let src = format!(
        "fn main(){{print({}1{});}}",
        "(".repeat(100),
        ")".repeat(100)
    );
    assert!(check(&src).unwrap_err().message.contains("nesting limit"));
}
#[test]
fn diagnostic_position() {
    let err = check("fn main() {\n  print(missing);\n}").unwrap_err();
    assert_eq!((err.span.line, err.span.column), (2, 9));
}
#[test]
fn forward_calls() {
    assert_eq!(
        run("fn main(){print(f(6));}fn f(x:int)->int{return x*7;}").unwrap(),
        "42\n"
    );
}
#[test]
fn stable_numeric_edges() {
    assert_eq!(run("fn main(){print(list.sum([1e16,1.0,-1e16]));print(int.is_prime(2305843009213693951));print(int.is_prime(341550071728321));print(int.fibonacci(92));}").unwrap(), "1\ntrue\nfalse\n7540113804746346429\n");
}
#[test]
fn cli_check_run_and_catalog() {
    let binary = env!("CARGO_BIN_EXE_inf");
    let output = std::process::Command::new(binary)
        .args(["run", "examples/hello.infy"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Hello, INFINITE\n42\n"
    );
    let output = std::process::Command::new(binary)
        .args(["check", "examples/hello.infy"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let output = std::process::Command::new(binary)
        .arg("builtins")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("stats.mean(floats) -> float"));
}
