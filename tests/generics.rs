use infinite::{check, ir, run, run_ir, run_optimized};

fn agree(source: &str, expected: &str) {
    check(source).unwrap();
    assert_eq!(run(source).unwrap(), expected);
    assert_eq!(run_ir(source).unwrap(), expected);
    assert_eq!(run_optimized(source).unwrap(), expected);
}
fn reject(source: &str, message: &str) {
    let error = check(source).unwrap_err();
    assert!(error.message.contains(message), "{error}");
    assert!(ir::compile(source).is_err());
}
#[test]
fn generic_identity_for_multiple_types() {
    agree("fn id<T>(x:T)->T{return move x;} fn main(){print(id::<int>(42));print(id::<string>(\"salom\"));print(id::<bool>(true));}", "42\nsalom\ntrue\n");
}
#[test]
fn generic_two_parameters_and_forwarding() {
    agree("fn first<A,B>(a:A,b:B)->A{return a;} fn wrap<T>(x:T)->T{return first::<T,int>(x,1);} fn main(){print(wrap::<string>(\"ok\"));}", "ok\n");
}
#[test]
fn generic_operator_checked_per_specialization() {
    agree("fn add<T>(x:T,y:T)->T{return x+y;} fn main(){print(add::<int>(2,3));print(add::<string>(\"a\",\"b\"));}", "5\nab\n");
    reject(
        "fn add<T>(x:T,y:T)->T{return x+y;} fn main(){print(add::<bool>(true,false));}",
        "unsupported operand",
    );
}
#[test]
fn generic_recursion_and_deduplication() {
    let source="fn repeat<T>(x:T,n:int)->T{if n==0{return x;}return repeat::<T>(x,n-1);} fn main(){print(repeat::<int>(3,4));print(repeat::<int>(7,1));}";
    agree(source, "3\n7\n");
    let module = ir::compile(source).unwrap();
    assert_eq!(module.functions.len(), 2);
    assert_eq!(module.dump(), ir::compile(source).unwrap().dump());
}
#[test]
fn array_new_empty_and_types() {
    agree("fn main(){let a:array<int>=array.new::<int>(1,2,3);let b=array.new::<string>();print(a);print(b);print(array.new::<bool>(true,false));}", "[1, 2, 3]\n[]\n[true, false]\n");
}
#[test]
fn array_immutable_updates_and_move() {
    agree("fn main(){let a=array.new::<int>(1,2);let b=array.push::<int>(a,3);print(a);let c=array.set::<int>(move b,0,9);print(c);print(array.pop::<int>(c));}", "[1, 2]\n[9, 2, 3]\n[9, 2]\n");
    reject(
        "fn main(){let a=array.new::<int>(1);let b=move a;print(a);}",
        "use after move",
    );
}
#[test]
fn generic_array_parameter_and_result() {
    agree("fn head<T>(a:array<T>)->T{return array.first::<T>(a);} fn box<T>(x:T)->array<T>{return array.new::<T>(x);} fn main(){print(head::<string>(box::<string>(\"hi\")));}", "hi\n");
}
#[test]
fn generic_identity_accepts_array_type() {
    agree(
        "fn id<T>(x:T)->T{return x;} fn main(){print(id::<array<int>>(array.new::<int>(3,4)));}",
        "[3, 4]\n",
    );
}
#[test]
fn array_len_empty_get() {
    agree("fn main(){let a=array.new::<int>(1,2,3);print(array.len::<int>(a));print(array.is_empty::<int>(a));print(array.get::<int>(a,1));print(array.is_empty::<int>(array.new::<int>()));}", "3\nfalse\n2\ntrue\n");
}
#[test]
fn array_insert_remove_slice() {
    agree("fn main(){let a=array.new::<int>(1,3);let b=array.insert::<int>(a,1,2);print(b);print(array.remove::<int>(b,0));print(array.slice::<int>(b,1,3));}", "[1, 2, 3]\n[2, 3]\n[2, 3]\n");
}
#[test]
fn array_concat_reverse_swap() {
    agree("fn main(){let a=array.new::<int>(1,2);let b=array.concat::<int>(a,array.new::<int>(3,4));print(b);print(array.reverse::<int>(b));print(array.swap::<int>(b,0,3));}", "[1, 2, 3, 4]\n[4, 3, 2, 1]\n[4, 2, 3, 1]\n");
}
#[test]
fn array_contains_index_count() {
    agree("fn main(){let a=array.new::<string>(\"a\",\"b\",\"a\");print(array.contains::<string>(a,\"a\"));print(array.index_of::<string>(a,\"b\"));print(array.index_of::<string>(a,\"q\"));print(array.count::<string>(a,\"a\"));}", "true\n1\n-1\n2\n");
}
#[test]
fn array_repeat_first_last_clear_dedup() {
    agree("fn main(){let a=array.repeat::<int>(5,3);print(a);print(array.first::<int>(a));print(array.last::<int>(a));print(array.clear::<int>(a));print(array.dedup::<int>(array.new::<int>(1,1,2,1)));}", "[5, 5, 5]\n5\n5\n[]\n[1, 2, 1]\n");
}
#[test]
fn array_bigint_and_float_vectors() {
    agree("fn main(){let a=array.new::<bigint>(bigint.parse(\"12345678901234567890\"));print(array.first::<bigint>(a));let b=array.new::<floats>([1.0,2.0],[]);print(array.last::<floats>(b));}", "12345678901234567890\n[]\n");
}
#[test]
fn array_equality_and_short_circuit() {
    agree("fn main(){let a=array.new::<int>(1,2);print(a==array.new::<int>(1,2));print(a!=array.new::<int>(1));print(false&&(array.get::<int>(a,9)==1));}", "true\ntrue\nfalse\n");
}
#[test]
fn type_and_arity_rejections() {
    for (source, msg) in [
        ("fn main(){print(array.new::<int>(1.0));}", "expected int"),
        (
            "fn main(){print(array.get::<float>(array.new::<int>(1),0));}",
            "expected array<float>",
        ),
        (
            "fn main(){print(array.get::<int>(array.new::<int>()));}",
            "arguments",
        ),
        (
            "fn main(){let x:array<unit>=array.new::<unit>();}",
            "array element",
        ),
        (
            "fn main(){print(array.new::<array<int>>());}",
            "array element",
        ),
        ("fn main(){print(array.new(1));}", "explicit type"),
        (
            "fn id<T>(x:T)->T{return x;}fn main(){print(id(1));}",
            "explicit type",
        ),
        (
            "fn id<T>(x:T)->T{return x;}fn main(){print(id::<int,bool>(1));}",
            "type arguments",
        ),
        ("fn main(){print(math.sqrt::<float>(2.0));}", "not generic"),
        ("fn main<T>(){}", "main"),
        ("fn f<T,T>(){}fn main(){}", "duplicate type parameter"),
        ("fn f<int>(){}fn main(){}", "type parameter"),
        (
            "fn id<T>(x:T)->T{return x;}fn main(){print(id::<unit>(1));}",
            "unit",
        ),
    ] {
        reject(source, msg);
    }
}
#[test]
fn runtime_domain_errors_across_engines() {
    for expr in [
        "array.get::<int>(array.new::<int>(),0)",
        "array.get::<int>(array.new::<int>(1),-1)",
        "array.set::<int>(array.new::<int>(1),1,3)",
        "array.insert::<int>(array.new::<int>(1),2,3)",
        "array.remove::<int>(array.new::<int>(1),1)",
        "array.slice::<int>(array.new::<int>(1),1,0)",
        "array.slice::<int>(array.new::<int>(1),0,2)",
        "array.pop::<int>(array.new::<int>())",
        "array.first::<int>(array.new::<int>())",
        "array.last::<int>(array.new::<int>())",
        "array.repeat::<int>(1,-1)",
        "array.repeat::<int>(1,4097)",
        "array.concat::<int>(array.repeat::<int>(1,4096),array.new::<int>(2))",
        "array.swap::<int>(array.new::<int>(1),0,1)",
    ] {
        let src = format!("fn main(){{print({expr});}}");
        check(&src).unwrap();
        let err = run(&src).unwrap_err();
        assert_eq!(err.message, run_ir(&src).unwrap_err().message, "{expr}");
        assert_eq!(
            err.message,
            run_optimized(&src).unwrap_err().message,
            "{expr}"
        );
    }
}
#[test]
fn bounded_specialization_and_array_payload() {
    let mut source = String::from("fn f<T>(x:T)->T{return x;}fn main(){");
    // More than 128 unique specializations across independent generic functions.
    for i in 0..129 {
        source.push_str(&format!("print(g{i}::<int>(1));"));
    }
    source.push('}');
    for i in 0..129 {
        source.push_str(&format!("fn g{i}<T>(x:T)->T{{return x;}}"));
    }
    reject(&source, "specialization limit");
    let program = "fn main(){print(array.repeat::<string>(text.repeat(\"x\",100000),50));}";
    assert!(run(program).unwrap_err().message.contains("payload limit"));
}
#[test]
fn forged_ir_array_arity_and_type_rejected() {
    use infinite::ast::{ArrayOp, Scalar, Type};
    let mut m = ir::compile("fn main(){print(array.new::<int>(1));}").unwrap();
    let instr = m.functions[0]
        .code
        .iter_mut()
        .find(|i| matches!(i.kind, ir::Kind::Array(..)))
        .unwrap();
    instr.kind = ir::Kind::Array(ArrayOp::New, Scalar::String, 1);
    assert!(m.verify().is_err());
    let mut m = ir::compile("fn main(){print(array.new::<int>(1));}").unwrap();
    let instr = m.functions[0]
        .code
        .iter_mut()
        .find(|i| matches!(i.kind, ir::Kind::Array(..)))
        .unwrap();
    instr.kind = ir::Kind::Array(ArrayOp::New, Scalar::Int, usize::MAX);
    assert!(m.verify().is_err());
    let mut m = ir::compile("fn main(){let x=1;print(x);}").unwrap();
    m.functions[0].locals[0] = Type::Parameter(0);
    assert!(m.verify().is_err());
}

