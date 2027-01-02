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
#[repr(C)]
struct OpenFile {
    size: u32,
    owner: H,
    instance: H,
    filter: H,
    custom: H,
    max_custom: u32,
    filter_index: u32,
    file: *mut u16,
    max_file: u32,
    title_buffer: H,
    title_length: u32,
    directory: H,
    title: H,
    flags: u32,
    offset: u16,
    extension: u16,
    default_extension: H,
    data: isize,
    hook: H,
    template: H,
    reserved: H,
    reserved_value: u32,
    flags_ex: u32,
}
#[link(name = "winmm")]
unsafe extern "system" {
    fn PlaySoundW(data: *const u16, module: H, flags: u32) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLocalTime(time: *mut SystemTime);
    fn GetSystemTime(time: *mut SystemTime);
    fn GetTickCount64() -> u64;
}
#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(hwnd: H, attribute: u32, value: *const c_void, size: u32) -> i32;
}
#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetOpenFileNameW(config: *mut OpenFile) -> i32;
    fn ChooseColorW(config: *mut ChooseColor) -> i32;
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
struct Transform {
    m11: f32,
    m12: f32,
    m21: f32,
    m22: f32,
    dx: f32,
    dy: f32,
}
#[repr(C)]
struct MonitorInfo {
    size: u32,
    bounds: Rect,
    work: Rect,
    flags: u32,
}
#[repr(C)]
struct PaintStruct {
    dc: H,
    erase: i32,
    rect: Rect,
    restore: i32,
    update: i32,
    reserved: [u8; 32],
}
#[repr(C)]
struct MeasureItem {
    control_type: u32,
    id: u32,
    item: u32,
    width: u32,
    height: u32,
    data: usize,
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
    fn IsIconic(hwnd: H) -> i32;
    fn MonitorFromWindow(hwnd: H, flags: u32) -> H;
    fn GetMonitorInfoW(monitor: H, info: *mut MonitorInfo) -> i32;
    fn AdjustWindowRectEx(rect: *mut Rect, style: u32, menu: i32, ex: u32) -> i32;
    fn SetCapture(hwnd: H) -> H;
    fn ReleaseCapture() -> i32;
    fn GetClientRect(hwnd: H, rect: *mut Rect) -> i32;
    fn GetDC(hwnd: H) -> H;
    fn ReleaseDC(hwnd: H, dc: H) -> i32;
    fn GetWindowRect(hwnd: H, rect: *mut Rect) -> i32;
    fn ClientToScreen(hwnd: H, point: *mut Point) -> i32;
    fn BeginPaint(hwnd: H, paint: *mut PaintStruct) -> H;
    fn EndPaint(hwnd: H, paint: *const PaintStruct) -> i32;
    fn RedrawWindow(hwnd: H, rect: *const Rect, region: H, flags: u32) -> i32;
    fn SetWindowPos(hwnd: H, after: H, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn SystemParametersInfoW(action: u32, param: u32, value: *mut c_void, flags: u32) -> i32;
    fn SetTimer(hwnd: H, id: usize, interval: u32, callback: *const c_void) -> usize;
    fn KillTimer(hwnd: H, id: usize) -> i32;
    fn ScreenToClient(hwnd: H, point: *mut Point) -> i32;
    fn GetDlgCtrlID(hwnd: H) -> i32;
    fn FillRect(dc: H, rect: *const Rect, brush: H) -> i32;
    fn DrawTextW(dc: H, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
    fn IsZoomed(hwnd: H) -> i32;
    fn CreatePopupMenu() -> H;
    fn DestroyMenu(menu: H) -> i32;
    fn AppendMenuW(menu: H, flags: u32, id: usize, text: *const u16) -> i32;
    fn TrackPopupMenu(
        menu: H,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        owner: H,
        rect: *const Rect,
    ) -> i32;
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
    fn SaveDC(dc: H) -> i32;
    fn RestoreDC(dc: H, saved: i32) -> i32;
    fn SetGraphicsMode(dc: H, mode: i32) -> i32;
    fn SetWorldTransform(dc: H, transform: *const Transform) -> i32;
    fn DeleteObject(object: H) -> i32;
    fn SelectObject(dc: H, object: H) -> H;
    fn SetTextColor(dc: H, color: u32) -> u32;
    fn SetBkColor(dc: H, color: u32) -> u32;
    fn SetBkMode(dc: H, mode: i32) -> i32;
    fn RoundRect(dc: H, left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> i32;
    fn GetStockObject(i: i32) -> H;
    fn CreateCompatibleDC(dc: H) -> H;
    fn CreateCompatibleBitmap(dc: H, width: i32, height: i32) -> H;
    fn DeleteDC(dc: H) -> i32;
    fn BitBlt(dest: H, x: i32, y: i32, w: i32, h: i32, src: H, sx: i32, sy: i32, rop: u32) -> i32;
    fn MoveToEx(dc: H, x: i32, y: i32, old: *mut Point) -> i32;
    fn LineTo(dc: H, x: i32, y: i32) -> i32;
}
#[link(name = "comctl32")]
unsafe extern "system" {
    fn InitCommonControlsEx(c: *const Common) -> i32;
    fn SetWindowSubclass(
        hwnd: H,
        proc: unsafe extern "system" fn(H, u32, usize, isize, usize, usize) -> isize,
        id: usize,
        data: usize,
    ) -> i32;
    fn DefSubclassProc(hwnd: H, msg: u32, w: usize, l: isize) -> isize;
}
thread_local! {
    static RESPONSE: Cell<i32> = const { Cell::new(-1) };
    static SCROLL: Cell<(i32,i32)> = const { Cell::new((0,0)) };
    static DRAG_SCROLL: Cell<bool> = const { Cell::new(false) };
    static EDIT_DRAG: Cell<H> = const { Cell::new(null_mut()) };
    static SHADOW: Cell<i32> = const { Cell::new(0) };
    static SELECT_OPTIONS: RefCell<Vec<Vec<String>>> = const { RefCell::new(Vec::new()) };
    static MENU_WIDTH: Cell<u32> = const { Cell::new(240) };
    static COLOR_IDS: Cell<[bool;64]> = const {Cell::new([false;64])};
    static EDIT_FRAMES: RefCell<Vec<Rect>> = const { RefCell::new(Vec::new()) };
    static SURFACES: RefCell<Vec<Surface>> = const { RefCell::new(Vec::new()) };
    static BUTTON_STYLES: Cell<[Variant;64]> = const { Cell::new([Variant::Primary;64]) };
    static THEME: Cell<Option<Palette>> = const { Cell::new(None) };
    static PAINT: Cell<Option<Paint>> = const { Cell::new(None) };
    static CHROME: Cell<Option<Chrome>> = const { Cell::new(None) };
    static CLASS_READY: Cell<bool> = const { Cell::new(false) };
    static PLACEMENTS: RefCell<Vec<Placement>> = const { RefCell::new(Vec::new()) };
}
fn wide(s: &str) -> Vec<u16> {
    s.replace('\0', "�")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect()
}
// Child rectangles are always derived from the immutable layout plus the
// current scroll offset. Never scroll copied pixels or partially clipped HWNDs.
#[derive(Clone, Copy)]
struct Placement {
    hwnd: H,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

unsafe fn place(p: Placement, offset: i32) {
    unsafe {
        SetWindowPos(
            p.hwnd,
            null_mut(),
            p.x,
            p.y - offset,
            p.w,
            p.h,
            0x0004 | 0x0008 | 0x0010 | 0x0100,
        );
    }
}

unsafe fn redraw(hwnd: H) {
    unsafe {
        // Invalidate and erase every child after moving the complete set.
        RedrawWindow(hwnd, std::ptr::null(), null_mut(), 0x0001 | 0x0004 | 0x0080);
    }
}

unsafe fn position_widgets(offset: i32) {
    PLACEMENTS.with(|placements| {
        for &p in placements.borrow().iter() {
            unsafe { place(p, offset) };
        }
    });
}

unsafe fn scroll_to(c: Chrome, requested: i32) {
    unsafe {
        let mut r = std::mem::zeroed::<Rect>();
        GetClientRect(c.content, &mut r);
        let max = (c.body_height - r.bottom).max(0);
        let next = requested.clamp(0, max);
        let old = SCROLL.with(Cell::get).0;
        SCROLL.with(|s| s.set((next, max)));
        InvalidateRect(c.parent, std::ptr::null(), 0);
        if next != old {
            position_widgets(next);
            redraw(c.content);
        }
    }
}

// The setup workflow keeps one HWND. Size it to each stage rather than
// retaining the selection page's height, including on a secondary monitor.
unsafe fn fit_host(c: Chrome, width: i32, style: u32) {
    unsafe {
        if IsZoomed(c.parent) != 0 || IsIconic(c.parent) != 0 {
            return;
        }
        let mut info = std::mem::zeroed::<MonitorInfo>();
        info.size = std::mem::size_of::<MonitorInfo>() as u32;
        let mut outer = std::mem::zeroed::<Rect>();
        let mut frame = std::mem::zeroed::<Rect>();
        let monitor = MonitorFromWindow(c.parent, 2);
        if GetMonitorInfoW(monitor, &mut info) == 0
            || GetWindowRect(c.parent, &mut outer) == 0
            || AdjustWindowRectEx(&mut frame, style, 0, 0) == 0
        {
            return;
        }
        let work = info.work;
        let desired = c.body_height + c.height + frame.bottom - frame.top;
        let h = desired.min((work.bottom - work.top - 24).max(1));
        let scroll = if desired > h { 12 } else { 0 };
        let w = width + frame.right - frame.left + scroll;
        let x = outer.left.clamp(work.left, (work.right - w).max(work.left));
        let y = outer.top.clamp(work.top, (work.bottom - h).max(work.top));
        SetWindowPos(c.parent, null_mut(), x, y, w, h, 0x0004 | 0x0010);
    }
}

unsafe fn resize_chrome(c: Chrome) {
    unsafe {
        let mut r = std::mem::zeroed::<Rect>();
        GetClientRect(c.parent, &mut r);
        let width = r.right.max(1);
        let height = (r.bottom - c.height).max(1);
        let content_width = (width - if c.body_height > height { 12 } else { 0 }).max(1);
        let mut right = width;
        for hwnd in c.controls.iter().rev().filter(|h| !h.is_null()) {
            right -= 56;
            place(
                Placement {
                    hwnd: *hwnd,
                    x: right,
                    y: 0,
                    w: 56,
                    h: c.height,
                },
                0,
            );
        }
        if !c.title.is_null() {
            place(
                Placement {
                    hwnd: c.title,
                    x: 12,
                    y: 0,
                    w: (right - 12).max(1),
                    h: c.height,
                },
                0,
            );
        }
        place(
            Placement {
                hwnd: c.content,
                x: 0,
                y: c.height,
                w: content_width,
                h: height,
            },
            0,
        );
        scroll_to(c, SCROLL.with(Cell::get).0);
        redraw(c.parent);
    }
}

fn scrollbar_thumb(height: i32, body: i32, offset: i32) -> (i32, i32) {
    let height = height.max(1);
    let max = (body - height).max(0);
    let thumb = ((i64::from(height) * i64::from(height) / i64::from(body.max(height))) as i32)
        .clamp(24.min(height), height);
    let top = if max == 0 {
        0
    } else {
        ((i64::from(height - thumb) * i64::from(offset.clamp(0, max))) / i64::from(max)) as i32
    };
    (top, thumb)
}

unsafe fn draw_scrollbar(dc: H, bounds: &Rect, c: Chrome, p: Paint) {
    unsafe {
        let height = (bounds.bottom - c.height).max(1);
        if c.body_height <= height {
            return;
        }
        let (offset, _) = SCROLL.with(Cell::get);
        let (top, size) = scrollbar_thumb(height, c.body_height, offset);
        let track = Rect {
            left: bounds.right - 12,
            top: c.height,
            right: bounds.right,
            bottom: bounds.bottom,
        };
        FillRect(dc, &track, p.bg);
        let brush = CreateSolidBrush(p.muted);
        let old = SelectObject(dc, brush);
        let pen = SelectObject(dc, GetStockObject(8));
        RoundRect(
            dc,
            track.left + 3,
            c.height + top,
            track.right - 3,
            c.height + top + size,
            6,
            6,
        );
        SelectObject(dc, pen);
        SelectObject(dc, old);
        DeleteObject(brush);
    }
}

unsafe fn paint_background(hwnd: H, dc: H, bounds: &Rect, p: Paint) {
    unsafe {
        FillRect(dc, bounds, p.bg);
        if let Some(c) = CHROME.with(Cell::get).filter(|c| c.parent == hwnd) {
            if c.height > 0 {
                let mut title = *bounds;
                title.bottom = c.height;
                FillRect(dc, &title, p.title);
            }
            draw_scrollbar(dc, bounds, c, p);
        }
        if CHROME.with(Cell::get).is_some_and(|c| c.content == hwnd) {
            if let Some(theme) = THEME.with(Cell::get) {
                let pen = CreatePen(0, 1, rgb(theme.line));
                if !pen.is_null() {
                    let old_pen = SelectObject(dc, pen);
                    let offset = SCROLL.with(Cell::get).0;
                    SURFACES.with(|surfaces| {
                        for s in surfaces.borrow().iter() {
                            let depth = SHADOW.with(Cell::get);
                            if depth > 0 {
                                let color = rgb(theme.bg);
                                let shadow = CreateSolidBrush((color & 0x00fefefe) >> 1);
                                let old = SelectObject(dc, shadow);
                                let shadow_pen = SelectObject(dc, GetStockObject(8));
                                RoundRect(
                                    dc,
                                    s.x + depth,
                                    s.y - offset + depth,
                                    s.x + s.w + depth,
                                    s.y + s.h - offset + depth,
                                    theme.radius_md * 2,
                                    theme.radius_md * 2,
                                );
                                SelectObject(dc, shadow_pen);
                                SelectObject(dc, old);
                                DeleteObject(shadow);
                            }
                            let old = SelectObject(dc, if s.raised { p.raised } else { p.surface });
                            RoundRect(
                                dc,
                                s.x,
                                s.y - offset,
                                s.x + s.w,
                                s.y + s.h - offset,
                                theme.radius_md * 2,
                                theme.radius_md * 2,
                            );
                            SelectObject(dc, old);
                        }
                    });
                    EDIT_FRAMES.with(|frames| {
                        let old = SelectObject(dc, p.surface);
                        for rect in frames.borrow().iter() {
                            RoundRect(
                                dc,
                                rect.left,
                                rect.top - offset,
                                rect.right,
                                rect.bottom - offset,
                                theme.radius * 2,
                                theme.radius * 2,
                            );
                        }
                        SelectObject(dc, old);
                    });
                    SelectObject(dc, old_pen);
                    DeleteObject(pen);
                }
            }
        }
    }
}

unsafe fn paint_window(hwnd: H, p: Paint) {
    unsafe {
        let mut ps = std::mem::zeroed::<PaintStruct>();
        let dc = BeginPaint(hwnd, &mut ps);
        if !dc.is_null() {
            let mut bounds = std::mem::zeroed::<Rect>();
            GetClientRect(hwnd, &mut bounds);
            if bounds.right > 0 && bounds.bottom > 0 {
                let buffer = CreateCompatibleDC(dc);
                let bitmap = if i64::from(bounds.right) * i64::from(bounds.bottom) <= 16_000_000 {
                    CreateCompatibleBitmap(dc, bounds.right, bounds.bottom)
                } else {
                    null_mut()
                };
                if !buffer.is_null() && !bitmap.is_null() {
                    let old = SelectObject(buffer, bitmap);
                    paint_background(hwnd, buffer, &bounds, p);
                    BitBlt(
                        dc,
                        0,
                        0,
                        bounds.right,
                        bounds.bottom,
                        buffer,
                        0,
                        0,
                        0x00cc0020,
                    );
                    SelectObject(buffer, old);
                } else {
                    paint_background(hwnd, dc, &bounds, p);
                }
                if !bitmap.is_null() {
                    DeleteObject(bitmap);
                }
                if !buffer.is_null() {
                    DeleteDC(buffer);
                }
            }
        }
        EndPaint(hwnd, &ps);
    }
}

// A continuous track avoids common-controls themes that ignore PBS_SMOOTH.
// Read the same percentage string that is exposed to accessibility clients.
// WM_DRAWITEM supplies a child-local DC. Reconstruct the underlying card
// color before painting rounded corners, including after vertical scrolling.
unsafe fn backdrop(parent: H, child: H, paint: Paint) -> H {
    unsafe {
        let mut r = std::mem::zeroed::<Rect>();
        if GetWindowRect(child, &mut r) == 0 {
            return paint.bg;
        }
        let mut pt = Point {
            x: r.left,
            y: r.top,
        };
        if ScreenToClient(parent, &mut pt) == 0 {
            return paint.bg;
        }
        pt.y += SCROLL.with(Cell::get).0;
        SURFACES.with(|list| {
            for s in list.borrow().iter().rev() {
                if pt.x >= s.x && pt.x < s.x + s.w && pt.y >= s.y && pt.y < s.y + s.h {
                    return if s.raised {
                        paint.raised
                    } else {
                        paint.surface
                    };
                }
            }
            paint.bg
        })
    }
}

unsafe fn draw_focus(item: &DrawItem, p: Paint) {
    unsafe {
        if item.state & 0x0200 != 0 {
            return;
        }
        let pen = CreatePen(0, 1, p.muted);
        let old = SelectObject(item.dc, pen);
        let brush = SelectObject(item.dc, GetStockObject(5));
        let r = item.rect;
        RoundRect(
            item.dc,
            r.left + 3,
            r.top + 3,
            r.right - 3,
            r.bottom - 3,
            p.radius * 2,
            p.radius * 2,
        );
        SelectObject(item.dc, brush);
        SelectObject(item.dc, old);
        DeleteObject(pen);
    }
}

unsafe fn draw_token(item: &DrawItem, p: Paint) {
    unsafe {
        let Some(theme) = THEME.with(Cell::get) else {
            return;
        };
        let mut bounds = item.rect;
        if item.id == 5504 {
            bounds.top = bounds.bottom / 2;
            bounds.bottom = bounds.top + 1;
            let line = CreateSolidBrush(rgb(theme.line));
            if !line.is_null() {
                FillRect(item.dc, &bounds, line);
                DeleteObject(line);
            }
            return;
        }
        let badge = matches!(item.id, 5502 | 5510..=5513);
        let badge_style = theme.badge(match item.id {
            5510 => Variant::Secondary,
            5511 => Variant::Danger,
            5512 => Variant::Outline,
            5513 => Variant::Chip,
            _ => Variant::Primary,
        });
        let bg = if badge {
            rgb(badge_style.background)
        } else if item.id == 5501 {
            rgb(theme.code_bg)
        } else {
            p.raised_color
        };
        let brush = CreateSolidBrush(bg);
        if !brush.is_null() {
            let old = SelectObject(item.dc, brush);
            let border = CreatePen(0, 1, rgb(badge_style.border));
            let pen = SelectObject(item.dc, if badge { border } else { GetStockObject(8) });
            let radius = if badge {
                badge_style.radius * 2
            } else {
                p.radius * 2
            };
            RoundRect(item.dc, 0, 0, bounds.right, bounds.bottom, radius, radius);
            SelectObject(item.dc, pen);
            SelectObject(item.dc, old);
            DeleteObject(brush);
            DeleteObject(border);
        }
        let font = SendMessageW(item.hwnd, 0x0031, 0, 0) as H;
        let old = if font.is_null() {
            null_mut()
        } else {
            SelectObject(item.dc, font)
        };
        SetBkMode(item.dc, 1);
        SetTextColor(
            item.dc,
            if badge {
                rgb(badge_style.foreground)
            } else {
                p.text
            },
        );
        let mut text = [0u16; 2049];
        let n = GetWindowTextW(item.hwnd, text.as_mut_ptr(), 2049);
        bounds.left += 8;
        bounds.right -= 8;
        let flags = 0x0810 | u32::from(badge);
        let mut measured = bounds;
        let height = DrawTextW(item.dc, text.as_ptr(), n, &mut measured, flags | 0x0400);
        bounds.top = ((bounds.bottom - height) / 2).max(0);
        DrawTextW(item.dc, text.as_ptr(), n, &mut bounds, flags);
        if !old.is_null() {
            SelectObject(item.dc, old);
        }
    }
}

fn mix_color(from: u32, to: u32, opacity: f64) -> u32 {
    let channel = |shift| {
        let a = f64::from((from >> shift) & 255_u32);
        let b = f64::from((to >> shift) & 255_u32);
        (a + (b - a) * opacity.clamp(0.0, 1.0)).round() as u32
    };
    channel(0) | (channel(8) << 8) | (channel(16) << 16)
}

unsafe fn draw_motion(item: &DrawItem, p: Paint) {
    unsafe {
        let Some(theme) = THEME.with(Cell::get) else {
            return;
        };
        let dc = item.dc;
        let stage = CreateSolidBrush(rgb(theme.bg));
        let pen = CreatePen(0, 1, rgb(theme.line));
        let previous_brush = SelectObject(dc, stage);
        let previous_pen = SelectObject(dc, pen);
        RoundRect(dc, 0, 0, item.rect.right, item.rect.bottom, 24, 24);
        SelectObject(dc, previous_brush);
        SelectObject(dc, previous_pen);
        DeleteObject(stage);
        DeleteObject(pen);
        let index = (item.id - 5200) as usize;
        let seconds = GetTickCount64() as f64 / 1000.0;
        let [x, y, sx, sy, angle, opacity] = super::motion(index, seconds);
        let stage_bg = rgb(theme.bg);
        let tile = mix_color(stage_bg, p.accent, opacity);
        let ink = mix_color(stage_bg, p.on_accent, opacity);
        let saved = SaveDC(dc);
        if saved == 0 {
            return;
        }
        SetGraphicsMode(dc, 2);
        let transform = Transform {
            m11: (angle.cos() * sx) as f32,
            m12: (angle.sin() * sx) as f32,
            m21: (-angle.sin() * sy) as f32,
            m22: (angle.cos() * sy) as f32,
            dx: item.rect.right as f32 / 2.0 + x as f32,
            dy: item.rect.bottom as f32 / 2.0 + y as f32,
        };
        if SetWorldTransform(dc, &transform) != 0 {
            let brush = CreateSolidBrush(tile);
            let old = SelectObject(dc, brush);
            let previous_pen = SelectObject(dc, GetStockObject(8));
            RoundRect(dc, -22, -22, 22, 22, 24, 24);
            SelectObject(dc, previous_pen);
            SelectObject(dc, old);
            DeleteObject(brush);
            if index == 8 {
                let progress = (seconds / 1.8).fract();
                let left = (-24.0 + 44.0 * progress) as i32;
                let stripe = Rect {
                    left: left.max(-17),
                    top: -15,
                    right: (left + 12).min(17),
                    bottom: 15,
                };
                if stripe.right > stripe.left {
                    let brush = CreateSolidBrush(mix_color(tile, p.raised_color, 0.5));
                    FillRect(dc, &stripe, brush);
                    DeleteObject(brush);
                }
            }
            let pen = CreatePen(0, 3, ink);
            let old = SelectObject(dc, pen);
            MoveToEx(dc, 0, 0, null_mut());
            for i in 1..=80 {
                let t = f64::from(i) * std::f64::consts::TAU / 80.0;
                LineTo(dc, (11.0 * t.sin()) as i32, (5.0 * (2.0 * t).sin()) as i32);
            }
            SelectObject(dc, old);
            DeleteObject(pen);
        }
        RestoreDC(dc, saved);
    }
}

unsafe fn draw_progress(item: &DrawItem, paint: Paint) {
    unsafe {
        let mut text = [0u16; 8];
        let count = GetWindowTextW(item.hwnd, text.as_mut_ptr(), 8).max(0) as usize;
        let percent = String::from_utf16_lossy(&text[..count])
            .trim_end_matches('%')
            .parse::<u8>()
            .unwrap_or(0)
            .min(100);
        let width = item.rect.right;
        let top = (item.rect.bottom - 8).max(0) / 2;
        let filled = (width * i32::from(percent) + 50) / 100;
        let accent = CreateSolidBrush(paint.accent);
        let old_pen = SelectObject(item.dc, GetStockObject(8));
        let old_brush = SelectObject(item.dc, paint.raised);
        RoundRect(item.dc, 0, top, width, top + 8, 8, 8);
        if !accent.is_null() && filled > 0 {
            SelectObject(item.dc, accent);
            RoundRect(item.dc, 0, top, filled, top + 8, 8, 8);
        }
        SelectObject(item.dc, old_brush);
        SelectObject(item.dc, old_pen);
        if !accent.is_null() {
            DeleteObject(accent);
        }
    }
}

unsafe extern "system" fn refresh_widget(child: H, _: u32, _: usize, _: u32) {
    unsafe {
        match GetDlgCtrlID(child) {
            id @ (5102 | 5103) => {
                let mut t = SystemTime::default();
                if id == 5102 {
                    GetLocalTime(&mut t);
                } else {
                    GetSystemTime(&mut t);
                }
                let clock = format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second);
                SetWindowTextW(child, wide(&clock).as_ptr());
            }
            5104 | 5105 | 5201..=5208 => {
                InvalidateRect(child, std::ptr::null(), 0);
            }
            _ => {}
        }
    }
}

// Keep the standard multiline edit's selection, keyboard navigation and
// clipboard behavior, but own its scroll gutter and track drawing.
unsafe fn scroll_edit_metrics(hwnd: H) -> (Rect, i32, i32, i32) {
    unsafe {
        let mut r = std::mem::zeroed::<Rect>();
        GetClientRect(hwnd, &mut r);
        let line = THEME.with(Cell::get).map_or(21, |p| p.body_size + 5);
        let visible = ((r.bottom - 8) / line).max(1);
        let total = (SendMessageW(hwnd, 0x00ba, 0, 0) as i32).max(1);
        let first = SendMessageW(hwnd, 0x00ce, 0, 0) as i32;
        (r, visible, total, first)
    }
}

unsafe fn scroll_edit_inset(hwnd: H) {
    unsafe {
        let (mut r, _, _, _) = scroll_edit_metrics(hwnd);
        r.left += 8;
        r.right = (r.right - 18).max(r.left + 1);
        r.top += 4;
        r.bottom = (r.bottom - 4).max(r.top + 1);
        SendMessageW(hwnd, 0x00b3, 0, &r as *const Rect as isize);
    }
}

unsafe fn scroll_edit_at(hwnd: H, y: i32) {
    unsafe {
        let (r, visible, total, first) = scroll_edit_metrics(hwnd);
        let max = (total - visible).max(0);
        let height = r.bottom.max(1);
        let (_, thumb) = scrollbar_thumb(height, total * height / visible, 0);
        let travel = (height - thumb).max(1);
        let next = ((y - thumb / 2).clamp(0, travel) * max / travel).clamp(0, max);
        SendMessageW(hwnd, 0x00b6, 0, (next - first) as isize);
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

unsafe extern "system" fn scroll_edit_proc(
    hwnd: H,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    unsafe {
        if msg == 0x020a {
            let delta = ((w >> 16) as i16 as i32) / 120;
            SendMessageW(hwnd, 0x00b6, 0, (-delta * 3) as isize);
            InvalidateRect(hwnd, std::ptr::null(), 0);
            return 0;
        }
        if msg == 0x0202 && EDIT_DRAG.with(Cell::get) == hwnd {
            EDIT_DRAG.with(|drag| drag.set(null_mut()));
            ReleaseCapture();
            return 0;
        }
        if msg == 0x0215 && EDIT_DRAG.with(Cell::get) == hwnd {
            EDIT_DRAG.with(|drag| drag.set(null_mut()));
        }
        if msg == 0x0201 || msg == 0x0200 && EDIT_DRAG.with(Cell::get) == hwnd {
            let (r, _, _, _) = scroll_edit_metrics(hwnd);
            let x = l as i16 as i32;
            if x >= r.right - 14 || EDIT_DRAG.with(Cell::get) == hwnd {
                if msg == 0x0201 {
                    EDIT_DRAG.with(|drag| drag.set(hwnd));
                    SetCapture(hwnd);
                }
                scroll_edit_at(hwnd, (l >> 16) as i16 as i32);
                return 0;
            }
        }
        let result = DefSubclassProc(hwnd, msg, w, l);
        if msg == 0x0005 {
            scroll_edit_inset(hwnd);
        }
        if matches!(msg, 0x0100 | 0x0101 | 0x0202 | 0x0115 | 0x00b6) {
            InvalidateRect(hwnd, std::ptr::null(), 0);
        }
        if msg == 0x000f {
            if let Some(p) = PAINT.with(Cell::get) {
                let (r, visible, total, first) = scroll_edit_metrics(hwnd);
                let dc = GetDC(hwnd);
                if !dc.is_null() {
                    let track = Rect {
                        left: r.right - 14,
                        top: 0,
                        right: r.right,
                        bottom: r.bottom,
                    };
                    FillRect(dc, &track, p.surface);
                    let height = r.bottom.max(1);
                    if total > visible {
                        let body = total * height / visible;
                        let (top, thumb) = scrollbar_thumb(height, body, first * height / visible);
                        let brush = CreateSolidBrush(p.muted);
                        let prev = SelectObject(dc, brush);
                        let pen = SelectObject(dc, GetStockObject(8));
                        RoundRect(dc, track.left + 4, top, track.right - 3, top + thumb, 7, 7);
                        SelectObject(dc, pen);
                        SelectObject(dc, prev);
                        DeleteObject(brush);
                    }
                    ReleaseDC(hwnd, dc);
                }
            }
        }
        result
    }
}

// Native, themed component picker. The user can alter each date/time part
// independently without invalid dates or a browser/calendar dependency.
unsafe fn picker_menu(owner: H, field: H, options: &[String]) -> Option<usize> {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return None;
        }
        let labels: Vec<_> = options.iter().map(|s| wide(s)).collect();
        let mut rect = std::mem::zeroed::<Rect>();
        GetWindowRect(field, &mut rect);
        MENU_WIDTH.with(|width| width.set((rect.right - rect.left).max(180) as u32));
        for (i, label) in labels.iter().enumerate() {
            AppendMenuW(menu, 0x0100, i + 1, label.as_ptr());
        }
        let result = TrackPopupMenu(
            menu,
            0x0102,
            rect.left,
            rect.bottom,
            0,
            owner,
            std::ptr::null(),
        );
        DestroyMenu(menu);
        (result > 0)
            .then_some((result - 1) as usize)
            .filter(|i| *i < options.len())
    }
}

unsafe fn temporal_picker(owner: H, field: H, date: bool) {
    unsafe {
        let mut raw = [0u16; 32];
        let n = GetWindowTextW(field, raw.as_mut_ptr(), 32).max(0) as usize;
        let old = String::from_utf16_lossy(&raw[..n]);
        let numbers = |first: u16, last: u16| {
            (first..=last)
                .map(|v| format!("{v:02}"))
                .collect::<Vec<_>>()
        };
        let mut now = SystemTime::default();
        GetLocalTime(&mut now);
        let new = if date {
            let Some((mut y, mut m, mut d)) = crate::ui_layout::date_parts(&old) else {
                return;
            };
            let choices = vec![
                format!("Year · {y}"),
                format!("Month · {m:02}"),
                format!("Day · {d:02}"),
                "Today".into(),
            ];
            match picker_menu(owner, field, &choices) {
                Some(0) => {
                    let centuries: Vec<_> = (16..=99).map(|v| format!("{}00–{}99", v, v)).collect();
                    let Some(c) = picker_menu(owner, field, &centuries) else {
                        return;
                    };
                    let start = (c as u16 + 16) * 100;
                    let decades: Vec<_> = (0..10)
                        .map(|v| format!("{}–{}", start + v * 10, start + v * 10 + 9))
                        .collect();
                    let Some(k) = picker_menu(owner, field, &decades) else {
                        return;
                    };
                    let begin = start + k as u16 * 10;
                    let first = begin.max(1601);
                    let Some(v) = picker_menu(owner, field, &numbers(first, begin + 9)) else {
                        return;
                    };
                    y = first + v as u16;
                }
                Some(1) => {
                    let Some(v) = picker_menu(owner, field, &numbers(1, 12)) else {
                        return;
                    };
                    m = v as u16 + 1;
                }
                Some(2) => {
                    let days = (1..=31)
                        .filter(|v| {
                            crate::ui_layout::date_parts(&format!("{y:04}-{m:02}-{v:02}")).is_some()
                        })
                        .count() as u16;
                    let Some(v) = picker_menu(owner, field, &numbers(1, days)) else {
                        return;
                    };
                    d = v as u16 + 1;
                }
                Some(3) => {
                    y = now.year;
                    m = now.month;
                    d = now.day;
                }
                _ => return,
            }
            while d > 1 && crate::ui_layout::date_parts(&format!("{y:04}-{m:02}-{d:02}")).is_none()
            {
                d -= 1;
            }
            format!("{y:04}-{m:02}-{d:02}")
        } else {
            let Some((mut h, mut m)) = crate::ui_layout::time_parts(&old) else {
                return;
            };
            let choices = vec![
                format!("Hour · {h:02}"),
                format!("Minute · {m:02}"),
                "Now".into(),
            ];
            match picker_menu(owner, field, &choices) {
                Some(0) => {
                    let Some(v) = picker_menu(owner, field, &numbers(0, 23)) else {
                        return;
                    };
                    h = v as u16;
                }
                Some(1) => {
                    let Some(v) = picker_menu(owner, field, &numbers(0, 59)) else {
                        return;
                    };
                    m = v as u16;
                }
                Some(2) => {
                    h = now.hour;
                    m = now.minute;
                }
                _ => return,
            }
            format!("{h:02}:{m:02}")
        };
        SetWindowTextW(field, wide(&new).as_ptr());
        InvalidateRect(field, std::ptr::null(), 0);
    }
}

unsafe extern "system" fn wndproc(hwnd: H, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        0x0111 if w == 5100 || w == 5109 => {
            unsafe {
                let mut file = vec![0u16; 32768];
                let mut info: OpenFile = std::mem::zeroed();
                info.size = std::mem::size_of::<OpenFile>() as u32;
                info.owner = hwnd;
                info.file = file.as_mut_ptr();
                info.max_file = file.len() as u32;
                info.flags = 0x00081808;
                if GetOpenFileNameW(&mut info) != 0 {
                    let end = file.iter().position(|v| *v == 0).unwrap_or(file.len());
                    let path = std::path::PathBuf::from(String::from_utf16_lossy(&file[..end]));
                    if w == 5109 && !super::play_local(&path) {
                        SetWindowTextW(l as H, wide("Install ffplay in C:\\ffmpeg\\bin").as_ptr());
                    } else {
                        SetWindowTextW(l as H, file[usize::from(info.offset)..].as_ptr());
                    }
                }
            }
            0
        }
        0x0111 if w == 5101 => {
            unsafe {
                PlaySoundW(super::TONE.as_ptr().cast(), null_mut(), 7);
            }
            0
        }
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
        0x0014 if PAINT.with(Cell::get).is_some() => 1,
        0x000f => {
            if let Some(p) = PAINT.with(Cell::get) {
                unsafe { paint_window(hwnd, p) };
                0
            } else {
                unsafe { DefWindowProcW(hwnd, msg, w, l) }
            }
        }
        0x0133..=0x0135 | 0x0138 => {
            if let Some(p) = PAINT.with(Cell::get) {
                unsafe {
                    let id = GetDlgCtrlID(l as H);
                    let title = id == 3000;
                    SetTextColor(
                        w as H,
                        if title {
                            p.title_text
                        } else if matches!(id, 4001 | 4005 | 4006) {
                            p.muted
                        } else {
                            p.text
                        },
                    );
                    SetBkMode(w as H, 1);
                    if (0x0133..=0x0135).contains(&msg) {
                        SetBkMode(w as H, 2);
                        SetBkColor(w as H, p.surface_color);
                        return p.surface as isize;
                    }
                    if title {
                        SetBkMode(w as H, 2);
                        SetBkColor(w as H, p.title_color);
                        return p.title as isize;
                    }
                    if matches!(id, 4003..=4006) {
                        SetBkMode(w as H, 2);
                        SetBkColor(
                            w as H,
                            if matches!(id, 4003 | 4005) {
                                p.surface_color
                            } else {
                                p.raised_color
                            },
                        );
                        return if matches!(id, 4003 | 4005) {
                            p.surface
                        } else {
                            p.raised
                        } as isize;
                    }
                    return backdrop(hwnd, l as H, p) as isize;
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, w, l) }
        }
        0x002c if l != 0 => {
            let item = unsafe { &mut *(l as *mut MeasureItem) };
            if item.control_type == 1 {
                item.width = MENU_WIDTH.with(Cell::get);
                item.height = 34;
                return 1;
            }
            0
        }
        0x002b if l != 0 => {
            if let Some(p) = PAINT.with(Cell::get) {
                unsafe {
                    let item = &mut *(l as *mut DrawItem);
                    if item.control_type == 1 {
                        let selected = item.state & 1 != 0;
                        FillRect(
                            item.dc,
                            &item.rect,
                            if selected { p.raised } else { p.surface },
                        );
                        SetBkMode(item.dc, 1);
                        SetTextColor(item.dc, p.text);
                        let mut bounds = item.rect;
                        bounds.left += 12;
                        bounds.right -= 12;
                        if item.data != 0 {
                            DrawTextW(item.dc, item.data as *const u16, -1, &mut bounds, 0x0824);
                        }
                        return 1;
                    }
                    let chrome = (3001..=3003).contains(&item.id);
                    let base = if chrome {
                        p.title
                    } else {
                        backdrop(hwnd, item.hwnd, p)
                    };
                    FillRect(item.dc, &item.rect, base);
                    if matches!(item.id, 5501..=5504 | 5510..=5513) {
                        draw_token(item, p);
                        return 1;
                    }
                    if item.id == 5500 {
                        draw_progress(item, p);
                        return 1;
                    }
                    if (5600..5664).contains(&item.id) {
                        let checked = GetWindowTextLengthW(item.hwnd) == 4;
                        let fill = if checked { p.accent } else { p.surface_color };
                        let brush = CreateSolidBrush(fill);
                        let pen = CreatePen(0, 1, if checked { p.accent } else { p.muted });
                        let old_brush = SelectObject(item.dc, brush);
                        let old_pen = SelectObject(item.dc, pen);
                        RoundRect(item.dc, 1, 2, 21, 22, 8, 8);
                        SelectObject(item.dc, old_brush);
                        SelectObject(item.dc, old_pen);
                        DeleteObject(brush);
                        DeleteObject(pen);
                        if checked {
                            let check = CreatePen(0, 2, p.on_accent);
                            let old = SelectObject(item.dc, check);
                            MoveToEx(item.dc, 5, 11, null_mut());
                            LineTo(item.dc, 9, 15);
                            LineTo(item.dc, 17, 7);
                            SelectObject(item.dc, old);
                            DeleteObject(check);
                        }
                        if item.state & 0x10 != 0 {
                            draw_focus(item, p);
                        }
                        return 1;
                    }
                    if (5300..5364).contains(&item.id) {
                        let on = GetWindowTextLengthW(item.hwnd) == 4;
                        let x = if on { 23 } else { 3 };
                        let knob = if on { p.on_accent } else { p.surface_color };
                        for (left, top, right, bottom, color) in [
                            (1, 1, 43, 23, if on { p.accent } else { p.muted }),
                            (x, 3, x + 18, 21, knob),
                        ] {
                            let brush = CreateSolidBrush(color);
                            let pen = CreatePen(0, 1, color);
                            if !brush.is_null() && !pen.is_null() {
                                let old_brush = SelectObject(item.dc, brush);
                                let old_pen = SelectObject(item.dc, pen);
                                RoundRect(item.dc, left, top, right, bottom, 22, 22);
                                SelectObject(item.dc, old_pen);
                                SelectObject(item.dc, old_brush);
                            }
                            DeleteObject(brush);
                            DeleteObject(pen);
                        }
                        if item.state & 0x10 != 0 {
                            draw_focus(item, p);
                        }
                        return 1;
                    }
                    if (5200..=5208).contains(&item.id) {
                        draw_motion(item, p);
                        return 1;
                    }
                    if matches!(item.id, 5104..=5106 | 5108) {
                        let ms = if item.id == 5106 {
                            0
                        } else {
                            GetTickCount64() % 5000
                        };
                        let width = item.rect.right;
                        let height = item.rect.bottom;
                        let video = matches!(item.id, 5105 | 5106);
                        let pen = CreatePen(
                            0,
                            if video { 1 } else { 5 },
                            if video { p.raised_color } else { p.text },
                        );
                        let old = SelectObject(item.dc, pen);
                        if video {
                            for x in (0..width).step_by(28) {
                                MoveToEx(item.dc, x, 0, null_mut());
                                LineTo(item.dc, x, height);
                            }
                            for y in (0..height).step_by(28) {
                                MoveToEx(item.dc, 0, y, null_mut());
                                LineTo(item.dc, width, y);
                            }
                            SetTextColor(item.dc, p.text);
                            SetBkMode(item.dc, 1);
                            let label =
                                format!("INFINITE\n\n00:00:0{}.{:03}", ms / 1000, ms % 1000);
                            item.rect.top += 40;
                            DrawTextW(item.dc, wide(&label).as_ptr(), -1, &mut item.rect, 1);
                        } else if item.id == 5104 {
                            let x = width / 2 + (60.0 * (ms as f64 * 0.005).sin()) as i32;
                            MoveToEx(item.dc, x, 24, null_mut());
                            LineTo(item.dc, x + 6, 24);
                        } else {
                            let mut path = [0u16; 2049];
                            let n = GetWindowTextW(item.hwnd, path.as_mut_ptr(), 2049);
                            let name = String::from_utf16_lossy(&path[..n as usize]);
                            if let Some(points) = crate::ui_layout::strokes(&name) {
                                let size = f64::from(width.min(height * 2) - 8);
                                for (start, x, y) in points {
                                    let x = width / 2 + ((x - 0.5) * size) as i32;
                                    let y = height / 2 + ((y - 0.5) * size / 2.) as i32;
                                    if start {
                                        MoveToEx(item.dc, x, y, null_mut());
                                    } else {
                                        LineTo(item.dc, x, y);
                                    }
                                }
                            } else {
                                MoveToEx(item.dc, width / 2, height / 2, null_mut());
                                for i in 1..=100 {
                                    let t = f64::from(i) * std::f64::consts::TAU / 100.0;
                                    let x = width / 2 + (70.0 * t.sin()) as i32;
                                    let y = height / 2 + (27.0 * (2.0 * t).sin()) as i32;
                                    LineTo(item.dc, x, y);
                                }
                            }
                        }
                        SelectObject(item.dc, old);
                        DeleteObject(pen);
                        return 1;
                    }
                    if chrome {
                        let pen = CreatePen(0, 2, p.title_text);
                        if !pen.is_null() {
                            let old = SelectObject(item.dc, pen);
                            let x = (item.rect.left + item.rect.right) / 2;
                            let y = (item.rect.top + item.rect.bottom) / 2;
                            let line = |x1, y1, x2, y2| {
                                MoveToEx(item.dc, x1, y1, null_mut());
                                LineTo(item.dc, x2, y2);
                            };
                            match item.id {
                                3001 => line(x - 6, y + 4, x + 7, y + 4),
                                3002 => {
                                    line(x - 6, y - 6, x + 6, y - 6);
                                    line(x + 6, y - 6, x + 6, y + 6);
                                    line(x + 6, y + 6, x - 6, y + 6);
                                    line(x - 6, y + 6, x - 6, y - 6);
                                }
                                _ => {
                                    line(x - 6, y - 6, x + 6, y + 6);
                                    line(x + 6, y - 6, x - 6, y + 6);
                                }
                            }
                            SelectObject(item.dc, old);
                            DeleteObject(pen);
                        }
                        if item.state & 0x10 != 0 {
                            draw_focus(item, p);
                        }
                        return 1;
                    }
                    let color_picker = (2000..2064).contains(&item.id)
                        && COLOR_IDS.with(Cell::get)[(item.id - 2000) as usize];
                    if color_picker
                        || (5400..5464).contains(&item.id)
                        || (5700..5828).contains(&item.id)
                    {
                        let border = THEME
                            .with(Cell::get)
                            .map_or(p.muted, |theme| rgb(theme.line));
                        let pen = CreatePen(0, 1, border);
                        let old = SelectObject(item.dc, pen);
                        let brush = SelectObject(item.dc, p.surface);
                        RoundRect(
                            item.dc,
                            0,
                            0,
                            item.rect.right,
                            item.rect.bottom,
                            p.radius * 2,
                            p.radius * 2,
                        );
                        SelectObject(item.dc, brush);
                        SelectObject(item.dc, old);
                        DeleteObject(pen);
                        SetBkMode(item.dc, 1);
                        SetTextColor(item.dc, p.text);
                        let font = SendMessageW(item.hwnd, 0x0031, 0, 0) as H;
                        let old = SelectObject(item.dc, font);
                        let mut label = [0u16; 2049];
                        let n = GetWindowTextW(item.hwnd, label.as_mut_ptr(), 2049);
                        let mut bounds = item.rect;
                        bounds.left += 12;
                        bounds.right -= 30;
                        if color_picker {
                            let value = String::from_utf16_lossy(&label[..n.max(0) as usize]);
                            if let Ok(color) = Color::parse(&value) {
                                let swatch = Rect {
                                    left: bounds.left,
                                    top: (bounds.bottom - 20) / 2,
                                    right: bounds.left + 24,
                                    bottom: (bounds.bottom + 20) / 2,
                                };
                                let brush = CreateSolidBrush(rgb(color));
                                FillRect(item.dc, &swatch, brush);
                                DeleteObject(brush);
                                bounds.left += 32;
                            }
                        }
                        DrawTextW(item.dc, label.as_ptr(), n, &mut bounds, 0x8824);
                        bounds.left = bounds.right;
                        bounds.right = item.rect.right - 5;
                        DrawTextW(item.dc, wide("⌄").as_ptr(), -1, &mut bounds, 0x0825);
                        SelectObject(item.dc, old);
                        if item.state & 0x10 != 0 {
                            draw_focus(item, p);
                        }
                        return 1;
                    }
                    let variant = if (1000..1064).contains(&item.id) {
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
                    let font = SendMessageW(item.hwnd, 0x0031, 0, 0) as H;
                    let old_font = if font.is_null() {
                        null_mut()
                    } else {
                        SelectObject(item.dc, font)
                    };
                    let mut label = [0u16; 2049];
                    let n = GetWindowTextW(item.hwnd, label.as_mut_ptr(), 2049);
                    let mut bounds = item.rect;
                    bounds.left += 5;
                    bounds.right -= 5;
                    let mut measured = bounds;
                    let height = DrawTextW(item.dc, label.as_ptr(), n, &mut measured, 0x0c11);
                    bounds.top += ((bounds.bottom - bounds.top - height) / 2).max(0);
                    DrawTextW(item.dc, label.as_ptr(), n, &mut bounds, 0x0811);
                    if !old_font.is_null() {
                        SelectObject(item.dc, old_font);
                    }
                    if item.state & 0x10 != 0 {
                        draw_focus(item, p);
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
            if (2000..2064).contains(&(w & 0xffff))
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
                        RESPONSE.with(|r| r.set((w & 0xffff) as i32 - 2000));
                    }
                }
            }
            0
        }
        0x0111 if ((5300..5364).contains(&w) || (5600..5664).contains(&w)) && l != 0 => {
            unsafe {
                let on = GetWindowTextLengthW(l as H) == 4;
                SetWindowTextW(l as H, wide(if on { "false" } else { "true" }).as_ptr());
                redraw(l as H);
            }
            RESPONSE.with(|r| r.set(w as i32 - if w >= 5600 { 5600 } else { 5300 }));
            0
        }
        0x0111 if (5700..5828).contains(&w) && l != 0 => {
            unsafe { temporal_picker(hwnd, l as H, w < 5764) };
            0
        }
        0x0111 if (5400..5464).contains(&w) && l != 0 => {
            unsafe {
                let index = w - 5400;
                let options = SELECT_OPTIONS
                    .with(|all| all.borrow().get(index).cloned())
                    .unwrap_or_default();
                let menu = CreatePopupMenu();
                if !menu.is_null() {
                    let labels: Vec<_> = options.iter().map(|s| wide(s)).collect();
                    let mut r = std::mem::zeroed::<Rect>();
                    GetWindowRect(l as H, &mut r);
                    MENU_WIDTH.with(|width| width.set((r.right - r.left).max(160) as u32));
                    for (i, label) in labels.iter().enumerate() {
                        AppendMenuW(menu, 0x0100, i + 1, label.as_ptr());
                    }
                    let choice =
                        TrackPopupMenu(menu, 0x0102, r.left, r.bottom, 0, hwnd, std::ptr::null());
                    DestroyMenu(menu);
                    if choice > 0 {
                        if let Some(label) = labels.get(choice as usize - 1) {
                            SetWindowTextW(l as H, label.as_ptr());
                            RESPONSE.with(|r| r.set(index as i32));
                        }
                    }
                }
            }
            0
        }
        0x0114 if l != 0 && w & 0xffff == 8 => {
            let id = unsafe { GetDlgCtrlID(l as H) };
            if (2000..2064).contains(&id) {
                RESPONSE.with(|r| r.set(id - 2000));
            }
            0
        }
        0x0111 if (1000..1064).contains(&(w & 0xffff)) && w >> 16 == 0 => {
            RESPONSE.with(|r| r.set((w & 0xffff) as i32 - 1000));
            0
        }
        0x0010 => {
            RESPONSE.with(|r| r.set(-2));
            0
        }
        0x0201 | 0x0200 if CHROME.with(Cell::get).is_some_and(|c| c.parent == hwnd) => {
            if let Some(c) = CHROME.with(Cell::get) {
                unsafe {
                    let mut r = std::mem::zeroed::<Rect>();
                    GetClientRect(hwnd, &mut r);
                    let x = l as i16 as i32;
                    let y = (l >> 16) as i16 as i32;
                    let height = (r.bottom - c.height).max(1);
                    let max = (c.body_height - height).max(0);
                    if msg == 0x0201 && max > 0 && x >= r.right - 12 && y >= c.height {
                        DRAG_SCROLL.with(|drag| drag.set(true));
                        SetCapture(hwnd);
                    }
                    if DRAG_SCROLL.with(Cell::get) {
                        let (_, thumb) = scrollbar_thumb(height, c.body_height, 0);
                        let travel = (height - thumb).max(1);
                        let position = (y - c.height - thumb / 2).clamp(0, travel);
                        scroll_to(
                            c,
                            (i64::from(position) * i64::from(max) / i64::from(travel)) as i32,
                        );
                    }
                }
            }
            0
        }
        0x0202 | 0x0215 if DRAG_SCROLL.with(Cell::get) => {
            DRAG_SCROLL.with(|drag| drag.set(false));
            if msg == 0x0202 {
                unsafe {
                    ReleaseCapture();
                }
            }
            0
        }
        0x0115 | 0x020a => {
            if let Some(c) = CHROME.with(Cell::get) {
                let (old, max) = SCROLL.with(Cell::get);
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
                };
                unsafe { scroll_to(c, next) };
            }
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
        let mut work = std::mem::zeroed::<Rect>();
        let work_height = if SystemParametersInfoW(0x0030, 0, &mut work as *mut Rect as H, 0) != 0 {
            (work.bottom - work.top - 120).clamp(240, 650)
        } else {
            650
        };
        let viewport = form.height.clamp(240, work_height);
        let max_scroll = (form.height - viewport).max(0);
        SCROLL.with(|s| s.set((0, max_scroll)));
        DRAG_SCROLL.with(|drag| drag.set(false));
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
            style | 0x02000000,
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
            EDIT_FRAMES.with(|f| f.borrow_mut().clear());
            return Err("cannot create INFINITE native window".into());
        }
        // Keep system title-bar accessibility while matching the app theme.
        let dark = i32::from(layout.dark);
        let value = (&dark as *const i32).cast();
        if DwmSetWindowAttribute(window, 20, value, 4) != 0 {
            DwmSetWindowAttribute(window, 19, value, 4);
        }
        let fonts = Fonts::new(form.palette);
        let result = (|| {
            let font = fonts.body();
            let content = CreateWindowExW(
                0x10000,
                class.as_ptr(),
                wide("").as_ptr(),
                0x50000000 | 0x02000000 | 0x04000000,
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
                    0x50000200 | 0x04000000,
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
                            0x5001000b | 0x04000000,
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
            fit_host(chrome, form.width, style);
            resize_chrome(chrome);
            let mut controls = Controls::create(&form, content, instance, &fonts)?;
            ShowWindow(window, 5);
            UpdateWindow(window);
            if smoke {
                smoke_geometry(chrome)?;
                for &widget in &controls.widgets {
                    if GetDlgCtrlID(widget) == 5107 {
                        SendMessageW(widget, 0x020a, ((-120i16 as u16) as usize) << 16, 0);
                        if SendMessageW(widget, 0x00ce, 0, 0) <= 0 {
                            return Err("themed text scrollbar did not scroll".into());
                        }
                        SendMessageW(widget, 0x020a, 120usize << 16, 0);
                    }
                }
                for (i, action) in form.actions.iter().enumerate() {
                    if matches!(
                        action.input.as_str(),
                        "select" | "checkbox" | "date" | "time"
                    ) {
                        let initial = controls.read(&form, i)?;
                        if initial != action.initial {
                            return Err("themed control lost its initial value".into());
                        }
                        if action.input == "checkbox" {
                            let entry = controls.entries[i];
                            SendMessageW(entry, 0x00f5, 0, 0);
                            if controls.read(&form, i)? == initial
                                || RESPONSE.with(Cell::get) != i as i32
                            {
                                return Err("themed checkbox does not dispatch".into());
                            }
                            SendMessageW(entry, 0x00f5, 0, 0);
                            RESPONSE.with(|r| r.set(-1));
                        }
                    }
                }
            }
            if host {
                // Preserve the selected language without painting a blue
                // selection across the entire field on initial presentation.
                SetFocus(window);
            } else if let Some(&entry) = controls.entries.first().filter(|h| !h.is_null()) {
                SetFocus(entry);
            }
            let mut smoke_steps = 0;
            let mut poll = false;
            loop {
                RESPONSE.with(|r| r.set(-1));
                // Debug-only installer screenshot handshake; never runs in a release binary.
                #[cfg(debug_assertions)]
                if smoke && host {
                    smoke_capture(window, smoke_steps)?;
                }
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
                            if (2000..2064).contains(&id)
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
                        if msg.message == 0x0100 && matches!(msg.wparam, 0x26 | 0x28) {
                            let id = GetDlgCtrlID(msg.hwnd);
                            if (5400..5464).contains(&id) {
                                SendMessageW(msg.hwnd, 0x00f5, 0, 0);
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
                        configure_controls(&next);
                        resize_chrome(chrome);
                        let rebuilt = Controls::create(&next, content, instance, &fonts);
                        SendMessageW(content, 0x000b, 1, 0);
                        ShowWindow(content, 5);
                        redraw(content);
                        controls = rebuilt?;
                    }
                    if form.height != next.height {
                        fit_host(chrome, next.width, style);
                        if host {
                            scroll_to(chrome, 0);
                        }
                    }
                    if form.window.title != next.window.title {
                        let title = wide(&next.window.title);
                        SetWindowTextW(window, title.as_ptr());
                        if !chrome.title.is_null() {
                            SetWindowTextW(chrome.title, title.as_ptr());
                        }
                    }
                    form = next;
                    if smoke {
                        smoke_geometry(chrome)?;
                    }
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
        PLACEMENTS.with(|p| p.borrow_mut().clear());
        DestroyWindow(window);
        drop(fonts);
        PAINT.with(|p| p.set(None));
        THEME.with(|t| t.set(None));
        SURFACES.with(|s| s.borrow_mut().clear());
        EDIT_FRAMES.with(|f| f.borrow_mut().clear());
        for brush in [paint.bg, paint.surface, paint.title, paint.raised] {
            DeleteObject(brush);
        }
        result
    }
}

#[cfg(debug_assertions)]
unsafe fn smoke_capture(window: H, step: usize) -> Result<()> {
    let Some(dir) = std::env::var_os("INFINITE_NATIVE_SMOKE_CAPTURE") else {
        return Ok(());
    };
    let dir = std::path::PathBuf::from(dir);
    let ready = dir.join(format!("step-{step}.ready"));
    let captured = dir.join(format!("step-{step}.captured"));
    unsafe {
        RedrawWindow(
            window,
            std::ptr::null(),
            null_mut(),
            0x0001 | 0x0004 | 0x0080 | 0x0100,
        );
    }
    std::fs::write(ready, b"ready").map_err(|e| e.to_string())?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !captured.is_file() {
        if std::time::Instant::now() >= deadline {
            return Err("Installer screenshot handshake timed out".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    Ok(())
}

unsafe fn smoke_geometry(c: Chrome) -> Result<()> {
    unsafe {
        let old = SCROLL.with(Cell::get).0;
        for offset in [0, i32::MAX, 0, old] {
            scroll_to(c, offset);
            let actual = SCROLL.with(Cell::get).0;
            let mut origin = Point { x: 0, y: 0 };
            if ClientToScreen(c.content, &mut origin) == 0 {
                return Err("cannot inspect native content geometry".into());
            }
            let valid = PLACEMENTS.with(|placements| {
                placements.borrow().iter().all(|p| {
                    let mut rect = std::mem::zeroed::<Rect>();
                    GetWindowRect(p.hwnd, &mut rect) != 0
                        && rect.left - origin.x == p.x
                        && rect.top - origin.y == p.y - actual
                })
            });
            if !valid {
                return Err("native child position drifted while scrolling".into());
            }
            UpdateWindow(c.parent);
            UpdateWindow(c.content);
        }
        Ok(())
    }
}

fn edit_field(kind: Kind) -> bool {
    matches!(kind, Kind::Input(_) | Kind::Password(_) | Kind::Number(_))
}

fn placement(c: &Control, hwnd: H, body_size: i32) -> Placement {
    let mut rect = Placement {
        hwnd,
        x: c.x,
        y: c.y,
        w: c.w,
        h: c.h,
    };
    if edit_field(c.kind) {
        let inset = 10.min(c.w / 4);
        rect.h = (body_size + 6).min(c.h);
        rect.y += (c.h - rect.h) / 2;
        rect.x += inset;
        rect.w -= inset * 2;
    }
    rect
}

fn configure_controls(form: &Form) {
    SELECT_OPTIONS.with(|options| {
        *options.borrow_mut() = form.actions.iter().map(|a| a.options.clone()).collect();
    });
    SHADOW.with(|value| value.set(form.window.shadow));
    SURFACES.with(|s| *s.borrow_mut() = form.surfaces.clone());
    let mut button_styles = [Variant::Primary; 64];
    for c in &form.controls {
        if let Kind::Trigger(index) = c.kind {
            button_styles[index] = c.variant;
        }
    }
    BUTTON_STYLES.with(|s| s.set(button_styles));
    let mut color_ids = [false; 64];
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
            let scroll_items = super::SCROLL_ITEMS.replace('\n', "\r\n");
            for c in &form.controls {
                let (class_name, style, ex, mut id) = match c.kind {
                    Kind::Heading | Kind::Label | Kind::ListItem => ("STATIC", 0x0080, 0, 0),
                    Kind::Widget => match c.text.as_str() {
                        "media" => ("BUTTON", 0x0001000b, 0, 5109),
                        "file" => ("BUTTON", 0x0001000b, 0, 5100),
                        "tone" => ("BUTTON", 0x0001000b, 0, 5101),
                        "clock" => ("STATIC", 0x0081, 0, 5102),
                        "utc" => ("STATIC", 0x0081, 0, 5103),
                        "motion" => ("STATIC", 0x000d, 0, 5104),
                        "video" => ("STATIC", 0x000d, 0, 5105),
                        "poster" => ("STATIC", 0x000d, 0, 5106),
                        "scroll" => ("EDIT", 0x00010844, 0, 5107),
                        fx => {
                            let id = crate::ui_layout::EFFECTS.iter().position(|v| *v == fx);
                            ("STATIC", 0x000d, 0, id.map_or(5108, |i| 5200 + i))
                        }
                    },
                    Kind::Code => ("STATIC", 0x000d, 0, 5501),
                    Kind::Caption => ("STATIC", 0x0080, 0, 4001),
                    Kind::Badge => (
                        "STATIC",
                        0x000d,
                        0,
                        match c.variant {
                            Variant::Secondary => 5510,
                            Variant::Danger => 5511,
                            Variant::Outline => 5512,
                            Variant::Chip => 5513,
                            _ => 5502,
                        },
                    ),
                    Kind::Callout => ("STATIC", 0x000d, 0, 5503),
                    Kind::Divider => ("STATIC", 0x000d, 0, 5504),
                    Kind::Progress(_) => ("STATIC", 0x000d, 0, 5500),
                    Kind::Input(index) => ("EDIT", 0x00010080, 0, 2000 + index),
                    Kind::Date(index) => ("BUTTON", 0x0001000b, 0, 5700 + index),
                    Kind::Time(index) => ("BUTTON", 0x0001000b, 0, 5764 + index),
                    Kind::Color(index) => ("BUTTON", 0x0001000b, 0, 2000 + index),
                    Kind::Password(index) => ("EDIT", 0x000100a0, 0, 2000 + index),
                    Kind::Number(index) => ("EDIT", 0x00012080, 0, 2000 + index),
                    Kind::Checkbox(index) => ("BUTTON", 0x0001000b, 0, 5600 + index),
                    Kind::Switch(index) => ("BUTTON", 0x0001000b, 0, 5300 + index),
                    Kind::Select(index) => ("BUTTON", 0x0001000b, 0, 5400 + index),
                    Kind::Slider(index) => ("msctls_trackbar32", 0x00010005, 0, 2000 + index),
                    Kind::Button(index) | Kind::Trigger(index) => {
                        ("BUTTON", 0x0001000b, 0, 1000 + index)
                    }
                };
                if matches!(
                    c.kind,
                    Kind::Heading | Kind::Label | Kind::ListItem | Kind::Caption
                ) {
                    if let Some(surface) = form.surface_at(c) {
                        id = match (c.kind, surface.raised) {
                            (Kind::Caption, true) => 4006,
                            (Kind::Caption, false) => 4005,
                            (_, true) => 4004,
                            (_, false) => 4003,
                        };
                    }
                }
                let class_name = wide(class_name);
                let label = wide(if c.kind == Kind::Widget {
                    match id {
                        5100 => "Choose file",
                        5109 => "▶  Play local file",
                        5108 => &c.text,
                        5101 => "▶  Audio · WAV",
                        5107 => &scroll_items,
                        _ => "",
                    }
                } else if matches!(c.kind, Kind::Slider(_)) {
                    ""
                } else {
                    &c.text
                });
                let pos = placement(c, null_mut(), form.palette.body_size);
                let child = CreateWindowExW(
                    ex,
                    class_name.as_ptr(),
                    label.as_ptr(),
                    style | 0x50000000 | 0x04000000,
                    pos.x,
                    pos.y - offset,
                    pos.w,
                    pos.h,
                    content,
                    id as H,
                    instance,
                    null_mut(),
                );
                if child.is_null() {
                    return Err("cannot create a native Win32 widget".into());
                }
                if matches!(id, 5102..=5105 | 5201..=5208) {
                    refresh_widget(child, 0, 0, 0);
                    let interval = if id < 5104 { 500 } else { 80 };
                    SetTimer(child, 1, interval, refresh_widget as *const c_void);
                }
                widgets.push(child);
                SendMessageW(child, 0x0030, fonts.for_kind(c.kind) as usize, 1);
                if id == 5107 {
                    if SetWindowSubclass(child, scroll_edit_proc, 1, 0) == 0 {
                        return Err("cannot install themed scroll control".into());
                    }
                    scroll_edit_inset(child);
                }
                match c.kind {
                    Kind::Date(index) | Kind::Time(index) => {
                        entries[index] = child;
                    }
                    Kind::Color(index) => {
                        entries[index] = child;
                    }
                    Kind::Input(index) | Kind::Password(index) | Kind::Number(index) => {
                        SendMessageW(child, 0x00c5, 4096, 0);
                        entries[index] = child;
                    }
                    Kind::Switch(index) | Kind::Checkbox(index) | Kind::Select(index) => {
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
                    _ => {}
                }
            }
            record_placements(form, &widgets);
            Ok(Self { widgets, entries })
        }
    }

    unsafe fn destroy(&self) {
        unsafe {
            PLACEMENTS.with(|p| p.borrow_mut().clear());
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
                "switch" => Some((GetWindowTextLengthW(entry) == 4).to_string()),
                "checkbox" => Some((GetWindowTextLengthW(entry) == 4).to_string()),
                "slider" => Some(SendMessageW(entry, 0x0400, 0, 0).to_string()),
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
            let geometry_changed = old
                .controls
                .iter()
                .zip(&next.controls)
                .any(|(a, b)| (a.x, a.y, a.w, a.h) != (b.x, b.y, b.w, b.h));
            if geometry_changed {
                record_placements(next, &self.widgets);
                position_widgets(SCROLL.with(Cell::get).0);
            }
            for ((previous, current), &widget) in
                old.controls.iter().zip(&next.controls).zip(&self.widgets)
            {
                if previous.text != current.text || previous.kind != current.kind {
                    update_value(widget, current, next)?;
                }
            }
            if geometry_changed {
                if let Some(c) = CHROME.with(Cell::get) {
                    redraw(c.content);
                }
            }
        }
        Ok(())
    }
}

fn record_placements(form: &Form, widgets: &[H]) {
    EDIT_FRAMES.with(|frames| {
        *frames.borrow_mut() = form
            .controls
            .iter()
            .filter(|c| edit_field(c.kind))
            .map(|c| Rect {
                left: c.x,
                top: c.y,
                right: c.x + c.w,
                bottom: c.y + c.h,
            })
            .collect();
    });
    PLACEMENTS.with(|p| {
        *p.borrow_mut() = form
            .controls
            .iter()
            .zip(widgets)
            .map(|(c, &hwnd)| placement(c, hwnd, form.palette.body_size))
            .collect();
    });
}

unsafe fn update_value(widget: H, c: &Control, _form: &Form) -> Result<()> {
    unsafe {
        match c.kind {
            Kind::Checkbox(_) => {
                SetWindowTextW(widget, wide(&c.text).as_ptr());
                InvalidateRect(widget, std::ptr::null(), 0);
            }
            Kind::Slider(_) => {
                SendMessageW(
                    widget,
                    0x0405,
                    1,
                    c.text.parse().map_err(|_| "invalid slider")?,
                );
            }
            Kind::Progress(_) => {
                SetWindowTextW(widget, wide(&c.text).as_ptr());
                InvalidateRect(widget, std::ptr::null(), 0);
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
    fonts: [H; 5],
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
                    make(palette.body_size, 620, "Segoe UI"),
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
            Kind::Button(_) | Kind::Trigger(_) => self.get(4),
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

#[cfg(test)]
mod tests {
    use super::scrollbar_thumb;

    #[test]
    fn thumb_is_proportional_and_reaches_both_ends() {
        assert_eq!(scrollbar_thumb(300, 900, 0), (0, 100));
        assert_eq!(scrollbar_thumb(300, 900, 600), (200, 100));
        assert_eq!(scrollbar_thumb(300, 900, 300), (100, 100));
        assert_eq!(scrollbar_thumb(300, 200, 0), (0, 300));
        assert_eq!(scrollbar_thumb(10, 10000, 9000), (0, 10));
    }
}
