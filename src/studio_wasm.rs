// Browser-only entry point. No OS, HTTP, FFI or filesystem adapters.
#![allow(dead_code, unused_imports)]
mod ast;
mod backend;
mod checker;
mod collections;
mod ir;
mod lexer;
#[path = "bundled.rs"]
mod libraries;
mod monomorphize;
mod namespace;
mod native_ui;
mod numeric;
mod optimizer;
mod parser;
mod primitives;
mod stdlib;
mod ui_config;
mod ui_core;
mod ui_infer;
mod ui_layout;
mod ui_session;
#[path = "../uilibs/native-theme.rs"]
mod ui_theme;
mod value;
mod vm;
mod web;

use std::cell::RefCell;
thread_local! {
    static INPUT: RefCell<Vec<u8>> = const {RefCell::new(Vec::new())};
    static OUTPUT: RefCell<Vec<u8>> = const {RefCell::new(Vec::new())};
    static APP: RefCell<Option<ui_core::Session>> = const {RefCell::new(None)};
}

#[no_mangle]
pub extern "C" fn input(size: usize) -> *mut u8 {
    if size > 1_048_576 {
        return std::ptr::null_mut();
    }
    INPUT.with_borrow_mut(|buf| {
        buf.resize(size, 0);
        buf.as_mut_ptr()
    })
}

fn run(message: &str) -> Result<String, String> {
    let (op, body) = message.split_once('\0').ok_or("Missing command")?;
    match op {
        "config" => {
            if let Some(config) = ui_infer::embedded(body)? {
                return Ok(config);
            }
            let module = ir::compile(body).map_err(|e| e.to_string())?;
            ui_infer::infer(&module, None)
        }
        "run" => {
            let module = ir::compile(body).map_err(|e| e.to_string())?;
            vm::execute(&module).map_err(|e| e.to_string())
        }
        "open" => {
            let (settings, source) = body.split_once('\0').ok_or("Missing source")?;
            let cfg = ui_config::parse(settings)?;
            let app = ui_core::Session::with_layout(source, cfg.state, &cfg.view, cfg.events, true)?;
            let tree = app.text().to_owned();
            APP.set(Some(app));
            Ok(tree)
        }
        "layout" => {
            let (width, settings) = body.split_once('\0').ok_or("Missing settings")?;
            let mut window = ui_config::parse(settings)?.window;
            window.width = width.parse().map_err(|_| "Invalid preview width")?;
            APP.with_borrow(|slot| {
                let app = slot.as_ref().ok_or("No active app")?;
                let form = native_ui::Form::with_window(app, &window, "")?;
                // Integer arrays only. Text and event data stay in the checked tree.
                Ok(format!("[{},{:?}]", form.height, form.boxes))
            })
        }
        "event" => {
            let (id, value) = body.split_once('\0').ok_or("Missing value")?;
            APP.with_borrow_mut(|slot| {
                let app = slot.as_mut().ok_or("No active app")?;
                app.dispatch(id, value)?;
                Ok(app.text().to_owned())
            })
        }
        _ => Err("Unknown command".into()),
    }
}

#[no_mangle]
pub extern "C" fn execute() -> usize {
    let result = INPUT.with_borrow(|bytes| {
        let message = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        run(message)
    });
    let response = match result {
        Ok(text) => format!("+{text}"),
        Err(error) => format!("-{error}"),
    };
    let size = response.len();
    OUTPUT.set(response.into_bytes());
    size
}

#[no_mangle]
pub extern "C" fn output() -> *const u8 {
    OUTPUT.with_borrow(|bytes| bytes.as_ptr())
}
