//! Native Win32 controls. All widgets and messages stay on the CLI main
//! thread. Event values are returned to the checked Session, not executed.
use super::{can_reuse, smoke_action, Control, Form, Kind, React, Result, Surface, CLOSE, TICK};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    ptr::null_mut,
};
type H = *mut c_void;
use crate::ui_theme::{Color, Palette, Variant};
#[repr(C)]
#[derive(Default)]
struct SystemTime {
    year: u16,
    month: u16,
    weekday: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    millis: u16,
}
#[repr(C)]
struct ChooseColor {
    size: u32,
    owner: H,
    instance: H,
    result: u32,
    custom: *mut u32,
    flags: u32,
    data: isize,
    hook: H,
    template: *const u16,
}
#[link(name = "comdlg32")]
unsafe extern "system" {
    fn ChooseColorW(config: *mut ChooseColor) -> i32;
}
#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
struct DrawItem {
    control_type: u32,
    id: u32,
    item: u32,
    action: u32,
    state: u32,
    hwnd: H,
    dc: H,
    rect: Rect,
    data: usize,
}
#[derive(Clone, Copy)]
struct Paint {
    bg: H,
    surface: H,
    title: H,
    text: u32,
    surface_color: u32,
    title_text: u32,
    title_color: u32,
    muted: u32,
    raised: H,
    raised_color: u32,
    accent: u32,
    on_accent: u32,
    radius: i32,
}
#[derive(Clone, Copy)]
struct Chrome {
    parent: H,
    content: H,
    title: H,
    controls: [H; 3],
    height: i32,
    body_height: i32,
}
fn rgb(c: Color) -> u32 {
    u32::from(c.0) | (u32::from(c.1) << 8) | (u32::from(c.2) << 16)
}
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
    fn GetClientRect(hwnd: H, rect: *mut Rect) -> i32;
    fn SetTimer(hwnd: H, id: usize, interval: u32, callback: *const c_void) -> usize;
    fn KillTimer(hwnd: H, id: usize) -> i32;
    fn ScreenToClient(hwnd: H, point: *mut Point) -> i32;
    fn MoveWindow(hwnd: H, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
    fn GetDlgCtrlID(hwnd: H) -> i32;
    fn FillRect(dc: H, rect: *const Rect, brush: H) -> i32;
    fn DrawTextW(dc: H, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
    fn DrawFocusRect(dc: H, rect: *const Rect) -> i32;
    fn IsZoomed(hwnd: H) -> i32;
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
    fn InvalidateRect(hwnd: H, rect: *const Rect, erase: i32) -> i32;
    fn SetWindowTextW(hwnd: H, text: *const u16) -> i32;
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
    fn CreateSolidBrush(color: u32) -> H;
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> H;
    fn CreatePen(style: i32, width: i32, color: u32) -> H;
    fn DeleteObject(object: H) -> i32;
    fn SelectObject(dc: H, object: H) -> H;
    fn SetTextColor(dc: H, color: u32) -> u32;
    fn SetBkColor(dc: H, color: u32) -> u32;
    fn SetBkMode(dc: H, mode: i32) -> i32;
    fn RoundRect(dc: H, left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> i32;
    fn GetStockObject(i: i32) -> H;
}
#[link(name = "comctl32")]
unsafe extern "system" {
    fn InitCommonControlsEx(c: *const Common) -> i32;
}
thread_local! {
    static RESPONSE: Cell<i32> = const { Cell::new(-1) };
    static SCROLL: Cell<(i32,i32)> = const { Cell::new((0,0)) };
    static COLOR_IDS: Cell<[bool;32]> = const {Cell::new([false;32])};
    static SURFACES: RefCell<Vec<Surface>> = const { RefCell::new(Vec::new()) };
    static BUTTON_STYLES: Cell<[Variant;32]> = const { Cell::new([Variant::Primary;32]) };
    static THEME: Cell<Option<Palette>> = const { Cell::new(None) };
    static PAINT: Cell<Option<Paint>> = const { Cell::new(None) };
    static CHROME: Cell<Option<Chrome>> = const { Cell::new(None) };
    static CLASS_READY: Cell<bool> = const { Cell::new(false) };
}
fn wide(s: &str) -> Vec<u16> {
    s.replace('\0', "�")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect()
}
unsafe fn resize_chrome(c: Chrome) {
    unsafe {
        let mut r = std::mem::zeroed::<Rect>();
        GetClientRect(c.parent, &mut r);
        let width = r.right.max(1);
        let height = (r.bottom - c.height).max(1);
        let mut right = width;
        for hwnd in c.controls.iter().rev().filter(|h| !h.is_null()) {
            right -= 56;
            MoveWindow(*hwnd, right, 0, 56, c.height, 1);
        }
        if !c.title.is_null() {
            MoveWindow(c.title, 0, 0, right.max(1), c.height, 1);
        }
        MoveWindow(c.content, 0, c.height, width, height, 1);
        let max = (c.body_height - height).max(0);
        SCROLL.with(|s| {
            let (old, _) = s.get();
            let next = old.min(max);
            if next != old {
                ScrollWindowEx(
                    c.content,
                    0,
                    old - next,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    7,
                );
            }
            s.set((next, max));
            SetScrollRange(c.parent, 1, 0, max, 1);
            SetScrollPos(c.parent, 1, next, 1);
        });
    }
}

unsafe extern "system" fn wndproc(hwnd: H, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        0x0005 => {
            if let Some(c) = CHROME.with(Cell::get).filter(|c| c.parent == hwnd) {
                unsafe {
                    resize_chrome(c);
                }
            }
            0
        }
        0x0084 => {
            if let Some(c) = CHROME
                .with(Cell::get)
                .filter(|c| c.parent == hwnd && c.height > 0)
            {
                unsafe {
                    let mut point = Point {
                        x: (l as i16) as i32,
                        y: ((l >> 16) as i16) as i32,
                    };
                    ScreenToClient(hwnd, &mut point);
                    let mut rect = std::mem::zeroed::<Rect>();
                    GetClientRect(hwnd, &mut rect);
                    let buttons = c.controls.iter().filter(|h| !h.is_null()).count() as i32;
                    if point.y >= 0
                        && point.y < c.height
                        && point.x >= 0
                        && point.x < rect.right - buttons * 56
                    {
                        return 2;
                    }
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, w, l) }
        }
        0x0014 => {
            if let Some(p) = PAINT.with(Cell::get) {
                unsafe {
                    let mut r = std::mem::zeroed::<Rect>();
                    GetClientRect(hwnd, &mut r);
                    FillRect(w as H, &r, p.bg);
                    if CHROME.with(Cell::get).is_some_and(|c| c.content == hwnd) {
                        if let Some(theme) = THEME.with(Cell::get) {
                            let pen = CreatePen(0, 1, rgb(theme.line));
                            if !pen.is_null() {
                                let old_pen = SelectObject(w as H, pen);
                                let offset = SCROLL.with(Cell::get).0;
                                SURFACES.with(|surfaces| {
                                    for s in surfaces.borrow().iter() {
                                        let old = SelectObject(
                                            w as H,
                                            if s.raised { p.raised } else { p.surface },
                                        );
                                        RoundRect(
                                            w as H,
                                            s.x,
                                            s.y - offset,
                                            s.x + s.w,
                                            s.y + s.h - offset,
                                            theme.radius_md * 2,
                                            theme.radius_md * 2,
                                        );
                                        SelectObject(w as H, old);
                                    }
                                });
                                SelectObject(w as H, old_pen);
                                DeleteObject(pen);
                            }
                        }
                    }
                }
                return 1;
            }
            unsafe { DefWindowProcW(hwnd, msg, w, l) }
        }
        0x0133 | 0x0138 => {
            if let Some(p) = PAINT.with(Cell::get) {
                unsafe {
                    let id = GetDlgCtrlID(l as H);
                    let title = id == 3000;
                    SetTextColor(
                        w as H,
                        if title {
                            p.title_text
                        } else if id == 4001 {
                            p.muted
                        } else {
                            p.text
                        },
                    );
                    SetBkMode(w as H, 1);
                    if msg == 0x0133 {
                        SetBkMode(w as H, 2);
                        SetBkColor(w as H, p.surface_color);
                        return p.surface as isize;
                    }
                    if title || id == 4002 {
                        SetBkMode(w as H, 2);
                        SetBkColor(w as H, if title { p.title_color } else { p.raised_color });
                        return if title { p.title } else { p.raised } as isize;
                    }
                    if matches!(id, 4003 | 4004) {
                        SetBkMode(w as H, 2);
                        SetBkColor(
                            w as H,
                            if id == 4003 {
                                p.surface_color
                            } else {
                                p.raised_color
                            },
                        );
                        return if id == 4003 { p.surface } else { p.raised } as isize;
                    }
                    return p.bg as isize;
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, w, l) }
        }
        0x002b if l != 0 => {
            if let Some(p) = PAINT.with(Cell::get) {
                unsafe {
                    let item = &mut *(l as *mut DrawItem);
                    let chrome = (3001..=3003).contains(&item.id);
                    FillRect(item.dc, &item.rect, if chrome { p.title } else { p.bg });
                    let variant = if (1000..1032).contains(&item.id) {
                        BUTTON_STYLES.with(Cell::get)[(item.id - 1000) as usize]
                    } else {
                        Variant::Primary
                    };
                    let style = THEME
                        .with(Cell::get)
                        .map(|palette| palette.button(variant, item.state & 1 != 0));
                    let (background, foreground, border, radius) =
                        style.map_or((p.accent, p.on_accent, p.accent, p.radius), |s| {
                            (
                                rgb(s.background),
                                rgb(s.foreground),
                                rgb(s.border),
                                s.radius,
                            )
                        });
                    let brush = CreateSolidBrush(background);
                    let pen = CreatePen(0, 1, border);
                    if !brush.is_null() && !pen.is_null() {
                        let old_brush = SelectObject(item.dc, brush);
                        let old_pen = SelectObject(item.dc, pen);
                        let corner = (radius * 2).min(item.rect.bottom - item.rect.top);
                        RoundRect(
                            item.dc,
                            item.rect.left + 1,
                            item.rect.top + 1,
                            item.rect.right - 1,
                            item.rect.bottom - 1,
                            corner,
                            corner,
                        );
                        SelectObject(item.dc, old_pen);
                        SelectObject(item.dc, old_brush);
                    }
                    if !brush.is_null() {
                        DeleteObject(brush);
                    }
                    if !pen.is_null() {
                        DeleteObject(pen);
                    }
                    SetBkMode(item.dc, 1);
                    SetTextColor(item.dc, foreground);
                    let mut label = [0u16; 256];
                    let n = GetWindowTextW(item.hwnd, label.as_mut_ptr(), 256);
                    DrawTextW(item.dc, label.as_ptr(), n, &mut item.rect, 0x25);
                    if item.state & 0x10 != 0 {
                        DrawFocusRect(item.dc, &item.rect);
                    }
                    return 1;
                }
            }
            0
        }
        0x0111 if (3001..=3003).contains(&(w & 0xffff)) && w >> 16 == 0 => {
            unsafe {
                match w & 0xffff {
                    3001 => {
                        ShowWindow(hwnd, 6);
                    }
                    3002 => {
                        ShowWindow(hwnd, if IsZoomed(hwnd) != 0 { 9 } else { 3 });
                    }
                    _ => {
                        SendMessageW(hwnd, 0x0010, 0, 0);
                    }
                }
            }
            0
        }
        0x0111
            if (2000..2032).contains(&(w & 0xffff))
                && w >> 16 == 0
                && COLOR_IDS.with(Cell::get)[(w & 0xffff) - 2000] =>
        {
            unsafe {
                let mut label = [0u16; 16];
                let n = GetWindowTextW(l as H, label.as_mut_ptr(), 16);
                let value = String::from_utf16_lossy(&label[..n.max(0) as usize]);
                if let Ok(color) = Color::parse(&value) {
                    let mut custom = [rgb(color); 16];
                    let mut config = ChooseColor {
                        size: std::mem::size_of::<ChooseColor>() as u32,
                        owner: CHROME.with(Cell::get).map_or(hwnd, |c| c.parent),
                        instance: null_mut(),
                        result: rgb(color),
                        custom: custom.as_mut_ptr(),
                        flags: 0x3,
                        data: 0,
                        hook: null_mut(),
                        template: std::ptr::null(),
                    };
                    if ChooseColorW(&mut config) != 0 {
                        let c = Color(
                            config.result as u8,
                            (config.result >> 8) as u8,
                            (config.result >> 16) as u8,
                        );
                        SetWindowTextW(l as H, wide(&c.css()).as_ptr());
                    }
                }
            }
            0
        }
        0x0111 if (1000..1032).contains(&(w & 0xffff)) && w >> 16 == 0 => {
            RESPONSE.with(|r| r.set((w & 0xffff) as i32 - 1000));
            0
        }
        0x0010 => {
            RESPONSE.with(|r| r.set(-2));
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
                            CHROME.with(Cell::get).map_or(hwnd, |c| c.content),
                            0,
                            old - next,
                            null_mut(),
                            null_mut(),
                            null_mut(),
                            null_mut(),
                            0x0001 | 0x0002 | 0x0004,
                        );
                        SetScrollPos(
                            CHROME.with(Cell::get).map_or(hwnd, |c| c.parent),
                            1,
                            next,
                            1,
                        );
                    }
                }
            });
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}

