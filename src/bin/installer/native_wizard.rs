//! Trusted native setup flow. Uses the same native Form renderer as INFINITE
//! applications, and the same managed file transaction as terminal/web setup.
use super::*;
use infinite::{
    ast::Type,
    native_ui::{self, Form},
    ui_config::Window,
    ui_core::{Event, Session},
    value::Value,
};
use std::fmt::Write as _;

struct View {
    tree: String,
    events: Vec<Event>,
}
fn clean(value: &str) -> String {
    value
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .take(500)
        .collect()
}
impl View {
    fn new(title: &str) -> Self {
        Self {
            tree: format!("INFINITE-UI 1\nheading\t{}\n", clean(title)),
            events: Vec::new(),
        }
    }
    fn text(&mut self, kind: &str, msg: &str) {
        writeln!(self.tree, "{kind}\t{}", clean(msg)).unwrap();
    }
    fn group(&mut self, kind: &str) {
        writeln!(self.tree, "{kind}").unwrap();
    }
    fn event(&mut self, id: &str, label: &str, input: Type, node: &str, tail: &str) {
        self.events.push(Event {
            id: id.into(),
            handler: "host_action".into(),
            input,
            label: clean(label),
        });
        writeln!(self.tree, "{node}\t{id}{tail}").unwrap();
    }
    fn button(&mut self, id: &str, label: &str, role: &str) {
        self.event(id, label, Type::Bool, "button", &format!("\t{role}"));
    }
    fn finish(self, title: &str, status: &str) -> Result<Form, String> {
        let tree = self.tree;
        let session = Session::with_invoker(
            Value::Bool(false),
            "host_view",
            self.events,
            true,
            move |name, _| {
                if name != "host_view" {
                    return Err("host action must be handled by installer".into());
                }
                Ok(Value::String(tree.clone().into()))
            },
        )?;
        let window = Window {
            title: clean(title),
            width: 720,
            dark: true,
            custom: cfg!(windows),
            ..Window::default()
        };
        Form::with_window(&session, &window, status)
    }
}

fn selection_form(
    root: &Path,
    lang: Lang,
    removing: bool,
    editors: &[(&str, PathBuf)],
    selected: &BTreeSet<String>,
    review: Option<Mode>,
    status: &str,
) -> Result<Form, String> {
    let w = WORDS[lang];
    let title = if removing {
        prompt(lang, Msg::Remove)
    } else {
        tr(lang, Msg::Title)
    };
    let action = mode(root, removing);
    let mut view = View::new(title);
    view.text("caption", env!("CARGO_PKG_VERSION"));
    view.text("text", w[9]);
    view.group("card");
    view.text("caption", tr(lang, Msg::Target));
    view.text("text", &display_path(root));
    view.text("callout", prompt(lang, action.prompt()));
    view.group("end");
    if let Some(reviewed) = review {
        view.text("heading", w[1]);
        if !selected.is_empty() {
            view.text(
                "text",
                &format!(
                    "{}: {}",
                    prompt(lang, Msg::Editor),
                    selected.iter().cloned().collect::<Vec<_>>().join(", ")
                ),
            );
        }
        view.group("row");
        view.button("back", w[5], "outline");
        if reviewed == action && action != Mode::Blocked {
            view.button(
                "confirm",
                prompt(lang, action.prompt()),
                if removing { "danger" } else { "primary" },
            );
        }
        view.button("cancel", w[6], "ghost");
        view.group("end");
    } else {
        let tail = format!("\t{}\t{}", NAMES[lang], NAMES.join("\t"));
        view.event(
            "language",
            tr(lang, Msg::Language),
            Type::String,
            "select",
            &tail,
        );
        if !removing {
            let path = display_path(root);
            if path.chars().any(char::is_control) {
                return Err("Invalid install path for native UI".into());
            }
            view.event(
                "root",
                tr(lang, Msg::Target),
                Type::String,
                "input",
                &format!("\t{path}"),
            );
            if matches!(action, Mode::Install | Mode::Upgrade) && !editors.is_empty() {
                view.group("card");
                view.text("caption", prompt(lang, Msg::Editor));
                for (index, (name, _)) in editors.iter().enumerate() {
                    view.event(
                        &format!("editor{index}"),
                        name,
                        Type::Bool,
                        "checkbox",
                        &format!("\t{}", selected.contains(*name)),
                    );
                }
                view.group("end");
            }
        }
        view.group("row");
        if action != Mode::Blocked {
            view.button("review", w[4], "primary");
        }
        view.button("cancel", w[6], "outline");
        view.group("end");
    }
    view.finish(title, status)
}

