use infinite::{
    ast::Type,
    native_ui::{Form, Kind},
    ui_session::{Event, Session},
    value::Value,
};
const SOURCE: &str = r#"
fn view(state:int)->string {
    if state==9 { return "INFINITE-UI 1\nrow"; }
    return "INFINITE-UI 1\ncard\nheading\tCounter\nrow\ntext\t" + convert.int_string(state) + "\nprogress\t50\nend\naction\tincrement\nend";
}
fn add(state:int,amount:int)->int {return state+amount;}
fn main(){}
"#;
fn session() -> Session {
    Session::with_layout(
        SOURCE,
        Value::Int(0),
        "view",
        vec![Event {
            id: "increment".into(),
            handler: "add".into(),
            input: Type::Int,
            label: "Change counter".into(),
        }],
        true,
    )
    .unwrap()
}
#[test]
fn native_width_layout_reflows_and_keeps_input_bounds() {
    let mut s = session();
    let wide = Form::from_session(&s, 800, "").unwrap();
    let narrow = Form::from_session(&s, 360, "").unwrap();
    assert!(narrow.height > wide.height);
    assert_eq!(wide.actions[0].event, "increment");
    for form in [&wide, &narrow] {
        assert!(form.controls.iter().all(|c| c.x >= 0
            && c.y >= 0
            && c.w > 0
            && c.h > 0
            && c.x + c.w <= form.width
            && c.y + c.h <= form.height));
        assert!(form.controls.iter().any(|c| c.kind == Kind::Progress(50)));
        assert!(form.controls.iter().any(|c| c.kind == Kind::Input(0)));
        assert!(form.controls.iter().any(|c| c.kind == Kind::Button(0)));
    }
    s.dispatch("increment", "4").unwrap();
    let updated = Form::from_session(&s, 640, "").unwrap();
    assert!(updated.controls.iter().any(|c| c.text == "4"));
    assert!(s.dispatch("increment", "5").is_err());
    let rollback = Form::from_session(&s, 640, "Invalid event").unwrap();
    assert!(rollback.controls.iter().any(|c| c.text == "4"));
    assert!(rollback.controls.iter().any(|c| c.text == "Invalid event"));
    assert!(Form::from_session(&s, 100, "").is_err());
}
#[test]
fn native_cli_describes_real_declarative_model_without_python_or_display() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_inf"))
        .args([
            "ui-native",
            "examples/ui_tree.inf",
            "int",
            "0",
            "view",
            "--event",
            "increment",
            "add",
            "int",
            "Change counter",
            "--describe",
        ])
        .env("PYTHON", "nonexistent")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("Native form"));
    assert!(text.contains("Button(0)"));
}
