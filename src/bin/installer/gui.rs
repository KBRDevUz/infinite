//! Standalone local setup wizard backed by the original installer transaction
//! functions. The view is bundled, offline INFINITE UI CSS, not a remote page.
use super::*;
#[path = "native_wizard.rs"]
mod native_wizard;
use std::{
    net::{Ipv4Addr, TcpListener},
    sync::{Arc, Mutex},
};

const HTML: &str = include_str!("ui/index.html");
const CSS: &str = include_str!("ui/setup.css");
const JS: &str = include_str!("ui/setup.js");
const UI_CSS: &str = include_str!("../../../uilibs/infinite.css");
const UI_JS: &str = include_str!("../../../uilibs/controls.js");
const JSON: &str = "application/json; charset=utf-8";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Install,
    Upgrade,
    Recover,
    Remove,
    Blocked,
}
impl Mode {
    fn key(self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Upgrade => "upgrade",
            Self::Recover => "recover",
            Self::Remove => "remove",
            Self::Blocked => "blocked",
        }
    }
    fn prompt(self) -> Msg {
        match self {
            Self::Install => Msg::Install,
            Self::Upgrade => Msg::Upgrade,
            Self::Recover => Msg::Recover,
            Self::Remove => Msg::Remove,
            Self::Blocked => Msg::Unmanaged,
        }
    }
}
fn mode(root: &Path, removing: bool) -> Mode {
    if update::has_lock(root) {
        return if removing {
            Mode::Blocked
        } else {
            Mode::Recover
        };
    }
    if update::managed_names(root).is_ok() {
        return if removing {
            Mode::Remove
        } else {
            Mode::Upgrade
        };
    }
    if removing || fs::symlink_metadata(root).is_ok() {
        Mode::Blocked
    } else {
        Mode::Install
    }
}

