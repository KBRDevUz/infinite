use infinite::{run, run_ir, run_optimized};

#[test]
fn repeated_costly_builtins_have_an_execution_budget() {
    let source = r#"fn main(){
        let mut i=0;
        while i<100 {
            ode.solve("0",[1.0],0.0,1.0,1,"rk4");
            i=i+1;
        }
    }"#;
    for executor in [run, run_ir, run_optimized] {
        let error = executor(source).unwrap_err();
        assert!(
            error.message.contains("built-in work budget exceeded"),
            "{error}"
        );
    }
}