#[test]
fn array_output_limit_without_unbounded_formatting() {
    let source = "fn main(){print(array.repeat::<string>(text.repeat(\"x\",100000),11));}";
    let err = run(source).unwrap_err();
    assert!(err.message.contains("output limit"));
    assert_eq!(err.message, run_ir(source).unwrap_err().message);
    assert_eq!(err.message, run_optimized(source).unwrap_err().message);
}
#[test]
fn array_maximum_length_and_mutable_reinit() {
    agree("fn main(){let mut a=array.repeat::<int>(7,4096);print(array.len::<int>(a));let b=move a;a=array.clear::<int>(b);print(array.is_empty::<int>(a));}", "4096\ntrue\n");
}
#[test]
fn generic_unused_template_is_not_specialized() {
    // Body operators are checked on concrete instantiation, not universally.
    agree(
        "fn add<T>(a:T,b:T)->T{return a+b;}fn main(){print(1);}",
        "1\n",
    );
    reject(
        "fn bad<T>(a:T)->T{return 1;}fn main(){print(bad::<string>(\"x\"));}",
        "expected string",
    );
}
#[test]
fn generic_catalog_lists_all_array_intrinsics() {
    let catalog = infinite::stdlib::catalog();
    for op in infinite::ast::ArrayOp::ALL {
        assert!(catalog.contains(&format!("{}::<T>", op.name())));
    }
    assert!(catalog.contains("array.get::<T>(array<T>, int) -> T"));
}