fn q(value: &str) -> String {
    infinite::web::json_quote(value).unwrap_or_else(|_| "\"[message too large]\"".into())
}
fn array(values: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    format!(
        "[{}]",
        values
            .into_iter()
            .map(|v| q(v.as_ref()))
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn prompt(lang: Lang, msg: Msg) -> &'static str {
    // The legacy localization table ends prompts with [yes/No] in each
    // language. The graphical confirmation uses a dedicated action button.
    tr(lang, msg).split('[').next().unwrap_or("").trim()
}
const WORDS: [[&str; 10]; 11] = [
    ["Setup", "Review", "Progress", "Finish", "Continue", "Back", "Cancel", "Close", "Session closed", "Only managed INFINITE files are changed. Existing personal files and private state are preserved."],
    ["O‘rnatish", "Tasdiqlash", "Jarayon", "Yakunlash", "Davom etish", "Orqaga", "Bekor qilish", "Yopish", "Seans yopildi", "Faqat INFINITE boshqaradigan fayllar o‘zgaradi. Shaxsiy fayllar va ma’lumotlar saqlanadi."],
    ["Установка", "Подтверждение", "Процесс", "Готово", "Продолжить", "Назад", "Отмена", "Закрыть", "Сеанс закрыт", "Изменяются только управляемые файлы INFINITE. Личные файлы и данные сохраняются."],
    ["安装", "确认", "进度", "完成", "继续", "返回", "取消", "关闭", "会话已关闭", "只修改 INFINITE 管理的文件。个人文件和数据将保留。"],
    ["Instalación", "Revisar", "Progreso", "Finalizar", "Continuar", "Atrás", "Cancelar", "Cerrar", "Sesión cerrada", "Solo se modifican archivos administrados por INFINITE. Se conservan archivos y datos personales."],
    ["स्थापना", "पुष्टि", "प्रगति", "पूर्ण", "जारी रखें", "वापस", "रद्द करें", "बंद करें", "सत्र बंद", "केवल INFINITE द्वारा प्रबंधित फ़ाइलें बदलती हैं। निजी फ़ाइलें और डेटा सुरक्षित रखे जाते हैं।"],
    ["الإعداد", "تأكيد", "التقدم", "إنهاء", "متابعة", "رجوع", "إلغاء", "إغلاق", "أُغلقت الجلسة", "تتغير فقط الملفات التي يديرها INFINITE. تبقى الملفات والبيانات الشخصية محفوظة."],
    ["Installation", "Vérifier", "Progression", "Terminer", "Continuer", "Retour", "Annuler", "Fermer", "Session fermée", "Seuls les fichiers gérés par INFINITE sont modifiés. Les fichiers et données personnels sont préservés."],
    ["Instalação", "Revisar", "Progresso", "Concluir", "Continuar", "Voltar", "Cancelar", "Fechar", "Sessão encerrada", "Somente arquivos gerenciados pelo INFINITE são alterados. Arquivos e dados pessoais são preservados."],
    ["Installation", "Prüfen", "Fortschritt", "Fertig", "Weiter", "Zurück", "Abbrechen", "Schließen", "Sitzung geschlossen", "Nur von INFINITE verwaltete Dateien werden geändert. Persönliche Dateien und Daten bleiben erhalten."],
    ["セットアップ", "確認", "進行状況", "完了", "続行", "戻る", "キャンセル", "閉じる", "セッションを終了しました", "INFINITE が管理するファイルだけを変更します。個人ファイルとデータは保持されます。"],
];

fn labels(lang: Lang, removing: bool) -> String {
    let w = WORDS[lang];
    let title = if removing {
        prompt(lang, Msg::Remove)
    } else {
        tr(lang, Msg::Title)
    };
    let values = [
        ("title", title),
        ("setup", w[0]),
        ("review", w[1]),
        ("progress", w[2]),
        ("finish", w[3]),
        ("next", w[4]),
        ("back", w[5]),
        ("cancel", w[6]),
        ("close", w[7]),
        ("closed", w[8]),
        ("preserve", w[9]),
        ("language", tr(lang, Msg::Language)),
        ("target", tr(lang, Msg::Target)),
        ("editor", prompt(lang, Msg::Editor)),
        ("install", prompt(lang, Msg::Install)),
        ("upgrade", prompt(lang, Msg::Upgrade)),
        ("recover", prompt(lang, Msg::Recover)),
        ("remove", prompt(lang, Msg::Remove)),
        ("cancelled", tr(lang, Msg::Cancelled)),
        ("error", tr(lang, Msg::Error)),
    ];
    format!(
        "{{{}}}",
        values
            .iter()
            .map(|(k, v)| format!("{}:{}", q(k), q(v)))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn detected_editors() -> Vec<(&'static str, PathBuf)> {
    let mut found = compatible_editors();
    for name in ["vim", "nvim", "subl", "notepad++", "emacs"] {
        if let Some(path) = editor_candidates(name).into_iter().next() {
            found.push((name, path));
        }
    }
    found
}
fn configuration(root: &Path, lang: Lang, removing: bool, editors: &[(&str, PathBuf)]) -> String {
    let action = mode(root, removing);
    let message = if matches!(action, Mode::Blocked | Mode::Recover) && update::has_lock(root) {
        tr(lang, Msg::Busy)
    } else {
        prompt(lang, action.prompt())
    };
    let languages = LANGUAGES
        .iter()
        .zip(NAMES)
        .map(|(id, name)| format!("[{},{}]", q(id), q(name)))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"root\":{},\"lang\":{},\"mode\":{},\"message\":{},\"removing\":{},\"version\":{},\"labels\":{},\"languages\":[{}],\"editors\":{}}}",
        q(&display_path(root)), q(LANGUAGES[lang]), q(action.key()), q(message),
        removing, q(env!("CARGO_PKG_VERSION")), labels(lang, removing), languages,
        array(editors.iter().map(|(name,_)| *name))
    )
}

struct Job {
    status: &'static str,
    log: Vec<String>,
    progress: u8,
}
type Shared = Arc<Mutex<Job>>;
fn log(job: &Shared, message: impl Into<String>) {
    job.lock()
        .expect("installer state")
        .log
        .push(message.into());
}
fn advance(job: &Shared, progress: u8) {
    let mut state = job.lock().expect("installer state");
    state.progress = state.progress.max(progress.min(100));
}
fn status(job: &Shared) -> String {
    let job = job.lock().expect("installer state");
    format!(
        "{{\"status\":{},\"log\":{},\"progress\":{}}}",
        q(job.status),
        array(&job.log),
        job.progress
    )
}
fn active(job: &Shared) -> bool {
    job.lock().expect("installer state").status == "running"
}

#[derive(Clone)]
struct SetupPayload {
    path: PathBuf,
    external: bool,
}

fn perform(
    root: &Path,
    source: &SetupPayload,
    action: Mode,
    lang: Lang,
    editors: &[(&str, PathBuf)],
    selected_editors: &[String],
    job: &Shared,
) -> Result<(), String> {
    // Revalidate immediately before any mutation. Changing the target or
    // its managed state after review must never silently change the action.
    let root = location::validate(root)?;
    advance(job, 5);
    if mode(&root, action == Mode::Remove) != action {
        return Err(tr(lang, Msg::Busy).into());
    }
    match action {
        Mode::Remove => {
            uninstall(&root, true, lang)?;
            log(job, tr(lang, Msg::Removed));
            advance(job, 100);
            return Ok(());
        }
        Mode::Recover => {
            update::recover(&root)?;
            log(job, tr(lang, Msg::Recovered));
            advance(job, 100);
            return Ok(());
        }
        Mode::Blocked => return Err(tr(lang, Msg::Unmanaged).into()),
        _ => {}
    }
    let bytes = fs::read(&source.path).map_err(|e| e.to_string())?;
    let records = payload(if source.external {
        &bytes
    } else {
        embedded(&bytes)?
    })?;
    advance(job, 15);
    log(
        job,
        format!("{}: {}", tr(lang, Msg::Target), display_path(&root)),
    );
    if action == Mode::Upgrade {
        update::upgrade(&root, &records, lang)?;
        log(job, tr(lang, Msg::Upgraded));
    } else {
        install_files(&root, &records, lang)?;
        log(job, tr(lang, Msg::Done));
    }
    advance(job, 65);
    if let Err(error) = location::remember(&root) {
        log(job, format!("{}: {error}", tr(lang, Msg::StateFail)));
    }
    match infinite::state::StatePaths::discover().and_then(|paths| paths.initialize()) {
        Ok(paths) => {
            for (msg, path) in [
                (Msg::State, paths.root),
                (Msg::Cache, paths.cache),
                (Msg::Dumps, paths.crashdumps),
            ] {
                log(job, format!("{}: {}", tr(lang, msg), display_path(&path)));
            }
        }
        Err(error) => log(job, format!("{}: {error}", tr(lang, Msg::StateFail))),
    }
    advance(job, 75);
    if let Err(error) = configure_path(&root, false, lang) {
        log(job, format!("{}: {error}", tr(lang, Msg::PathFail)));
    }
    advance(job, 80);
    if !selected_editors.is_empty() {
        let mut completed = 0usize;
        match extensions::registry(&root) {
            Ok(registry) => {
                for (name, path) in editors {
                    if !selected_editors.iter().any(|n| n.as_str() == *name) {
                        continue;
                    }
                    log(job, format!("{}: {name}", tr(lang, Msg::Detect)));
                    let result = registry
                        .get(*name)
                        .ok_or_else(|| "Missing pinned extension".to_owned())
                        .and_then(|entry| {
                            extensions::download(entry, lang).map(|path| (entry, path))
                        });
                    match result {
                        Ok((entry, file)) if entry.kind == "vsix" => {
                            log(
                                job,
                                format!(
                                    "{}: {name}",
                                    tr(
                                        lang,
                                        if install_extension(path, &file) {
                                            Msg::ExtensionOk
                                        } else {
                                            Msg::ExtensionFail
                                        }
                                    )
                                ),
                            );
                        }
                        Ok((_, file)) => log(
                            job,
                            format!(
                                "{}: {}",
                                extensions::manual_ready(lang),
                                display_path(&file)
                            ),
                        ),
                        Err(error) => log(
                            job,
                            format!("{}: {name}: {error}", tr(lang, Msg::ExtensionFail)),
                        ),
                    }
                    completed += 1;
                    advance(job, 80 + (19 * completed / selected_editors.len()) as u8);
                }
            }
            Err(error) => log(job, format!("{}: {error}", tr(lang, Msg::ExtensionFail))),
        }
    }
    advance(job, 100);
    Ok(())
}

fn capability() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    #[cfg(unix)]
    {
        use std::io::Read;
        fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut bytes))
            .map_err(|e| e.to_string())?;
    }
    #[cfg(windows)]
    {
        #[link(name = "bcrypt")]
        extern "system" {
            fn BCryptGenRandom(
                algorithm: *mut std::ffi::c_void,
                buffer: *mut u8,
                length: u32,
                flags: u32,
            ) -> i32;
        }
        if unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                bytes.as_mut_ptr(),
                bytes.len() as u32,
                2,
            )
        } != 0
        {
            return Err("Failed to generate setup session capability".into());
        }
    }
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(windows)]
fn launch(url: &str) -> Result<(), String> {
    use std::ffi::c_void;
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut c_void,
            verb: *const u16,
            file: *const u16,
            params: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetConsoleWindow() -> *mut c_void;
        fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(hwnd: *mut c_void, command: i32) -> i32;
    }
    let wide = |s: &str| {
        s.encode_utf16()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>()
    };
    let verb = wide("open");
    let file = wide(url);
    let edge = ["ProgramFiles(x86)", "ProgramFiles"]
        .iter()
        .filter_map(env::var_os)
        .map(|base| PathBuf::from(base).join("Microsoft/Edge/Application/msedge.exe"))
        .find(|path| path.is_file());
    let app_opened = edge.is_some_and(|path| {
        Command::new(path)
            .arg(format!("--app={url}"))
            .stdin(process::Stdio::null())
            .stdout(process::Stdio::null())
            .stderr(process::Stdio::null())
            .spawn()
            .is_ok()
    });
    if !app_opened
        && unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            )
        } <= 32
    {
        return Err("Cannot open the local setup window".into());
    }
    // Hide only a console owned exclusively by the installer; never hide a
    // terminal opened by the user or a terminal hosting another process.
    let mut pids = [0u32; 2];
    unsafe {
        if GetConsoleProcessList(pids.as_mut_ptr(), 2) == 1 {
            let window = GetConsoleWindow();
            if !window.is_null() {
                ShowWindow(window, 0);
            }
        }
    }
    Ok(())
}
#[cfg(not(windows))]
fn launch(url: &str) -> Result<(), String> {
    let opener = if cfg!(target_os = "macos") {
        "/usr/bin/open"
    } else {
        "xdg-open"
    };
    Command::new(opener)
        .arg(url)
        .stdin(process::Stdio::null())
        .stdout(process::Stdio::null())
        .stderr(process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
fn launch_remove_worker(
    current: &Path,
    root: &Path,
    lang: Lang,
    no_open: bool,
    web: bool,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let folder = env::temp_dir().join(format!("infinite-gui-remove-{}", capability()?));
    fs::create_dir(&folder).map_err(|e| e.to_string())?;
    let executable = folder.join("uninstall-gui.exe");
    fs::copy(current, &executable).map_err(|e| e.to_string())?;
    let mut cmd = Command::new(executable);
    cmd.current_dir(folder)
        .args(["--gui-uninstall-worker", "--lang", LANGUAGES[lang], "--dir"])
        .arg(root)
        .creation_flags(0x08000000);
    if no_open {
        cmd.arg("--no-open");
    }
    if web {
        cmd.arg("--web-gui");
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

fn json_error(code: u16, error: &str) -> (u16, &'static str, String, bool) {
    (code, JSON, format!("{{\"error\":{}}}", q(error)), false)
}
fn ok(body: String) -> (u16, &'static str, String, bool) {
    (200, JSON, body, false)
}

pub fn run(args: &[String]) -> Result<(), String> {
    let current = env::current_exe().map_err(|e| e.to_string())?;
    let worker = args
        .first()
        .is_some_and(|arg| arg == "--gui-uninstall-worker");
    let removing = worker || current.file_stem().is_some_and(|name| name == "uninstall");
    let mut root = if removing && !worker {
        location::validate(current.parent().ok_or("Missing install directory")?)?
    } else {
        location::default_root()?
    };
    let mut lang =
        update::existing_language(&root).unwrap_or_else(|| locale_index(&os_locale()).unwrap_or(0));
    let mut no_open = false;
    let mut web = false;
    let mut smoke = false;
    let mut describe = false;
    let mut payload_path = None;
    let mut index = if args
        .first()
        .is_some_and(|arg| matches!(arg.as_str(), "--gui" | "--gui-uninstall-worker"))
    {
        1
    } else {
        0
    };
    let mut explicit_root = false;
    while index < args.len() {
        match args[index].as_str() {
            "--no-open" => { no_open=true; web=true; }, // compatibility API automation
            "--web-gui" => web=true,
            "--native-smoke" => smoke=true,
            "--native-describe" => describe=true,
            "--gui" if !worker => {}
            "--payload" if !removing && payload_path.is_none() && index + 1 < args.len() => {
                index += 1;
                payload_path = Some(PathBuf::from(&args[index]));
            }
            "--lang" if index + 1 < args.len() => {
                index += 1;
                lang = locale_index(&args[index]).ok_or("Unsupported language")?;
            }
            "--dir" if index + 1 < args.len() => {
                index += 1;
                let path = location::validate(Path::new(&args[index]))?;
                if removing && !worker && path != root {
                    return Err("Uninstaller cannot select another installation".into());
                }
                root = path;
                explicit_root = true;
            }
            _ => return Err("Usage: setup --gui [--lang CODE] [--dir PATH] [--native-smoke|--native-describe|--web-gui|--no-open]".into()),
        }
        index += 1;
    }
    if worker && !explicit_root {
        return Err("Removal worker requires its root".into());
    }
    #[cfg(windows)]
    if removing && !worker && !smoke && !describe {
        return launch_remove_worker(&current, &root, lang, no_open, web);
    }
    let source = SetupPayload {
        external: payload_path.is_some(),
        path: payload_path.unwrap_or(current),
    };
    if smoke || describe || !web {
        return native_wizard::run(source, root, lang, removing, smoke, describe);
    }
    let removal_root = root.clone();
    let editors = detected_editors();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| e.to_string())?;
    let token = capability()?;
    let url = format!(
        "http://{}/#{}",
        listener.local_addr().map_err(|e| e.to_string())?,
        token
    );
    if no_open {
        println!("{url}");
        io::stdout().flush().map_err(|e| e.to_string())?;
    } else {
        launch(&url)?;
    }
    let job = Arc::new(Mutex::new(Job {
        status: "idle",
        log: Vec::new(),
        progress: 0,
    }));
    let activity = job.clone();
    infinite::http::serve_installer_control(
        listener,
        &token,
        move |method, path, body| match (method, path) {
            ("GET", "/") => (200, "text/html; charset=utf-8", HTML.into(), false),
            ("GET", "/infinite.css") => (200, "text/css; charset=utf-8", UI_CSS.into(), false),
            ("GET", "/setup.css") => (200, "text/css; charset=utf-8", CSS.into(), false),
            ("GET", "/setup.js") => (
                200,
                "application/javascript; charset=utf-8",
                JS.into(),
                false,
            ),
            ("GET", "/controls.js") => (
                200,
                "application/javascript; charset=utf-8",
                UI_JS.into(),
                false,
            ),
            ("GET", "/brand/vscode.svg") => (
                200,
                "image/svg+xml",
                include_str!("../../../page/assets/brands/editor-vscode.svg").into(),
                false,
            ),
            ("GET", "/brand/cursor.svg") => (
                200,
                "image/svg+xml",
                include_str!("../../../page/assets/brands/editor-cursor.svg").into(),
                false,
            ),
            ("GET", "/brand/vscodium.svg") => (
                200,
                "image/svg+xml",
                include_str!("../../../page/assets/brands/editor-vscodium.svg").into(),
                false,
            ),
            ("GET", "/brand/sublimetext.svg") => (
                200,
                "image/svg+xml",
                include_str!("../../../page/assets/brands/editor-sublimetext.svg").into(),
                false,
            ),
            ("GET", "/brand/vim.svg") => (
                200,
                "image/svg+xml",
                include_str!("../../../page/assets/brands/editor-vim.svg").into(),
                false,
            ),
            ("GET", "/brand/neovim.svg") => (
                200,
                "image/svg+xml",
                include_str!("../../../page/assets/brands/editor-neovim.svg").into(),
                false,
            ),
            ("GET", "/brand/emacs.svg") => (
                200,
                "image/svg+xml",
                include_str!("../../../page/assets/brands/editor-emacs.svg").into(),
                false,
            ),
            ("GET", "/brand/notepadplusplus.svg") => (
                200,
                "image/svg+xml",
                include_str!("../../../page/assets/brands/editor-notepadplusplus.svg").into(),
                false,
            ),
            ("GET", "/brand/licenses") => (
                200,
                "text/plain; charset=utf-8",
                concat!(
                    include_str!("../../../page/assets/brands/README.md"),
                    "\n",
                    include_str!("../../../page/assets/brands/DEVICON-LICENSE.txt"),
                    "\n",
                    include_str!("../../../page/assets/brands/SIMPLE-ICONS-CC0.md")
                )
                .into(),
                false,
            ),
            ("GET", "/config") => ok(configuration(&root, lang, removing, &editors)),
            ("GET", "/status") => ok(status(&job)),
            ("POST", "/inspect") => {
                if job.lock().expect("installer state").status != "idle" {
                    return json_error(400, tr(lang, Msg::Busy));
                }
                let Some((language, path)) = body.split_once('\n') else {
                    return json_error(400, "Invalid setup selection");
                };
                let Some(new_lang) = locale_index(language) else {
                    return json_error(400, "Unsupported language");
                };
                let new_root = match location::validate(Path::new(path)) {
                    Ok(value) => value,
                    Err(e) => return json_error(400, &e),
                };
                if removing && new_root != removal_root {
                    return json_error(403, "Uninstaller cannot select another installation");
                }
                root = new_root;
                lang = new_lang;
                ok(configuration(&root, lang, removing, &editors))
            }
            ("POST", "/start") => {
                let parts: Vec<_> = body.split('\n').collect();
                let [language, requested, path, selected] = parts.as_slice() else {
                    return json_error(400, "Invalid setup action");
                };
                let action = mode(&root, removing);
                let names: Vec<String> = selected
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
                let valid = location::validate(Path::new(path)).is_ok_and(|p| p == root);
                if *language != LANGUAGES[lang]
                    || *requested != action.key()
                    || !valid
                    || action == Mode::Blocked
                    || names
                        .iter()
                        .any(|n| !editors.iter().any(|(name, _)| n.as_str() == *name))
                    || names.len() > 8
                    || (!names.is_empty() && !matches!(action, Mode::Install | Mode::Upgrade))
                {
                    return json_error(400, "Setup selection changed; review again");
                }
                {
                    let mut state = job.lock().expect("installer state");
                    if state.status != "idle" {
                        return json_error(400, tr(lang, Msg::Busy));
                    }
                    state.status = "running";
                    state.log.push(prompt(lang, action.prompt()).into());
                }
                let (root, source, editors, job) =
                    (root.clone(), source.clone(), editors.clone(), job.clone());
                std::thread::spawn(move || {
                    let result = perform(&root, &source, action, lang, &editors, &names, &job);
                    let mut state = job.lock().expect("installer state");
                    state.status = if result.is_ok() { "success" } else { "error" };
                    if let Err(error) = result {
                        state.log.push(format!("{}: {error}", tr(lang, Msg::Error)));
                    }
                });
                ok("{\"accepted\":true}".into())
            }
            ("POST", "/close") if !active(&job) => (200, JSON, "{\"closed\":true}".into(), true),
            _ => json_error(404, "Unknown setup action"),
        },
        move || active(&activity),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graphical_labels_and_capability() {
        let value = capability().unwrap();
        assert_eq!(value.len(), 64);
        assert_ne!(value, capability().unwrap());
        for lang in 0..LANGUAGES.len() {
            let data = labels(lang, false);
            assert!(data.contains("\"preserve\""));
            assert!(data.contains("\"upgrade\""));
        }
    }
}