fn status_form(lang: Lang, job: &Shared, done: bool) -> Result<Form, String> {
    let w = WORDS[lang];
    let state = job.lock().map_err(|_| "Installer status unavailable")?;
    let mut view = View::new(if done { w[3] } else { w[2] });
    view.text(
        "caption",
        if done && state.status == "error" {
            tr(lang, Msg::Error)
        } else if done {
            w[3]
        } else {
            w[2]
        },
    );
    view.group("card");
    for item in state.log.iter().rev().take(12).rev() {
        view.text("text", item);
    }
    view.group("end");
    view.button(
        if done { "close" } else { "refresh" },
        if done { w[7] } else { w[4] },
        "primary",
    );
    view.finish(tr(lang, Msg::Title), "")
}

pub(super) fn run(
    source: SetupPayload,
    mut root: PathBuf,
    mut lang: Lang,
    removing: bool,
    smoke: bool,
    describe: bool,
) -> Result<(), String> {
    let editors = detected_editors();
    let mut selected = BTreeSet::new();
    let mut review = None;
    let mut status = String::new();
    loop {
        let form = selection_form(&root, lang, removing, &editors, &selected, review, &status)?;
        if describe {
            print!("{}", form.describe());
            return Ok(());
        }
        let result = native_ui::present_form(&form, smoke)?;
        if smoke {
            println!("Native setup widget smoke passed");
            return Ok(());
        }
        let Some((index, value)) = result else {
            return Ok(());
        };
        let id = &form
            .actions
            .get(index)
            .ok_or("Invalid installer action")?
            .event;
        status.clear();
        match id.as_str() {
            "cancel" => return Ok(()),
            "language" => {
                lang = NAMES
                    .iter()
                    .position(|name| *name == value)
                    .ok_or("Unsupported language")?;
                review = None;
            }
            "root" if !removing => match location::validate(Path::new(&value)) {
                Ok(path) => {
                    root = path;
                    selected.clear();
                    review = None;
                }
                Err(error) => status = error,
            },
            "review" => {
                let action = mode(&root, removing);
                if action != Mode::Blocked {
                    review = Some(action);
                }
            }
            "back" => review = None,
            "confirm" => {
                let action = review.ok_or("Review required")?;
                if action != mode(&root, removing) || action == Mode::Blocked {
                    status = tr(lang, Msg::Busy).into();
                    review = None;
                    continue;
                }
                let names = if matches!(action, Mode::Install | Mode::Upgrade) {
                    selected.iter().cloned().collect::<Vec<_>>()
                } else {
                    Vec::new()
                };
                let job = Arc::new(Mutex::new(Job {
                    status: "running",
                    log: vec![prompt(lang, action.prompt()).into()],
                }));
                let (root, source, editors, work) =
                    (root.clone(), source.clone(), editors.clone(), job.clone());
                let task = std::thread::spawn(move || {
                    let outcome = perform(&root, &source, action, lang, &editors, &names, &work);
                    let mut state = work.lock().expect("installer status");
                    state.status = if outcome.is_ok() { "success" } else { "error" };
                    if let Err(error) = &outcome {
                        state.log.push(error.clone());
                    }
                    outcome
                });
                let progress_ui = (|| -> Result<(), String> {
                    while !task.is_finished() {
                        let form = status_form(lang, &job, false)?;
                        // Closing progress does not interrupt an in-progress managed transaction.
                        if native_ui::present_form(&form, false)?.is_none() {
                            break;
                        }
                    }
                    Ok(())
                })();
                let result = task.join().map_err(|_| "Installer worker failed")?;
                progress_ui?;
                let form = status_form(lang, &job, true)?;
                native_ui::present_form(&form, false)?;
                return result;
            }
            id if id.starts_with("editor") && !removing => {
                let index = id[6..]
                    .parse::<usize>()
                    .map_err(|_| "Invalid editor selection")?;
                let name = editors.get(index).ok_or("Invalid editor selection")?.0;
                if value == "true" {
                    selected.insert(name.into());
                } else {
                    selected.remove(name);
                }
                review = None;
            }
            _ => return Err("Unknown native installer action".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_and_review_have_separate_actions() {
        let root = env::temp_dir().join(format!("infinite-native-wizard-{}", process::id()));
        let form = selection_form(&root, 1, false, &[], &BTreeSet::new(), None, "").unwrap();
        assert!(form.actions.iter().any(|a| a.event == "review"));
        assert!(!form.actions.iter().any(|a| a.event == "confirm"));
        let form = selection_form(
            &root,
            1,
            false,
            &[],
            &BTreeSet::new(),
            Some(Mode::Install),
            "",
        )
        .unwrap();
        assert!(form.actions.iter().any(|a| a.event == "confirm"));
        assert!(!root.exists());
    }
}
