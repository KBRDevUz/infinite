use infinite::{
    ast::Type,
    backend::Backend,
    native_ui::{can_reuse, Form, Kind},
    ui_core::{Event, Session},
    ui_theme::Palette,
    value::Value,
};
use std::{cell::Cell, rc::Rc};

fn count_event() -> Event {
    Event {
        id: "inc".into(),
        handler: "inc".into(),
        input: Type::Bool,
        label: "Increase".into(),
    }
}

#[test]
fn no_op_does_not_render_and_changed_value_keeps_widget_identity() {
    let calls = Rc::new(Cell::new(0));
    let observed = calls.clone();
    let mut session = Session::with_invoker(
        Value::Int(0),
        "view",
        vec![count_event()],
        true,
        move |name, args| {
            let Value::Int(state) = &args[0] else {
                unreachable!()
            };
            if name == "view" {
                observed.set(observed.get() + 1);
                return Ok(Value::String(
                    format!("INFINITE-UI 1\nheading\tCounter\ntext\t{state}\ncheckbox\tinc\tfalse")
                        .into(),
                ));
            }
            Ok(Value::Int(*state + i64::from(args[1] == Value::Bool(true))))
        },
    )
    .unwrap();
    let original = Form::from_session(&session, 640, "").unwrap();
    assert_eq!(calls.get(), 1);
    for _ in 0..100 {
        session.dispatch("inc", "false").unwrap();
    }
    assert_eq!(calls.get(), 1);
    assert_eq!(session.revision(), 0);
    for n in 1..=100 {
        session.dispatch("inc", "true").unwrap();
        let changed = Form::from_session(&session, 640, "").unwrap();
        assert!(can_reuse(&original, &changed));
        assert!(changed.controls.iter().any(|c| c.text == n.to_string()));
    }
    assert_eq!(calls.get(), 101);
    assert_eq!(session.revision(), 100);
    let status = Form::from_session(&session, 640, "Failed").unwrap();
    assert!(!can_reuse(&original, &status));
}

#[test]
fn infinite_native_kit_executes_shared_tokens_and_builders() {
    let source = format!(
        "{}\n{}",
        include_str!("../uilibs/native-kit/src/lib.infy"),
        r#"
fn view(state:int)->string {
    return start() + card(heading("INFINITE UI") + text("safe\nbutton\tbad") + progress(state) + button("inc", "outline"));
}
fn inc(state:int, clicked:bool)->int { if clicked { return state+1; } return state; }
fn main(){}
"#
    );
    let backend = Backend::compile(&source, &["view", "inc", "color", "metric", "motion"]).unwrap();
    for dark in [false, true] {
        let p = Palette::load(dark).unwrap();
        for (name, expected) in [
            ("bg", p.bg),
            ("surface", p.surface),
            ("raised", p.raised),
            ("text", p.text),
            ("muted", p.muted),
            ("line", p.line),
            ("accent", p.accent),
            ("accent-strong", p.accent_strong),
            ("on-accent", p.on_accent),
            ("focus", p.focus),
            ("selection", p.selection),
            ("selection-text", p.selection_text),
            ("success", p.success),
            ("warning", p.warning),
            ("danger", p.danger),
            ("code-bg", p.code_bg),
            ("code-keyword", p.code_keyword),
            ("code-string", p.code_string),
            ("code-number", p.code_number),
            ("code-type", p.code_type),
            ("code-comment", p.code_comment),
            ("code-call", p.code_call),
        ] {
            let v = backend
                .invoke("color", vec![Value::String(name.into()), Value::Bool(dark)])
                .unwrap()
                .value;
            assert_eq!(v, Value::String(expected.css().into()));
        }
        let v = backend
            .invoke("metric", vec![Value::String("control_height".into())])
            .unwrap()
            .value;
        assert_eq!(v, Value::Int(i64::from(p.control_height)));
    }
    let mut session =
        Session::from_backend(backend, Value::Int(0), "view", vec![count_event()], true).unwrap();
    let before = Form::from_session(&session, 640, "").unwrap();
    assert_eq!(before.actions.len(), 1); // sanitized guest text cannot inject a second button
    assert!(before
        .controls
        .iter()
        .any(|c| c.kind == Kind::Trigger(0) && c.h >= before.palette.control_height));
    session.dispatch("inc", "true").unwrap();
    let after = Form::from_session(&session, 640, "").unwrap();
    assert!(after.controls.iter().any(|c| c.kind == Kind::Progress(1)));
    assert!(can_reuse(&before, &after));
}

#[test]
fn invisible_state_change_reuses_validated_view_and_keeps_transactional_state() {
    let mut session = Session::with_invoker(
        Value::Int(0),
        "view",
        vec![count_event()],
        true,
        |name, args| {
            let Value::Int(state) = &args[0] else {
                unreachable!()
            };
            if name == "view" {
                let text = if *state < 2 {
                    "INFINITE-UI 1\nheading\tReady\ncheckbox\tinc\tfalse"
                } else {
                    "INFINITE-UI 1\nheading\tDone\ncheckbox\tinc\tfalse"
                };
                return Ok(Value::String(text.into()));
            }
            Ok(Value::Int(*state + i64::from(args[1] == Value::Bool(true))))
        },
    )
    .unwrap();
    let initial = session.text().to_owned();
    session.dispatch("inc", "true").unwrap();
    assert_eq!(session.state(), &Value::Int(1));
    assert_eq!(session.text(), initial);
    assert_eq!(session.revision(), 0);
    session.dispatch("inc", "true").unwrap();
    assert_eq!(session.state(), &Value::Int(2));
    assert_eq!(session.revision(), 1);
    assert_ne!(session.text(), initial);
}
