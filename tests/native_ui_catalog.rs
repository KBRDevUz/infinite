use infinite::{
    ast::Type,
    ir, native,
    native_ui::{Form, Kind},
    ui_config,
    ui_layout::Node,
    ui_session::Session,
};
use std::{fs, path::Path};
fn inputs(node: &Node, out: &mut Vec<(String, String)>) {
    if let Some((id, ty)) = node.input.split_once(':') {
        let value = match node.kind {
            "button" => "true".to_owned(),
            "checkbox" | "switch" => if node.value == "true" {
                "false"
            } else {
                "true"
            }
            .to_owned(),
            "select" => node.options.last().unwrap().clone(),
            "slider" | "number" => "60".to_owned(),
            "date" => "2028-02-29".to_owned(),
            "time" => "23:59".to_owned(),
            "color" => "#123456".to_owned(),
            "password" => "example-secret".to_owned(),
            _ => match ty {
                "int" => "5",
                "bool" => "true",
                _ => "INFINITE",
            }
            .to_owned(),
        };
        out.push((id.to_owned(), value));
    }
    for child in &node.children {
        inputs(child, out);
    }
}

#[test]
fn catalog_examples_validate_emit_and_dispatch() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("uilibs/native-samples");
    let mut count = 0;
    for entry in fs::read_dir(root).unwrap() {
        let dir = entry.unwrap().path();
        if !dir.is_dir() {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy();
        let source = fs::read_to_string(dir.join("main.infy")).unwrap();
        let config = fs::read_to_string(dir.join("ui/native.conf")).unwrap();
        let cfg = ui_config::parse(&config).unwrap_or_else(|e| panic!("{name}: {e}"));
        let module = ir::compile(&source).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let emitted = native::emit_ui(&module, &config).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert!(
            !emitted.contains("--ui-bg") && !emitted.contains("infinite.css"),
            "{name}"
        );
        let mut session = Session::with_layout(
            &source,
            cfg.state.clone(),
            &cfg.view,
            cfg.events.clone(),
            true,
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        let initial = Form::with_window(&session, &cfg.window, "").unwrap();
        assert!(!initial.controls.is_empty(), "{name}");
        for round in 0..2 {
            let mut events = Vec::new();
            inputs(session.model().unwrap(), &mut events);
            for (event, value) in events {
                let mut fresh = Session::with_layout(
                    &source,
                    session.state().clone(),
                    &cfg.view,
                    cfg.events.clone(),
                    true,
                )
                .unwrap();
                fresh
                    .dispatch(&event, &value)
                    .unwrap_or_else(|e| panic!("{name}/{event}: {e}"));
                let form = Form::with_window(&fresh, &cfg.window, "").unwrap();
                assert!(!form.controls.is_empty());
                if round == 0 {
                    session = fresh;
                }
            }
        }
        count += 1;
    }
    assert_eq!(count, 52);
}

#[test]
fn typed_widget_domains_are_enforced() {
    let source="fn view(state:string)->string {return \"INFINITE-UI 1\\nselect\\tselect_item\\tA\\tA\\tB\\ndate\\tdate_value\\t2026-12-31\\ntime\\ttime_value\\t12:30\\ncolor\\tcolor_value\\t#123456\\nslider\\tlevel\\t40\\ntext\\t\"+state;} fn pick(state:string,input:string)->string{return input;} fn change(state:string,input:int)->string{return convert.int_string(input);} fn main(){}";
    let events = [
        ("select_item", Type::String),
        ("date_value", Type::String),
        ("time_value", Type::String),
        ("color_value", Type::String),
        ("level", Type::Int),
    ]
    .into_iter()
    .map(|(id, input)| infinite::ui_core::Event {
        id: id.into(),
        handler: if input == Type::Int { "change" } else { "pick" }.into(),
        input,
        label: id.into(),
    })
    .collect();
    let mut session = Session::with_layout(
        source,
        infinite::value::Value::String("Ready".into()),
        "view",
        events,
        true,
    )
    .unwrap();
    for (id, value) in [
        ("select_item", "C"),
        ("date_value", "2026-02-29"),
        ("time_value", "24:00"),
        ("color_value", "bad"),
        ("level", "101"),
    ] {
        assert!(session.dispatch(id, value).is_err(), "{id}");
    }
    let form = Form::from_session(&session, 720, "").unwrap();
    assert!(form
        .controls
        .iter()
        .any(|c| matches!(c.kind, Kind::Date(_))));
    assert!(form
        .controls
        .iter()
        .any(|c| matches!(c.kind, Kind::Color(_))));
}

#[test]
fn inline_controls_wrap_without_stretching() {
    let source = r#"fn view(state: string) -> string {
        return "INFINITE-UI 1\ninline\nbutton\tfirst\nbutton\tsecond\nbutton\tthird\nend\nrow\nbutton\tfirst\nbutton\tsecond\nend";
    }
    fn choose(state: string, input: bool) -> string { return state; }
    fn main() {}"#;
    let events = [
        ("first", "Save"),
        ("second", "Edit"),
        ("third", "A very long action label that needs its own row"),
    ]
    .into_iter()
    .map(|(id, label)| infinite::ui_core::Event {
        id: id.into(),
        handler: "choose".into(),
        input: Type::Bool,
        label: label.into(),
    })
    .collect();
    let session = Session::with_layout(
        source,
        infinite::value::Value::String("Ready".into()),
        "view",
        events,
        true,
    )
    .unwrap();
    let form = Form::from_session(&session, 360, "").unwrap();
    let controls = &form.controls;
    assert_eq!(controls.len(), 5);
    assert_eq!(controls[0].y, controls[1].y);
    assert!(controls[0].w < controls[3].w);
    assert!(controls[2].y > controls[1].y);
    assert_eq!(controls[3].y, controls[4].y);
    assert!(controls.iter().all(|c| c.x + c.w <= form.width));
}

#[test]
fn semantic_badges_and_motion_use_shared_styles() {
    use infinite::ui_theme::{Palette, Variant};
    let parsed = infinite::ui_layout::parse(
        "INFINITE-UI 1\nbadge\tsuccess\tSaved\nbadge\tdanger\tFailed\nbadge\toutline\t12",
        &[],
    )
    .unwrap();
    assert_eq!(parsed.children[0].variant, "success");
    assert_eq!(parsed.children[0].text, "Saved");
    assert_eq!(parsed.children[1].variant, "danger");
    assert!(infinite::ui_layout::parse("INFINITE-UI 1\nbadge\tbad\tText", &[]).is_err());
    for dark in [false, true] {
        let palette = Palette::load(dark).unwrap();
        assert_eq!(
            palette.badge(Variant::Secondary).foreground,
            palette.success
        );
        assert_eq!(palette.badge(Variant::Danger).border, palette.danger);
        assert_eq!(palette.badge(Variant::Outline).border, palette.line);
    }
    let still = infinite::native_ui::motion(0, 0.9);
    assert_eq!(still, [0., 0., 1., 1., 0., 1.]);
    assert!((infinite::native_ui::motion(1, 0.)[5] - 0.22).abs() < 1e-8);
    assert!((infinite::native_ui::motion(2, 0.)[0] + 24.).abs() < 1e-8);
    assert!((infinite::native_ui::motion(3, 0.9)[2] - 1.18).abs() < 1e-8);
}
