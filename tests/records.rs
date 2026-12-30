use infinite::{check, run, run_ir, run_optimized};

const SOURCE: &str = r#"
class Person {
    name: string;
    age: int;
    fn label(self: Person) -> string { return self.name + "!"; }
    fn birthday(self: Person) -> Person {
        let mut next = self;
        next.age = next.age + 1;
        return next;
    }
}
record Account { owner: string; balance: decimal; }
fn echo<T>(x: T) -> T { return x; }
fn main() {
    let mut p = Person("Ali", 20);
    let original = p;
    p.age = 21;
    let updated = Person.birthday(p);
    print(Person.label(updated));
    print(updated.age);
    print(original.age);
    print(echo::<Person>(updated) == updated);
    let a = Account("Ali", decimal.parse("10.50"));
    print(a.owner);
    print(a.balance);
}
"#;

#[test]
fn nominal_records_and_class_methods_in_all_engines() {
    for actual in [run(SOURCE), run_ir(SOURCE), run_optimized(SOURCE)] {
        assert_eq!(actual.unwrap(), "Ali!\n22\n20\ntrue\nAli\n10.5\n");
    }
}

#[test]
fn rejects_wrong_constructor_field_and_nominal_type() {
    let snippets = [
        "record A { x:int; } fn main(){let a=A(false);}",
        "record A { x:int; } fn main(){let a=A(1);print(a.y);}",
        "record A { x:int; } fn main(){let a=A(1);a.x=2;}",
        "record A { x:int; } fn main(){let mut a=A(1);a.x=false;}",
        "record A { x:int; } record B { x:int; } fn main(){let a:A=B(1);}",
        "record A { x:int; x:int; } fn main(){}",
        "record A { x:unit; } fn main(){}",
        "record A { x:int; } class B { a:A; } fn main(){}",
        "class A { x:int; fn bad(self:int){} } fn main(){}",
        "record A { x:int; } fn A(){} fn main(){}",
    ];
    for source in snippets {
        assert!(check(source).is_err(), "{source}");
    }
}

#[test]
fn record_array_field_and_recovery() {
    let source = "record Data { xs:array<int>; title:string; } fn main(){let a=Data(array.new::<int>(5),\"x\");print(try{a.xs[4]}catch{a.xs[0]});}";
    for actual in [run(source), run_ir(source), run_optimized(source)] {
        assert_eq!(actual.unwrap(), "5\n");
    }
}

#[test]
fn malformed_record_ir_is_rejected() {
    use infinite::ir::{compile, Kind};
    let mut module = compile("record A{x:int;} fn main(){let x=A(1);print(x.x);}").unwrap();
    let get = module.functions[0]
        .code
        .iter_mut()
        .find(|i| matches!(i.kind, Kind::RecordGet(..)))
        .unwrap();
    get.kind = Kind::RecordGet(0, 9);
    assert!(module.verify().is_err());
}