pub fn present(form: &Form, smoke: bool) -> Result<Option<(usize, String)>> {
    present_live(form, smoke, None, false, &[])
}

pub fn present_live(
    initial: &Form,
    smoke: bool,
    mut react: Option<&mut React<'_>>,
    host: bool,
    script: &[&str],
) -> Result<Option<(usize, String)>> {
    let mut form = initial.clone();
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
            classes: 0x20 | 0x04 | 0x100,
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
        let title = wide(&form.window.title);
        let bar = if form.window.custom {
            form.window.title_height
        } else {
            0
        };
        let layout = form.window.clone();
        let palette = form.palette;
        let paint = Paint {
            bg: CreateSolidBrush(rgb(palette.bg)),
            surface: CreateSolidBrush(rgb(palette.surface)),
            title: CreateSolidBrush(rgb(layout.title_bg.unwrap_or(palette.raised))),
            text: rgb(palette.text),
            surface_color: rgb(palette.surface),
            title_text: rgb(layout.title_fg.unwrap_or(palette.text)),
            title_color: rgb(layout.title_bg.unwrap_or(palette.raised)),
            muted: rgb(palette.muted),
            raised: CreateSolidBrush(rgb(palette.raised)),
            raised_color: rgb(palette.raised),
            accent: rgb(palette.accent),
            on_accent: rgb(palette.on_accent),
            radius: palette.radius,
        };
        PAINT.with(|p| p.set(Some(paint)));
        THEME.with(|t| t.set(Some(palette)));
        configure_controls(&form);
        let style = if layout.custom {
            0x80080000
                | 0x00800000
                | if layout.minimize { 0x20000 } else { 0 }
                | if layout.maximize { 0x10000 } else { 0 }
        } else {
            0x00c80000
        };

        let window = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            style | 0x00200000,
            0x80000000u32 as i32,
            0x80000000u32 as i32,
            form.width + 40,
            viewport + 48 + bar,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if window.is_null() {
            for brush in [paint.bg, paint.surface, paint.title, paint.raised] {
                DeleteObject(brush);
            }
            PAINT.with(|p| p.set(None));
            THEME.with(|t| t.set(None));
            SURFACES.with(|s| s.borrow_mut().clear());
            return Err("cannot create INFINITE native window".into());
        }
        let fonts = Fonts::new(form.palette);
        let result = (|| {
            SetScrollRange(window, 1, 0, max_scroll, 1);
            let font = fonts.body();
            let content = CreateWindowExW(
                0x10000,
                class.as_ptr(),
                wide("").as_ptr(),
                0x50000000 | 0x02000000,
                0,
                bar,
                form.width,
                viewport,
                window,
                null_mut(),
                instance,
                null_mut(),
            );
            if content.is_null() {
                return Err("cannot create native content viewport".into());
            }
            let mut chrome = Chrome {
                parent: window,
                content,
                title: null_mut(),
                controls: [null_mut(); 3],
                height: bar,
                body_height: form.height,
            };
            if bar > 0 {
                chrome.title = CreateWindowExW(
                    0,
                    wide("STATIC").as_ptr(),
                    title.as_ptr(),
                    0x50000200,
                    0,
                    0,
                    form.width,
                    bar,
                    window,
                    3000usize as H,
                    instance,
                    null_mut(),
                );
                if chrome.title.is_null() {
                    return Err("cannot create custom title".into());
                }
                SendMessageW(chrome.title, 0x0030, font as usize, 1);
                for (i, (show, label)) in [
                    (layout.minimize, &layout.minimize_label),
                    (layout.maximize, &layout.maximize_label),
                    (true, &layout.close_label),
                ]
                .into_iter()
                .enumerate()
                {
                    if show {
                        let h = CreateWindowExW(
                            0,
                            wide("BUTTON").as_ptr(),
                            wide(label).as_ptr(),
                            0x5001000b,
                            0,
                            0,
                            56,
                            bar,
                            window,
                            (3001 + i) as H,
                            instance,
                            null_mut(),
                        );
                        if h.is_null() {
                            return Err("cannot create custom title button".into());
                        }
                        SendMessageW(h, 0x0030, font as usize, 1);
                        chrome.controls[i] = h;
                    }
                }
            }
            CHROME.with(|c| c.set(Some(chrome)));
            resize_chrome(chrome);
            let mut controls = Controls::create(&form, content, instance, &fonts)?;
            ShowWindow(window, 5);
            UpdateWindow(window);
            if let Some(&entry) = controls.entries.first().filter(|h| !h.is_null()) {
                SetFocus(entry);
            }
            let mut smoke_steps = 0;
            let mut poll = false;
            loop {
                RESPONSE.with(|r| r.set(-1));
                let smoke_tick = smoke && script.get(smoke_steps) == Some(&"@tick");
                let index = if smoke && !smoke_tick {
                    if react.is_none() {
                        return Ok(None);
                    }
                    let Some(index) = smoke_action(&form, smoke_steps, script)? else {
                        return Ok(None);
                    };
                    smoke_steps += 1;
                    // Click a real HWND through its Win32 button message.
                    let button = form
                        .controls
                        .iter()
                        .position(|c| c.kind == Kind::Trigger(index))
                        .ok_or("smoke trigger missing")?;
                    SendMessageW(controls.widgets[button], 0x00f5, 0, 0);
                    if RESPONSE.with(Cell::get) != index as i32 {
                        return Err("native smoke click did not reach window".into());
                    }
                    index
                } else {
                    let mut msg = std::mem::zeroed::<Msg>();
                    if poll && SetTimer(window, 17, 200, std::ptr::null()) == 0 {
                        return Err("cannot create native progress timer".into());
                    }
                    while RESPONSE.with(Cell::get) == -1 {
                        let status = GetMessageW(&mut msg, null_mut(), 0, 0);
                        if status < 0 {
                            return Err("Win32 native message loop failed".into());
                        }
                        if status == 0 {
                            return Ok(None);
                        }
                        if msg.hwnd == window && msg.message == 0x0113 && msg.wparam == 17 {
                            if poll {
                                RESPONSE.with(|r| r.set(-3));
                            }
                            continue;
                        }
                        // Enter submits the focused input, without reopening the window.
                        if msg.message == 0x0100 && msg.wparam == 0x0d {
                            let id = GetDlgCtrlID(msg.hwnd);
                            if (2000..2032).contains(&id)
                                && form.actions.get((id - 2000) as usize).is_some_and(|a| {
                                    matches!(
                                        a.input.as_str(),
                                        "int"
                                            | "float"
                                            | "string"
                                            | "number"
                                            | "timed-input"
                                            | "password"
                                    )
                                })
                            {
                                RESPONSE.with(|r| r.set(id - 2000));
                                continue;
                            }
                        }
                        if IsDialogMessageW(window, &mut msg) == 0 {
                            TranslateMessage(&msg);
                            DispatchMessageW(&msg);
                        }
                    }
                    if poll {
                        KillTimer(window, 17);
                    }
                    match RESPONSE.with(Cell::get) {
                        -3 if host => TICK,
                        -2 if host => CLOSE,
                        value if value >= 0 => value as usize,
                        _ => return Ok(None),
                    }
                };
                if smoke_tick {
                    if index != TICK {
                        return Err("native progress timer smoke did not fire".into());
                    }
                    smoke_steps += 1;
                }
                let value = if index == TICK || index == CLOSE {
                    String::new()
                } else {
                    controls.read(&form, index)?
                };
                let Some(callback) = react.as_mut() else {
                    return Ok(Some((index, value)));
                };
                let mut values = Vec::new();
                if host && index < form.actions.len() {
                    for (i, action) in form.actions.iter().enumerate() {
                        if action.input != "trigger" {
                            values.push((i, controls.read(&form, i)?));
                        }
                    }
                }
                let update = callback(&form, index, value, values)?;
                if update.close {
                    return Ok(None);
                }
                poll = update.poll;
                let event = form.actions.get(index).map(|a| a.event.clone());
                if let Some(next) = update.form {
                    if can_reuse(&form, &next) {
                        controls.patch(&form, &next)?;
                        if form.surfaces != next.surfaces {
                            SURFACES.with(|s| *s.borrow_mut() = next.surfaces.clone());
                            InvalidateRect(content, std::ptr::null(), 1);
                        }
                        if chrome.body_height != next.height {
                            chrome.body_height = next.height;
                            CHROME.with(|c| c.set(Some(chrome)));
                            resize_chrome(chrome);
                        }
                    } else {
                        // Preserve the outer HWND, its position, chrome and scroll.
                        // Explicitly suppress repaint while replacing a changed subtree.
                        SendMessageW(content, 0x000b, 0, 0);
                        controls.destroy();
                        chrome.body_height = next.height;
                        CHROME.with(|c| c.set(Some(chrome)));
                        resize_chrome(chrome);
                        configure_controls(&next);
                        let rebuilt = Controls::create(&next, content, instance, &fonts);
                        SendMessageW(content, 0x000b, 1, 0);
                        ShowWindow(content, 5);
                        InvalidateRect(content, std::ptr::null(), 1);
                        controls = rebuilt?;
                    }
                    if form.window.title != next.window.title {
                        let title = wide(&next.window.title);
                        SetWindowTextW(window, title.as_ptr());
                        if !chrome.title.is_null() {
                            SetWindowTextW(chrome.title, title.as_ptr());
                        }
                    }
                    form = next;
                }
                if update.clear_input {
                    if let Some(next) = form.actions.iter().position(|action| {
                        Some(&action.event) == event.as_ref()
                            && matches!(action.input.as_str(), "timed-input" | "password")
                    }) {
                        let entry = controls.entries[next];
                        if !entry.is_null() {
                            SetWindowTextW(entry, wide("").as_ptr());
                        }
                    }
                }
            }
        })();
        CHROME.with(|c| c.set(None));
        DestroyWindow(window);
        drop(fonts);
        PAINT.with(|p| p.set(None));
        THEME.with(|t| t.set(None));
        SURFACES.with(|s| s.borrow_mut().clear());
        for brush in [paint.bg, paint.surface, paint.title, paint.raised] {
            DeleteObject(brush);
        }
        result
    }
}

