use infinite::{check, ir, run, run_ir, run_optimized};

fn agree(src: &str, expected: &str) {
    assert_eq!(run(src).unwrap(), expected);
    assert_eq!(run_ir(src).unwrap(), expected);
    assert_eq!(run_optimized(src).unwrap(), expected);
}
fn reject(src: &str) {
    let err = check(src).unwrap_err();
    assert!(
        err.message.contains("move") || err.message.contains("available"),
        "{err}"
    );
    assert!(ir::compile(src).is_err());
}
#[test]
fn explicit_moves_and_reinitialize() {
    agree(
        "fn main(){let mut x=\"one\";let y=move x;print(y);x=\"two\";print(x);}",
        "one\ntwo\n",
    );
}
#[test]
fn moved_name_rejected() {
    reject("fn main(){let a=\"hello\";let b=move a;print(a);}");
    reject("fn main(){let a=1;move a;move a;}");
}
#[test]
fn move_into_call_and_return() {
    agree(
        "fn pass(x:string)->string{return move x;}fn main(){let x=\"hello\";print(pass(move x));}",
        "hello\n",
    );
}
#[test]
fn branch_join_conservative() {
    reject("fn main(){let x=\"x\";if true {move x;} print(x);}");
    agree(
        "fn main(){let mut x=1;if true{move x;x=2;}else{x=3;}print(x);}",
        "2\n",
    );
}
#[test]
fn returning_branch_does_not_poison_other_path() {
    agree("fn f(ok:bool)->string{let x=\"hi\";if ok{return move x;}return x;}fn main(){print(f(false));print(f(true));}", "hi\nhi\n");
}
#[test]
fn loop_backedge_rejects_consumed_value() {
    reject("fn main(){let x=1;while true{move x;}}");
    reject("fn main(){let x=true;while move x{print(1);}}");
}
#[test]
fn loop_reinitialize_and_iteration_local() {
    agree("fn main(){let mut a=1;let mut n=0;while n<3{let b=move a;print(b);a=b+1;n=n+1;let c=5;move c;}print(a);}", "1\n2\n3\n4\n");
}
#[test]
fn short_circuit_maybe_move() {
    reject("fn main(){let b=true;print(false&&(move b));print(b);}");
    agree(
        "fn main(){let mut b=true;print(false&&(move b));b=false;print(b);}",
        "false\nfalse\n",
    );
}
#[test]
fn shadowed_moved_binding_does_not_read_outer() {
    reject("fn main(){let x=1;if true{let x=2;move x;print(x);}}");
    agree(
        "fn main(){let x=1;if true{let x=2;print(move x);}print(x);}",
        "2\n1\n",
    );
}
#[test]
fn ordinary_read_preserves_compatibility() {
    agree(
        "fn main(){let x=[1.0,2.0];let y=x;print(x);print(move y);}",
        "[1, 2]\n[1, 2]\n",
    );
}
#[test]
fn verifier_rejects_take_then_load() {
    let mut m = ir::compile("fn main(){let a=1;print(move a);}").unwrap();
    let f = &mut m.functions[0];
    let index = f
        .code
        .iter()
        .position(|i| matches!(i.kind, ir::Kind::Take(_)))
        .unwrap();
    let span = f.code[index].span;
    f.code.insert(
        index + 1,
        ir::Instruction {
            span,
            kind: ir::Kind::Load(0),
        },
    );
    assert!(m.verify().is_err());
}
#[test]
fn native_emitter_takes_local() {
    let code = infinite::native::compile_source("fn main(){let x=\"a\";print(move x);}").unwrap();
    assert!(code.contains("locals[0].take()"));
}
