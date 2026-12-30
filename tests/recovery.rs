use infinite::{check, run, run_ir, run_optimized};

fn engines(source: &str, expected: &str) {
    for result in [run(source), run_ir(source), run_optimized(source)] {
        assert_eq!(result.unwrap(), expected);
    }
}

#[test]
fn catches_operators_functions_and_arrays_with_lazy_fallback() {
    engines(
        r#"
        fn divide(n: int) -> int { print(n); return 10 / n; }
        fn fallback() -> int { print("fallback"); return 7; }
        fn main() {
            print(try { divide(2) } catch { fallback() });
            print(100 + try { divide(0) } catch(e) { if_error(e) });
            let a = array.new::<int>(8);
            print(try { a[5] } catch { 42 });
            print(try { math.sqrt(-1.0) } catch { 2.5 });
        }
        fn if_error(e: string) -> int { print(e); return 9; }
        "#,
        "2\n5\n0\ndivision by zero\n109\n42\n2.5\n",
    );
}

#[test]
fn nested_handlers_and_fallback_failures() {
    engines(
        "fn main(){print(try{1+try{1/0}catch{2/0}}catch{11});print(try{1+try{1/0}catch{2}}catch{11});}",
        "11\n3\n",
    );
    for outcome in [
        run("fn main(){print(try{1/0}catch{2/0});}"),
        run_ir("fn main(){print(try{1/0}catch{2/0});}"),
        run_optimized("fn main(){print(try{1/0}catch{2/0});}"),
    ] {
        assert!(outcome.is_err());
    }
}

#[test]
fn error_binding_scope_and_move_rules() {
    assert!(check("fn main(){let x=try{1}catch{false};}").is_err());
    assert!(check("fn main(){let x=try{1}catch(err){2};print(err);}").is_err());
    assert!(check("fn main(){let x=1;print(try{move x}catch{2});}").is_err());
    assert!(check("fn main(){let x=1;print(try{1}catch{move x});print(x);}").is_err());
    engines(
        "fn main(){let x=3;print(try{1/0}catch(x){text.len(x)});print(x);}",
        "16\n3\n",
    );
}

#[test]
fn quotas_remain_fatal_and_do_not_run_fallback() {
    let source = "fn spin()->int{while true{} return 1;} fn main(){print(try{spin()}catch{42});}";
    for result in [run(source), run_ir(source), run_optimized(source)] {
        assert!(result.unwrap_err().message.contains("step limit"));
    }
    let source = "fn recurse()->int{return recurse();} fn main(){print(try{recurse()}catch{42});}";
    for result in [run(source), run_ir(source), run_optimized(source)] {
        assert!(result.unwrap_err().message.contains("call depth"));
    }
    let source = "fn heavy()->int{let mut n=0;while n<70{parallel.matrix_mul(matrix.identity(1),matrix.identity(1),1);n=n+1;}return 1;} fn main(){print(try{heavy()}catch{42});}";
    for result in [run(source), run_ir(source), run_optimized(source)] {
        assert!(result.unwrap_err().message.contains("work budget"));
    }
}

#[test]
fn user_throw_has_typed_message_and_terminates_function() {
    engines("fn fail()->int{throw{\"custom error\"};} fn main(){print(try{fail()}catch(err){text.len(err)});}", "12\n");
    assert!(check("fn main(){throw{123};}").is_err());
    assert!(
        run_ir("fn main(){throw{\"unhandled\"};}")
            .unwrap_err()
            .recoverable
    );
}

#[test]
fn verifier_rejects_invalid_handler_target_and_move() {
    use infinite::ir::{compile, Kind};
    let mut module = compile("fn main(){let x=1;print(try{x}catch{2});}").unwrap();
    let handler = module.functions[0]
        .code
        .iter_mut()
        .find(|i| matches!(i.kind, Kind::BeginCatch(..)))
        .unwrap();
    handler.kind = Kind::BeginCatch(usize::MAX, false);
    assert!(module.verify().is_err());
    let mut module = compile("fn main(){let x=1;print(try{x}catch{2});}").unwrap();
    let load = module.functions[0]
        .code
        .iter_mut()
        .find(|i| matches!(i.kind, Kind::Load(0)))
        .unwrap();
    load.kind = Kind::Take(0);
    assert!(module.verify().is_err());
}