fn configure_controls(form: &Form) {
    SURFACES.with(|s| *s.borrow_mut() = form.surfaces.clone());
    let mut button_styles = [Variant::Primary; 32];
    for c in &form.controls {
        if let Kind::Trigger(index) = c.kind {
            button_styles[index] = c.variant;
        }
    }
    BUTTON_STYLES.with(|s| s.set(button_styles));
    let mut color_ids = [false; 32];
    for c in &form.controls {
        if let Kind::Color(index) = c.kind {
            color_ids[index] = true;
        }
    }
    COLOR_IDS.with(|s| s.set(color_ids));
}

struct Controls {
    widgets: Vec<H>,
    entries: Vec<H>,
}

impl Controls {
    unsafe fn create(form: &Form, content: H, instance: H, fonts: &Fonts) -> Result<Self> {
        unsafe {
            let mut entries = vec![null_mut(); form.actions.len()];
            let mut widgets = Vec::new();
            let offset = SCROLL.with(Cell::get).0;
            let palette = form.palette;
            for c in &form.controls {
                let (class_name, style, ex, mut id) = match c.kind {
                    Kind::Heading | Kind::Label | Kind::ListItem => ("STATIC", 0x0080, 0, 0),
                    Kind::Code => ("STATIC", 0x0080, 0, 4002),
                    Kind::Caption => ("STATIC", 0x0080, 0, 4001),
                    Kind::Callout | Kind::Badge => ("STATIC", 0x0080, 0, 4002),
                    Kind::Divider => ("STATIC", 0x0010, 0, 0),
                    Kind::Progress(_) => ("msctls_progress32", 0, 0, 0),
                    Kind::Input(index) => ("EDIT", 0x00010080, 0x200, 2000 + index),
                    Kind::Date(index) => ("SysDateTimePick32", 0x00010000, 0, 2000 + index),
                    Kind::Time(index) => ("SysDateTimePick32", 0x00010009, 0, 2000 + index),
                    Kind::Color(index) => ("BUTTON", 0x00010000, 0, 2000 + index),
                    Kind::Password(index) => ("EDIT", 0x000100a0, 0x200, 2000 + index),
                    Kind::Number(index) => ("EDIT", 0x00012080, 0x200, 2000 + index),
                    Kind::Checkbox(index) | Kind::Switch(index) => {
                        ("BUTTON", 0x00010003, 0, 2000 + index)
                    }
                    Kind::Select(index) => ("COMBOBOX", 0x00210003, 0, 2000 + index),
                    Kind::Slider(index) => ("msctls_trackbar32", 0x00010005, 0, 2000 + index),
                    Kind::Button(index) | Kind::Trigger(index) => {
                        ("BUTTON", 0x0001000b, 0, 1000 + index)
                    }
                };
                if id == 0 && matches!(c.kind, Kind::Heading | Kind::Label | Kind::ListItem) {
                    if let Some(surface) = form.surface_at(c) {
                        id = if surface.raised { 4004 } else { 4003 };
                    }
                }
                let class_name = wide(class_name);
                let label = wide(
                    if matches!(
                        c.kind,
                        Kind::Checkbox(_) | Kind::Switch(_) | Kind::Select(_) | Kind::Slider(_)
                    ) {
                        ""
                    } else {
                        &c.text
                    },
                );
                let child = CreateWindowExW(
                    ex,
                    class_name.as_ptr(),
                    label.as_ptr(),
                    style | 0x50000000,
                    c.x,
                    c.y - offset,
                    c.w,
                    if matches!(c.kind, Kind::Select(_)) {
                        160
                    } else {
                        c.h
                    },
                    content,
                    id as H,
                    instance,
                    null_mut(),
                );
                if child.is_null() {
                    return Err("cannot create a native Win32 widget".into());
                }
                widgets.push(child);
                SendMessageW(child, 0x0030, fonts.for_kind(c.kind) as usize, 1);
                match c.kind {
                    Kind::Date(index) | Kind::Time(index) => {
                        let mut value = SystemTime {
                            year: 2026,
                            month: 1,
                            day: 1,
                            ..SystemTime::default()
                        };
                        if matches!(c.kind, Kind::Date(_)) {
                            let (y, m, d) =
                                crate::ui_layout::date_parts(&c.text).ok_or("invalid date")?;
                            value.year = y;
                            value.month = m;
                            value.day = d;
                            SendMessageW(child, 0x1032, 0, wide("yyyy-MM-dd").as_ptr() as isize);
                        } else {
                            let (h, m) =
                                crate::ui_layout::time_parts(&c.text).ok_or("invalid time")?;
                            value.hour = h;
                            value.minute = m;
                            SendMessageW(child, 0x1032, 0, wide("HH:mm").as_ptr() as isize);
                        }
                        if SendMessageW(child, 0x1002, 0, &value as *const SystemTime as isize) == 0
                        {
                            return Err("cannot initialize native picker".into());
                        }
                        entries[index] = child;
                    }
                    Kind::Color(index) => {
                        entries[index] = child;
                    }
                    Kind::Input(index) | Kind::Password(index) | Kind::Number(index) => {
                        SendMessageW(child, 0x00c5, 4096, 0);
                        entries[index] = child;
                    }
                    Kind::Checkbox(index) | Kind::Switch(index) => {
                        SendMessageW(child, 0x00f1, usize::from(c.text == "true"), 0);
                        entries[index] = child;
                    }
                    Kind::Select(index) => {
                        for option in &form.actions[index].options {
                            let text = wide(option);
                            if SendMessageW(child, 0x0143, 0, text.as_ptr() as isize) < 0 {
                                return Err("cannot populate native select".into());
                            }
                        }
                        let selected = form.actions[index]
                            .options
                            .iter()
                            .position(|o| o == &c.text)
                            .ok_or("invalid select value")?;
                        SendMessageW(child, 0x014e, selected, 0);
                        entries[index] = child;
                    }
                    Kind::Slider(index) => {
                        SendMessageW(child, 0x0406, 1, 100 << 16);
                        SendMessageW(
                            child,
                            0x0405,
                            1,
                            c.text.parse::<isize>().map_err(|_| "invalid slider")?,
                        );
                        entries[index] = child;
                    }
                    Kind::Progress(n) => {
                        SendMessageW(child, 0x0402, n as usize, 0);
                        SendMessageW(child, 0x0409, 0, rgb(palette.accent) as isize);
                        SendMessageW(child, 0x2001, 0, rgb(palette.raised) as isize);
                    }
                    _ => {}
                }
            }
            Ok(Self { widgets, entries })
        }
    }

