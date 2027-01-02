//! Trusted native setup flow. Uses the same native Form renderer as INFINITE
//! applications, and the same managed file transaction as terminal/web setup.
use super::*;
use infinite::{
    ast::Type,
    native_ui::{self, Form, HostEvent, HostUpdate},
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
            width: 680,
            dark: true,
            custom: cfg!(windows),
            maximize: false,
            ..Window::default()
        };
        Form::with_window(&session, &window, status)
    }
}

fn window_title(lang: Lang, removing: bool) -> String {
    let removal = [
        "Uninstall",
        "Olib tashlash",
        "Удаление",
        "卸载",
        "Desinstalar",
        "अनइंस्टॉल",
        "إلغاء التثبيت",
        "Désinstallation",
        "Desinstalar",
        "Deinstallation",
        "アンインストール",
    ];
    format!(
        "INFINITE — {}",
        if removing {
            removal[lang]
        } else {
            WORDS[lang][0]
        }
    )
}

fn editor_name(name: &str) -> &str {
    match name {
        "code" => "VS Code",
        "cursor" => "Cursor",
        "codium" => "VSCodium",
        "subl" => "Sublime Text",
        "vim" => "Vim",
        "nvim" => "Neovim",
        "emacs" => "Emacs",
        "notepad++" => "Notepad++",
        other => other,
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
    let title = window_title(lang, removing);
    let action = mode(root, removing);
    let stage = if review.is_some() {
        w[1]
    } else if removing {
        title.trim_start_matches("INFINITE — ")
    } else {
        w[0]
    };
    let mut view = View::new(stage);
    let step = if review.is_some() { 2 } else { 1 };
    view.text(
        "caption",
        &format!("INFINITE {}  ·  {step} / 4", env!("CARGO_PKG_VERSION")),
    );
    view.text("text", w[9]);
    if review.is_some() || removing {
        view.group("card");
        view.text("caption", tr(lang, Msg::Target));
        view.text("text", &display_path(root));
        view.text("text", prompt(lang, action.prompt()));
        view.group("end");
    } else if action == Mode::Blocked {
        view.text("callout", tr(lang, Msg::Unmanaged));
    } else if action == Mode::Upgrade {
        view.text("caption", tr(lang, Msg::Current));
    } else if action == Mode::Recover {
        view.text("callout", prompt(lang, Msg::Recover));
    }
    if let Some(reviewed) = review {
        if !selected.is_empty() {
            view.text(
                "text",
                &format!(
                    "{}: {}",
                    tr(lang, Msg::Detect),
                    selected
                        .iter()
                        .map(|name| editor_name(name))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            );
        }
        view.group("row");
        view.button("back", w[5], "outline");
        if reviewed == action && action != Mode::Blocked {
            view.button(
                "confirm",
                [
                    "Confirm",
                    "Tasdiqlash",
                    "Подтвердить",
                    "确认",
                    "Confirmar",
                    "पुष्टि करें",
                    "تأكيد",
                    "Confirmer",
                    "Confirmar",
                    "Bestätigen",
                    "確認",
                ][lang],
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
                view.group("grid");
                for (index, (name, _)) in editors.iter().enumerate() {
                    view.event(
                        &format!("editor{index}"),
                        editor_name(name),
                        Type::Bool,
                        "checkbox",
                        &format!("\t{}", selected.contains(*name)),
                    );
                }
                view.group("end");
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
    view.finish(&title, status)
}

fn status_form(lang: Lang, removing: bool, job: &Shared, done: bool) -> Result<Form, String> {
    let w = WORDS[lang];
    let state = job.lock().map_err(|_| "Installer status unavailable")?;
    let mut view = View::new(if done && state.status == "error" {
        tr(lang, Msg::Error)
    } else if done {
        w[3]
    } else {
        w[2]
    });
    let step = if done { 4 } else { 3 };
    view.text(
        "caption",
        &format!(
            "INFINITE {}  ·  {step} / 4  ·  {}%",
            env!("CARGO_PKG_VERSION"),
            state.progress
        ),
    );
    view.text("progress", &state.progress.to_string());
    if !state.log.is_empty() {
        view.group("card");
        for item in state.log.iter().rev().take(if done { 8 } else { 2 }).rev() {
            view.text("text", item);
        }
        view.group("end");
    }
    if done {
        view.button("close", w[7], "primary");
    } else {
        // A session requires a declared event. During a transaction the host
        // timer drives updates, so no interactive action is exposed.
        view.events.push(Event {
            id: "tick".into(),
            handler: "host_action".into(),
            input: Type::Bool,
            label: w[2].into(),
        });
    }
    view.finish(&window_title(lang, removing), "")
}

pub(super) fn run(
    source: SetupPayload,
    mut root: PathBuf,
    mut lang: Lang,
    removing: bool,
    smoke: bool,
    describe: bool,
) -> Result<(), String> {
    #[cfg(windows)]
    if smoke {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
        }
        let mut processes = [0u32; 2];
        if unsafe { GetConsoleProcessList(processes.as_mut_ptr(), 2) } == 1 {
            return Err("Graphical installer unexpectedly owns a console".into());
        }
    }
    if smoke && !removing {
        root = env::temp_dir().join(format!("infinite-setup-smoke-{}", process::id()));
        if root.exists() {
            return Err("Setup smoke target already exists".into());
        }
    }
    let editors = detected_editors();
    let mut selected = BTreeSet::new();
    let mut review = None;
    let mut status = String::new();
    let mut task: Option<std::thread::JoinHandle<Result<(), String>>> = None;
    let mut job: Option<Shared> = None;
    let mut completed: Option<Result<(), String>> = None;
    let mut displayed = None;
    let mut smoke_steps = 0;
    let initial = selection_form(&root, lang, removing, &editors, &selected, review, &status)?;
    if describe {
        print!("{}", initial.describe());
        return Ok(());
    }
    let ui = native_ui::present_host(
        &initial,
        smoke,
        &["review", "back", "review", "confirm", "@tick", "close"],
        |form, event| {
            if let Some(work) = job.as_ref() {
                if smoke {
                    smoke_steps += 1;
                }
                let finished = task.as_ref().is_some_and(|t| t.is_finished());
                if finished {
                    completed = Some(
                        task.take()
                            .unwrap()
                            .join()
                            .map_err(|_| "Installer worker failed")?,
                    );
                }
                let done = completed.is_some();
                let snapshot = {
                    let state = work.lock().map_err(|_| "Installer status unavailable")?;
                    (state.progress, state.log.len(), state.status)
                };
                let close = done
                    && match event {
                        HostEvent::Close => true,
                        HostEvent::Action(index, _, _) => {
                            form.actions.get(index).is_some_and(|a| a.event == "close")
                        }
                        HostEvent::Tick => false,
                    };
                let next = if displayed != Some((snapshot, done)) {
                    displayed = Some((snapshot, done));
                    Some(status_form(lang, removing, work, done)?)
                } else {
                    None
                };
                return Ok(HostUpdate {
                    form: next,
                    close,
                    poll: !done,
                });
            }
            let HostEvent::Action(index, _value, values) = event else {
                return Ok(HostUpdate {
                    close: matches!(event, HostEvent::Close),
                    ..HostUpdate::default()
                });
            };
            if smoke {
                smoke_steps += 1;
            }
            let id = &form
                .actions
                .get(index)
                .ok_or("Invalid installer action")?
                .event;
            status.clear();
            if id == "cancel" {
                return Ok(HostUpdate {
                    close: true,
                    ..HostUpdate::default()
                });
            }
            // Read the actual current fields atomically before changing languages or
            // reviewing: an unchecked Apply button must never silently discard input.
            if review.is_none() {
                let mut editor_choices = BTreeSet::new();
                let old_root = root.clone();
                for (i, value) in &values {
                    let field = &form.actions[*i].event;
                    match field.as_str() {
                        "language" => {
                            lang = NAMES
                                .iter()
                                .position(|name| *name == value)
                                .ok_or("Unsupported language")?
                        }
                        "root" if !removing => match location::validate(Path::new(value)) {
                            Ok(path) => root = path,
                            Err(error) => status = error,
                        },
                        id if id.starts_with("editor") && !removing => {
                            let i = id[6..]
                                .parse::<usize>()
                                .map_err(|_| "Invalid editor selection")?;
                            let name = editors.get(i).ok_or("Invalid editor selection")?.0;
                            if value == "true" {
                                editor_choices.insert(name.into());
                            }
                        }
                        _ => {}
                    }
                }
                // Choices are made for the new review, not automatically installed.
                selected = editor_choices;
                if old_root != root && id != "review" {
                    selected.clear();
                }
            }
            match id.as_str() {
                "language" | "root" => review = None,
                "review" => {
                    let action = mode(&root, removing);
                    if status.is_empty() && action != Mode::Blocked {
                        review = Some(action);
                    }
                }
                "back" => review = None,
                "confirm" => {
                    let action = review.ok_or("Review required")?;
                    if action != mode(&root, removing) || action == Mode::Blocked {
                        status = tr(lang, Msg::Busy).into();
                        review = None;
                    } else {
                        let names = if matches!(action, Mode::Install | Mode::Upgrade) {
                            selected.iter().cloned().collect::<Vec<_>>()
                        } else {
                            Vec::new()
                        };
                        let work = Arc::new(Mutex::new(Job {
                            status: "running",
                            log: Vec::new(),
                            progress: 0,
                        }));
                        let initial_progress = status_form(lang, removing, &work, false)?;
                        job = Some(work.clone());
                        if smoke {
                            // The smoke performs real widget transitions and timer
                            // delivery, but NEVER writes to the selected filesystem.
                            advance(&work, 100);
                            work.lock().expect("installer status").status = "success";
                            completed = Some(Ok(()));
                            return Ok(HostUpdate {
                                form: Some(initial_progress),
                                close: false,
                                poll: true,
                            });
                        }
                        let (root, source, editors) =
                            (root.clone(), source.clone(), editors.clone());
                        task = Some(std::thread::spawn(move || {
                            let outcome =
                                perform(&root, &source, action, lang, &editors, &names, &work);
                            let mut state = work.lock().expect("installer status");
                            state.status = if outcome.is_ok() { "success" } else { "error" };
                            if let Err(error) = &outcome {
                                state.log.push(error.clone());
                            }
                            outcome
                        }));
                        return Ok(HostUpdate {
                            form: Some(initial_progress),
                            close: false,
                            poll: true,
                        });
                    }
                }
                id if id.starts_with("editor") && !removing => {}
                _ => return Err("Unknown native installer action".into()),
            }
            Ok(HostUpdate {
                form: Some(selection_form(
                    &root, lang, removing, &editors, &selected, review, &status,
                )?),
                ..HostUpdate::default()
            })
        },
    );
    // Even a renderer error or external close must not abandon the managed transaction.
    if let Some(worker) = task {
        completed = Some(worker.join().map_err(|_| "Installer worker failed")?);
    }
    ui?;
    #[cfg(windows)]
    if completed.as_ref().is_some_and(|result| result.is_err()) {
        GUI_ERROR_SHOWN.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if smoke {
        if smoke_steps != 6 {
            return Err("Native setup workflow did not complete all six smoke steps".into());
        }
        println!("Native setup widget smoke passed: retained window, review/back/review/progress/tick/finish");
    }
    completed.unwrap_or(Ok(()))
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
        assert_eq!(
            form.controls
                .iter()
                .filter(|c| c.text == display_path(&root))
                .count(),
            1
        );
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
        assert!(form
            .actions
            .iter()
            .any(|a| a.event == "confirm" && a.label == "Tasdiqlash"));
        let editors = [("Cursor", PathBuf::from("cursor"))];
        let first = selection_form(&root, 1, false, &editors, &BTreeSet::new(), None, "").unwrap();
        assert!(first
            .controls
            .iter()
            .any(|c| matches!(c.kind, native_ui::Kind::Checkbox(_)) && c.w == 22));
        assert!(first.controls.iter().any(|c| {
            matches!(c.kind, native_ui::Kind::Label)
                && c.text == "Cursor"
                && first.surface_at(c).is_some()
        }));
        assert!(!root.exists());
    }

    #[test]
    fn progress_has_no_fake_action_and_finish_has_one() {
        let job = Arc::new(Mutex::new(Job {
            status: "running",
            log: Vec::new(),
            progress: 37,
        }));
        for removing in [false, true] {
            let running = status_form(1, removing, &job, false).unwrap();
            assert!(running.actions.is_empty());
            assert!(running.controls.iter().any(|c| c.text.ends_with("37%")));
            assert!(running
                .controls
                .iter()
                .any(|c| c.kind == native_ui::Kind::Progress(37)));
            let finished = status_form(1, removing, &job, true).unwrap();
            assert_eq!(finished.actions.len(), 1);
            assert_eq!(finished.actions[0].event, "close");
        }
    }

    #[test]
    fn uninstaller_keeps_localized_title_and_current_version() {
        let root = env::temp_dir().join(format!("infinite-remove-title-{}", process::id()));
        for lang in 0..LANGUAGES.len() {
            let form = selection_form(&root, lang, true, &[], &BTreeSet::new(), None, "").unwrap();
            assert_eq!(form.window.title, window_title(lang, true));
            assert_ne!(form.window.title, window_title(lang, false));
            assert!(form
                .controls
                .iter()
                .any(|c| c.text.contains(env!("CARGO_PKG_VERSION"))));
            assert_eq!(
                form.controls
                    .iter()
                    .filter(|c| c.text == display_path(&root))
                    .count(),
                1
            );
        }
    }
}
