use infinite::{backend::Backend, value::Value};

const SOURCE: &str = r#"fn main(){print("main must not execute");}
fn handle(name: string, n: int) -> string {
    return name + text.repeat("!",n);
}
fn score(x: float) -> float { return x * 2.0; }
fn internal() -> int { return 42; }
fn fail() -> int { return 1/0; }
fn loop_forever() { while true {} }
"#;

#[test]
fn typed_explicit_export_and_isolated_invocations() {
    let backend = Backend::compile(SOURCE, &["handle", "score"]).unwrap();
    let result = backend
        .invoke("handle", vec![Value::String("hello".into()), Value::Int(2)])
        .unwrap();
    assert_eq!(result.value, Value::String("hello!!".into()));
    assert!(result.output.is_empty());
    assert_eq!(
        backend
            .invoke("score", vec![Value::Float(2.5)])
            .unwrap()
            .value,
        Value::Float(5.0)
    );
    assert!(backend.invoke("internal", vec![]).is_err());
    assert!(backend.invoke("main", vec![]).is_err());
    assert!(backend.invoke("handle", vec![Value::Int(1)]).is_err());
    assert!(backend
        .invoke("score", vec![Value::Float(f64::NAN)])
        .is_err());
    assert!(backend
        .invoke(
            "handle",
            vec![Value::String("x".repeat(1_048_577).into()), Value::Int(1)]
        )
        .is_err());
}

#[test]
fn explicit_exports_validation_and_limits() {
    assert!(Backend::compile(SOURCE, &["math.sin"]).is_err());
    assert!(Backend::compile(SOURCE, &["main"]).is_err());
    assert!(Backend::compile(SOURCE, &["handle", "handle"]).is_err());
    let backend = Backend::compile(SOURCE, &["fail", "loop_forever", "score"]).unwrap();
    assert!(backend.invoke("fail", vec![]).is_err());
    assert!(backend.invoke("loop_forever", vec![]).is_err());
    assert_eq!(
        backend
            .invoke("score", vec![Value::Float(1.0)])
            .unwrap()
            .value,
        Value::Float(2.0)
    );
}
