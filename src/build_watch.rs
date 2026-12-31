//! Monitor only our own compiler child; never infer temperature from load or
//! kill unrelated processes. A prolonged silent phase is not proof of a hang.
use std::{
    fs::{self, File},
    io::{IsTerminal, Read},
    path::Path,
    process::{Child, Command, ExitStatus, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

const SILENCE: Duration = Duration::from_secs(90);
const POLL: Duration = Duration::from_millis(100);
const LOG_LIMIT: u64 = 1_048_576;

fn interactive() -> bool {
    std::io::stderr().is_terminal()
        && std::env::var("INFINITE_BUILD_WATCH").as_deref() != Ok("off")
        && (!cfg!(target_os = "linux")
            || std::env::var_os("DISPLAY").is_some()
            || std::env::var_os("WAYLAND_DISPLAY").is_some())
}
fn prompt() -> std::io::Result<Child> {
    let mut child = Command::new(std::env::current_exe()?);
    child
        .arg("__build-wait-dialog")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        child.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    child.spawn()
}
fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}
fn read_log(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut reader = File::open(path)?.take(LOG_LIMIT);
    let mut data = Vec::new();
    reader.read_to_end(&mut data)?;
    if fs::metadata(path)?.len() > LOG_LIMIT {
        data.extend_from_slice(b"\n[INFINITE: compiler log truncated]\n");
    }
    Ok(data)
}

/// A confirmation process is separate from the compiler and main build loop.
/// Closing/ignoring the prompt defaults to continuing, not cancellation.
fn monitor(
    child: &mut Child,
    paths: &[&Path],
    ask: bool,
    silence: Duration,
    poll: Duration,
    mut spawn_prompt: impl FnMut() -> std::io::Result<Child>,
) -> Result<ExitStatus, String> {
    let mut last_output = Instant::now();
    let mut bytes = 0;
    let mut dialog: Option<Child> = None;
    let result = (|| loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Ok(status);
        }
        let next: u64 = paths
            .iter()
            .map(|p| fs::metadata(p).map_or(0, |m| m.len()))
            .sum();
        if next != bytes {
            bytes = next;
            last_output = Instant::now();
        }
        if let Some(window) = dialog.as_mut() {
            if let Some(status) = window.try_wait().map_err(|e| e.to_string())? {
                dialog = None;
                last_output = Instant::now();
                // Only the explicit Cancel button returns 42.
                if status.code() == Some(42) {
                    stop(child);
                    return Err("Build cancelled by user; compiler stopped".into());
                }
            }
        } else if ask && last_output.elapsed() >= silence {
            last_output = Instant::now();
            eprintln!(
                "[build] Compiler has not emitted output recently; asking whether to keep waiting."
            );
            match spawn_prompt() {
                Ok(window) => dialog = Some(window),
                Err(e) => {
                    eprintln!("[build] Confirmation window unavailable ({e}); continuing safely.")
                }
            }
        }
        thread::sleep(poll);
    })();
    if let Some(mut window) = dialog {
        stop(&mut window);
    }
    if result.is_err() {
        stop(child);
    }
    result
}

pub fn run(command: &mut Command, workspace: &Path) -> Result<Output, String> {
    let stdout = workspace.join("compiler.stdout");
    let stderr = workspace.join("compiler.stderr");
    let mut child = command
        .stdout(File::create(&stdout).map_err(|e| e.to_string())?)
        .stderr(File::create(&stderr).map_err(|e| e.to_string())?)
        .spawn()
        .map_err(|e| format!("start rustc (install a host Rust toolchain): {e}"))?;
    let status = monitor(
        &mut child,
        &[&stdout, &stderr],
        interactive(),
        SILENCE,
        POLL,
        prompt,
    )?;
    Ok(Output {
        status,
        stdout: read_log(&stdout).map_err(|e| e.to_string())?,
        stderr: read_log(&stderr).map_err(|e| e.to_string())?,
    })
}

/// Internal native prompt; no privileged operation is performed here.
pub fn ask_cancel() -> Result<bool, String> {
    use crate::{
        ast::Type,
        native_ui::Form,
        ui_config::Window,
        ui_core::{Event, Session},
        value::Value,
    };
    let lang = std::env::var("INFINITE_LANG")
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_default();
    let (title, message, keep, cancel) = if lang.starts_with("uz") {
        ("Yig‘ish jarayoni cho‘zildi","Kompilyator hali javob bermadi. Bu qotib qolganini anglatmaydi. Yig‘ishni davom ettirasizmi yoki shu kompilyatorni yopishga ruxsat berasizmi?","Kutishni davom ettirish","Yig‘ishni bekor qilish")
    } else if lang.starts_with("ru") {
        ("Сборка занимает больше времени","Компилятор пока не вывел новых сообщений. Это не доказывает зависание. Продолжить ожидание или остановить этот компилятор?","Продолжить ожидание","Отменить сборку")
    } else {
        ("Build is taking longer","The compiler has not emitted new output. This does not prove that it is frozen. Allow more time, or cancel this compiler process?","Keep waiting","Cancel build")
    };
    let events = vec![
        Event {
            id: "keep".into(),
            handler: "keep".into(),
            input: Type::Bool,
            label: keep.into(),
        },
        Event {
            id: "cancel".into(),
            handler: "cancel".into(),
            input: Type::Bool,
            label: cancel.into(),
        },
    ];
    let tree=format!("INFINITE-UI 1\nheading\t{title}\ncard\ntext\t{message}\nend\nrow\nbutton\tkeep\tprimary\nbutton\tcancel\tdanger\nend");
    let session = Session::with_invoker(Value::Bool(false), "view", events, true, move |_, _| {
        Ok(Value::String(tree.clone().into()))
    })?;
    let form = Form::with_window(
        &session,
        &Window {
            title: title.into(),
            width: 560,
            dark: true,
            ..Window::default()
        },
        "",
    )?;
    Ok(matches!(
        crate::native_ui::present_form(&form, false)?,
        Some((1, _))
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn shell(script: &str) -> Command {
        #[cfg(windows)]
        let mut c = Command::new("cmd.exe");
        #[cfg(not(windows))]
        let mut c = Command::new("sh");
        #[cfg(windows)]
        c.args(["/C", script]);
        #[cfg(not(windows))]
        c.args(["-c", script]);
        c
    }
    #[test]
    fn explicit_cancel_is_the_only_kill_decision() {
        // Long-lived shell task, with a separate simulated decision process.
        let task = if cfg!(windows) {
            "ping -n 30 127.0.0.1 >nul"
        } else {
            "sleep 30"
        };
        let decision = if cfg!(windows) {
            "exit /b 42"
        } else {
            "exit 42"
        };
        let mut child = shell(task).spawn().unwrap();
        let result = monitor(
            &mut child,
            &[],
            true,
            Duration::ZERO,
            Duration::from_millis(20),
            || shell(decision).spawn(),
        );
        assert!(result.unwrap_err().contains("cancelled by user"));
        assert!(child.try_wait().unwrap().is_some());
    }
    #[test]
    fn ordinary_exit_never_requires_permission() {
        let script = if cfg!(windows) { "exit /b 0" } else { "exit 0" };
        let mut child = shell(script).spawn().unwrap();
        let status = monitor(
            &mut child,
            &[],
            false,
            Duration::ZERO,
            Duration::from_millis(20),
            || panic!("unexpected prompt"),
        )
        .unwrap();
        assert!(status.success());
    }
}
