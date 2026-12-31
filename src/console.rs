//! TTY-only terminal status. Plain logs/pipes never receive animation or ANSI.
use std::io::{self, IsTerminal, Write};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub fn enabled() -> bool {
    io::stderr().is_terminal()
        && std::env::var_os("NO_COLOR").is_none()
        && std::env::var("TERM").as_deref() != Ok("dumb")
        && ansi()
}

#[cfg(not(windows))]
fn ansi() -> bool {
    true
}

#[cfg(windows)]
fn ansi() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(which: u32) -> *mut std::ffi::c_void;
        fn GetConsoleMode(handle: *mut std::ffi::c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: *mut std::ffi::c_void, mode: u32) -> i32;
    }
    let mut mode = 0;
    // Console output mode only, no input mode changes.
    unsafe {
        let handle = GetStdHandle((-12i32) as u32);
        GetConsoleMode(handle, &mut mode) != 0 && SetConsoleMode(handle, mode | 4) != 0
    }
}

pub struct Progress {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    label: String,
}
impl Progress {
    pub fn start(label: &str) -> Self {
        let label = label
            .chars()
            .filter(|ch| !ch.is_control())
            .take(180)
            .collect::<String>();
        let stop = Arc::new(AtomicBool::new(false));
        let worker = if enabled() {
            let running = Arc::clone(&stop);
            let text = label.clone();
            Some(thread::spawn(move || {
                let frames = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
                for frame in frames.iter().cycle() {
                    if running.load(Ordering::Relaxed) {
                        break;
                    }
                    let mut stderr = io::stderr().lock();
                    let _ = write!(stderr, "\r\x1b[36m{frame}\x1b[0m {text}\x1b[K");
                    let _ = stderr.flush();
                    drop(stderr);
                    thread::sleep(Duration::from_millis(85));
                }
            }))
        } else {
            None
        };
        Self {
            stop,
            worker,
            label,
        }
    }
    pub fn finish(mut self, ok: bool) {
        self.close();
        if enabled() {
            eprintln!(
                "\x1b[{}m{}\x1b[0m {}",
                if ok { "32" } else { "31" },
                if ok { "✓" } else { "×" },
                self.label
            );
        } else {
            eprintln!("{} {}", if ok { "[OK]" } else { "[!]" }, self.label);
        }
    }
    fn close(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
            let _ = write!(io::stderr(), "\r\x1b[K");
        }
    }
}
impl Drop for Progress {
    fn drop(&mut self) {
        self.close();
    }
}

/// Completed stages are reported, never guessed time-based percentages.
pub struct BuildStages {
    total: usize,
    completed: usize,
    success: bool,
    started: std::time::Instant,
}
impl BuildStages {
    pub fn new(total: usize) -> Self {
        eprintln!("[build 0/{total}] Starting");
        Self {
            total,
            completed: 0,
            success: false,
            started: std::time::Instant::now(),
        }
    }
    pub fn done(&mut self, label: &str) {
        self.completed += 1;
        eprintln!(
            "[build {}/{}] {} ({:.2}s)",
            self.completed,
            self.total,
            label,
            self.started.elapsed().as_secs_f64()
        );
        if self.completed == self.total {
            self.success = true;
        }
    }
}
impl Drop for BuildStages {
    fn drop(&mut self) {
        if !self.success {
            eprintln!(
                "[build {}/{}] Stopped before completion",
                self.completed, self.total
            );
        }
    }
}
