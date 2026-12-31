//! Native Win32 controls. All widgets and messages stay on the CLI main
//! thread. Event values are returned to the checked Session, not executed.
use super::{Form, Kind, Result};
use std::{cell::Cell, ffi::c_void, ptr::null_mut};
type H = *mut c_void;
type Proc = unsafe extern "system" fn(H, u32, usize, isize) -> isize;
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
struct Msg {
    hwnd: H,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: Point,
    private: u32,
}
#[repr(C)]
struct WndClass {
    style: u32,
    proc: Option<Proc>,
    cls_extra: i32,
    wnd_extra: i32,
    instance: H,
    icon: H,
    cursor: H,
    background: H,
    menu: *const u16,
    class: *const u16,
}
#[repr(C)]
struct Common {
    size: u32,
    classes: u32,
}
#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        menu: H,
        instance: H,
        param: H,
    ) -> H;
    fn DefWindowProcW(hwnd: H, msg: u32, w: usize, l: isize) -> isize;
    fn ShowWindow(hwnd: H, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: H) -> i32;
    fn DestroyWindow(hwnd: H) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: H, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn IsDialogMessageW(hwnd: H, msg: *mut Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn GetWindowTextLengthW(hwnd: H) -> i32;
    fn GetWindowTextW(hwnd: H, buf: *mut u16, n: i32) -> i32;
    fn SendMessageW(hwnd: H, msg: u32, w: usize, l: isize) -> isize;
    fn SetFocus(hwnd: H) -> H;
    fn SetScrollRange(hwnd: H, bar: i32, min: i32, max: i32, redraw: i32) -> i32;
    fn SetScrollPos(hwnd: H, bar: i32, pos: i32, redraw: i32) -> i32;
    fn ScrollWindowEx(
        hwnd: H,
        dx: i32,
        dy: i32,
        scroll: H,
        clip: H,
        region: H,
        rect: H,
        flags: u32,
    ) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> H;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn GetStockObject(i: i32) -> H;
}
#[link(name = "comctl32")]
unsafe extern "system" {
    fn InitCommonControlsEx(c: *const Common) -> i32;
}
thread_local! {
    static RESPONSE: Cell<i32> = const { Cell::new(-1) };
    static SCROLL: Cell<(i32,i32)> = const { Cell::new((0,0)) };
    static CLASS_READY: Cell<bool> = const { Cell::new(false) };
}
fn wide(s: &str) -> Vec<u16> {
    s.replace('\0', "�")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect()
}
unsafe extern "system" fn wndproc(hwnd: H, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        0x0111 if (1000..1032).contains(&(w & 0xffff)) && w >> 16 == 0 => {
            RESPONSE.with(|r| r.set((w & 0xffff) as i32 - 1000));
            unsafe {
                PostQuitMessage(0);
            }
            0
        }
        0x0010 => {
            RESPONSE.with(|r| r.set(-1));
            unsafe {
                PostQuitMessage(0);
            }
            0
        }
        0x0115 | 0x020a => {
            SCROLL.with(|s| {
                let (old, max) = s.get();
                let next = if msg == 0x020a {
                    old - ((w >> 16) as i16 as i32) / 120 * 48
                } else {
                    match w & 0xffff {
                        0 => old - 24,
                        1 => old + 24,
                        2 => old - 240,
                        3 => old + 240,
                        4 | 5 => (w >> 16) as i32,
                        6 => 0,
                        7 => max,
                        _ => old,
                    }
                }
                .clamp(0, max);
                if next != old {
                    s.set((next, max));
                    unsafe {
                        ScrollWindowEx(
                            hwnd,
                            0,
                            old - next,
                            null_mut(),
                            null_mut(),
                            null_mut(),
                            null_mut(),
                            0x0001 | 0x0002 | 0x0004,
                        );
                        SetScrollPos(hwnd, 1, next, 1);
                    }
                }
            });
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}

pub fn present(form: &Form, smoke: bool) -> Result<Option<(usize, String)>> {
    // All handles are valid only while the parent exists. No guest-supplied
    // pointer, message number, HWND or OS command is accepted.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class = wide("InfiniteNativeFormV1");
        CLASS_READY.with(|ready| -> Result<()> {
            if !ready.get() {
                let c = WndClass {
                    style: 0,
                    proc: Some(wndproc),
                    cls_extra: 0,
                    wnd_extra: 0,
                    instance,
                    icon: null_mut(),
                    cursor: null_mut(),
                    background: 6usize as H,
                    menu: std::ptr::null(),
                    class: class.as_ptr(),
                };
                if RegisterClassW(&c) == 0 {
                    return Err("cannot register INFINITE native window".into());
                }
                ready.set(true);
            }
            Ok(())
        })?;
        let cc = Common {
            size: std::mem::size_of::<Common>() as u32,
            classes: 0x20,
        };
        if InitCommonControlsEx(&cc) == 0 {
            return Err("cannot initialize native common controls".into());
        }
        RESPONSE.with(|r| r.set(-1));
        let viewport = form.height.clamp(240, 650);
        let max_scroll = (form.height - viewport).max(0);
        SCROLL.with(|s| s.set((0, max_scroll)));
        // Caption, system menu and vertical scrolling. Desktop
        // layout is sized by the caller; no unimplemented resize promise.
        let title = wide("INFINITE");
        let window = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            0x00c80000 | 0x00200000,
            0x80000000u32 as i32,
            0x80000000u32 as i32,
            form.width + 40,
            viewport + 48,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if window.is_null() {
            return Err("cannot create INFINITE native window".into());
        }
        let result = (|| {
            SetScrollRange(window, 1, 0, max_scroll, 1);
            let font = GetStockObject(17); // DEFAULT_GUI_FONT
            let mut entries = vec![null_mut(); form.actions.len()];
            for c in &form.controls {
                let (class_name, style, ex, id) = match c.kind {
                    Kind::Heading | Kind::Label | Kind::Badge => ("STATIC", 0x0080, 0, 0),
                    Kind::Divider => ("STATIC", 0x0010, 0, 0),
                    Kind::Progress(_) => ("msctls_progress32", 0, 0, 0),
                    Kind::Input(index) => ("EDIT", 0x00010080, 0x200, 2000 + index),
                    Kind::Button(index) => ("BUTTON", 0x00010000, 0, 1000 + index),
                };
                let class_name = wide(class_name);
                let label = wide(&c.text);
                let child = CreateWindowExW(
                    ex,
                    class_name.as_ptr(),
                    label.as_ptr(),
                    style | 0x50000000,
                    c.x,
                    c.y,
                    c.w,
                    c.h,
                    window,
                    id as H,
                    instance,
                    null_mut(),
                );
                if child.is_null() {
                    return Err("cannot create a native Win32 widget".into());
                }
                SendMessageW(child, 0x0030, font as usize, 1);
                match c.kind {
                    Kind::Input(index) => {
                        SendMessageW(child, 0x00c5, 4096, 0);
                        entries[index] = child;
                    }
                    Kind::Progress(n) => {
                        SendMessageW(child, 0x0402, n as usize, 0);
                    }
                    _ => {}
                }
            }
            ShowWindow(window, 5);
            UpdateWindow(window);
            if let Some(entry) = entries.first() {
                if !entry.is_null() {
                    SetFocus(*entry);
                }
            }
            if smoke {
                return Ok(None);
            }
            let mut msg = std::mem::zeroed::<Msg>();
            loop {
                let status = GetMessageW(&mut msg, null_mut(), 0, 0);
                if status < 0 {
                    return Err("Win32 native message loop failed".into());
                }
                if status == 0 {
                    break;
                }
                if IsDialogMessageW(window, &mut msg) == 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            let response = RESPONSE.with(Cell::get);
            if response < 0 {
                return Ok(None);
            }
            let index = response as usize;
            let entry = *entries.get(index).ok_or("invalid Win32 response")?;
            if entry.is_null() {
                return Err("missing native input".into());
            }
            let length = GetWindowTextLengthW(entry);
            if !(0..=4096).contains(&length) {
                return Err("native input limit exceeded".into());
            }
            let mut buffer = vec![0u16; length as usize + 1];
            let n = GetWindowTextW(entry, buffer.as_mut_ptr(), length + 1);
            if n < 0 {
                return Err("cannot read native input".into());
            }
            Ok(Some((
                index,
                String::from_utf16(&buffer[..n as usize])
                    .map_err(|_| "invalid UTF-16 native input")?,
            )))
        })();
        DestroyWindow(window);
        result
    }
}
