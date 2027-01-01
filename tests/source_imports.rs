use infinite::{ir, optimizer, run_ir};
#[test]
fn header_imports_and_reachability() {
    let source = "use geomx;\nuse text;\nfn unused() {print(99);} fn main() {print(geomx.rectangle_area(3.0,4.0));print(text.is_blank(\" \"));}";
    assert!(run_ir(source).unwrap().ends_with("true\n"));
    let linked = optimizer::for_app(ir::compile(source).unwrap(), None).unwrap();
    assert_eq!(linked.functions.len(), 3);
    assert!(ir::compile("use geomx;use geomx;fn main(){}").is_err());
    assert!(ir::compile("use bogus;fn main(){}").is_err());
    assert!(ir::compile("fn main(){} use geomx;").is_err());
}
#[test]
fn packages_link_individually() {
    for name in infinite::packages::BUNDLED {
        let source = format!("use {name}; fn main(){{}}");
        let module = ir::compile(&source).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(optimizer::for_app(module, None).unwrap().functions.len(), 1);
    }
}
#[test]
fn standard_extensions_link_together() {
    let source = "use bigint;use bits;use complex;use convert;use decimal;use finance;use geometry;use int;use list;use math;use matrix;use numeric;use poly;use rational;use robust;use signal;use special;use stats;use text;use ui;use units;use web;fn main(){}";
    ir::compile(source).unwrap();
}