    unsafe fn destroy(&self) {
        unsafe {
            for &widget in &self.widgets {
                DestroyWindow(widget);
            }
        }
    }

    unsafe fn read(&self, form: &Form, index: usize) -> Result<String> {
        unsafe {
            let entries = &self.entries;
            if form
                .actions
                .get(index)
                .is_some_and(|action| action.input == "trigger")
            {
                return Ok("true".into());
            }
            let entry = *entries.get(index).ok_or("invalid Win32 response")?;
            if entry.is_null() {
                return Err("missing native input".into());
            }
            let action = &form.actions[index];
            let special = match action.input.as_str() {
                "date" | "time" => {
                    let mut value = SystemTime::default();
                    if SendMessageW(entry, 0x1001, 0, &mut value as *mut SystemTime as isize) != 0 {
                        return Err("native picker invalid".into());
                    }
                    Some(if action.input == "date" {
                        format!("{:04}-{:02}-{:02}", value.year, value.month, value.day)
                    } else {
                        format!("{:02}:{:02}", value.hour, value.minute)
                    })
                }
                "checkbox" | "switch" => Some((SendMessageW(entry, 0x00f0, 0, 0) == 1).to_string()),
                "slider" => Some(SendMessageW(entry, 0x0400, 0, 0).to_string()),
                "select" => Some(
                    action
                        .options
                        .get(SendMessageW(entry, 0x0147, 0, 0) as usize)
                        .ok_or("native select has no choice")?
                        .clone(),
                ),
                _ => None,
            };
            if let Some(value) = special {
                return Ok(value);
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
            String::from_utf16(&buffer[..n as usize])
                .map_err(|_| "invalid UTF-16 native input".into())
        }
    }

    unsafe fn patch(&self, old: &Form, next: &Form) -> Result<()> {
        unsafe {
            let offset = SCROLL.with(Cell::get).0;
            for ((previous, current), &widget) in
                old.controls.iter().zip(&next.controls).zip(&self.widgets)
            {
                if previous == current {
                    continue;
                }
                if (previous.x, previous.y, previous.w, previous.h)
                    != (current.x, current.y, current.w, current.h)
                {
                    MoveWindow(
                        widget,
                        current.x,
                        current.y - offset,
                        current.w,
                        if matches!(current.kind, Kind::Select(_)) {
                            160
                        } else {
                            current.h
                        },
                        1,
                    );
                }
                if previous.text != current.text || previous.kind != current.kind {
                    update_value(widget, current, next)?;
                }
            }
        }
        Ok(())
    }
}

unsafe fn update_value(widget: H, c: &Control, form: &Form) -> Result<()> {
    unsafe {
        match c.kind {
            Kind::Checkbox(_) | Kind::Switch(_) => {
                SendMessageW(widget, 0x00f1, usize::from(c.text == "true"), 0);
            }
            Kind::Select(index) => {
                let selected = form.actions[index]
                    .options
                    .iter()
                    .position(|o| o == &c.text)
                    .ok_or("invalid select value")?;
                SendMessageW(widget, 0x014e, selected, 0);
            }
            Kind::Slider(_) => {
                SendMessageW(
                    widget,
                    0x0405,
                    1,
                    c.text.parse().map_err(|_| "invalid slider")?,
                );
            }
            Kind::Progress(n) => {
                SendMessageW(widget, 0x0402, n as usize, 0);
            }
            Kind::Date(_) | Kind::Time(_) => {
                let mut value = SystemTime {
                    year: 2026,
                    month: 1,
                    day: 1,
                    ..SystemTime::default()
                };
                if matches!(c.kind, Kind::Date(_)) {
                    let (y, m, d) = crate::ui_layout::date_parts(&c.text).ok_or("invalid date")?;
                    value.year = y;
                    value.month = m;
                    value.day = d;
                } else {
                    let (h, m) = crate::ui_layout::time_parts(&c.text).ok_or("invalid time")?;
                    value.hour = h;
                    value.minute = m;
                }
                if SendMessageW(widget, 0x1002, 0, &value as *const SystemTime as isize) == 0 {
                    return Err("cannot update native picker".into());
                }
            }
            Kind::Divider => {}
            _ => {
                SetWindowTextW(widget, wide(&c.text).as_ptr());
            }
        }
        Ok(())
    }
}

struct Fonts {
    fonts: [H; 4],
    fallback: H,
}
impl Fonts {
    unsafe fn new(palette: Palette) -> Self {
        unsafe {
            let make = |size: i32, weight: i32, name: &str| {
                CreateFontW(
                    -size,
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    5,
                    0,
                    wide(name).as_ptr(),
                )
            };
            Self {
                fonts: [
                    make(palette.body_size, 400, "Segoe UI"),
                    make(palette.heading_size, 650, "Segoe UI"),
                    make(palette.caption_size, 400, "Segoe UI"),
                    make(palette.body_size, 400, "Consolas"),
                ],
                fallback: GetStockObject(17),
            }
        }
    }
    fn get(&self, i: usize) -> H {
        if self.fonts[i].is_null() {
            self.fallback
        } else {
            self.fonts[i]
        }
    }
    fn body(&self) -> H {
        self.get(0)
    }
    fn for_kind(&self, kind: Kind) -> H {
        match kind {
            Kind::Heading => self.get(1),
            Kind::Caption => self.get(2),
            Kind::Code => self.get(3),
            _ => self.body(),
        }
    }
}
impl Drop for Fonts {
    fn drop(&mut self) {
        for &font in &self.fonts {
            if !font.is_null() {
                unsafe {
                    DeleteObject(font);
                }
            }
        }
    }
}
