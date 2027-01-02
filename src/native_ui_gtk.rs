//! GTK 3 native widget adapter. The system library is loaded only when a
//! native desktop is requested; headless CLI operation has no GTK dependency.
use super::{can_reuse, smoke_action, Control, Form, Kind, React, Result, CLOSE, TICK};
use crate::ui_theme::Variant;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
type P = *mut c_void;
type I = c_int;
#[repr(C)]
struct Rgba {
    red: f64,
    green: f64,
    blue: f64,
    alpha: f64,
}

#[link(name = "dl")]
unsafe extern "C" {
    fn dlclose(handle: P) -> I;
    fn dlopen(name: *const c_char, flags: I) -> P;
    fn dlsym(handle: P, name: *const c_char) -> P;
}
macro_rules! api {
    ($($name:ident : ($($arg:ty),*) -> $ret:ty),* $(,)?) => {
        struct Api { $($name: unsafe extern "C" fn($($arg),*) -> $ret,)* }
        impl Api {
            fn load() -> Result<Self> {
                // Keep the toolkit loaded until process exit: GTK may retain
                // global types and callbacks after the final window closes.
                let handle = unsafe { dlopen(c"libgtk-3.so.0".as_ptr(), 2) };
                if handle.is_null() { return Err("native Linux UI requires the installed GTK 3 system library".into()); }
                Ok(Self {
                    $($name: {
                        let symbol = unsafe { dlsym(handle, concat!(stringify!($name),"\0").as_ptr().cast()) };
                        if symbol.is_null() { return Err(concat!("missing GTK symbol ",stringify!($name)).into()); }
                        unsafe { std::mem::transmute::<P, unsafe extern "C" fn($($arg),*) -> $ret>(symbol) }
                    },)*
                })
            }
        }
    }
}
api! {
    gtk_widget_add_tick_callback: (P,unsafe extern "C" fn(P,P,P)->I,P,P) -> u32,
    gtk_file_chooser_get_filename: (P) -> *mut c_char,
    gtk_widget_set_tooltip_text: (P,*const c_char) -> (),
    gtk_file_chooser_button_new: (*const c_char,I) -> P,
    gtk_label_set_selectable: (P,I) -> (),
    gtk_drawing_area_new: () -> P,
    gtk_widget_queue_draw: (P) -> (),
    gtk_widget_get_allocated_width: (P) -> I,
    gtk_widget_get_allocated_height: (P) -> I,
    g_get_monotonic_time: () -> i64,
    cairo_set_source_rgba: (P,f64,f64,f64,f64) -> (),
    cairo_translate: (P,f64,f64) -> (),
    cairo_scale: (P,f64,f64) -> (),
    cairo_rotate: (P,f64) -> (),
    cairo_move_to: (P,f64,f64) -> (),
    cairo_line_to: (P,f64,f64) -> (),
    cairo_set_line_width: (P,f64) -> (),
    cairo_stroke: (P) -> (),
    cairo_fill: (P) -> (),
    cairo_arc: (P,f64,f64,f64,f64,f64) -> (),
    g_get_real_time: () -> i64,
    g_object_get_data: (P,*const c_char) -> P,
    g_object_set_data: (P,*const c_char,P) -> (),
    g_date_time_new_now_local: () -> P,
    g_date_time_new_now_utc: () -> P,
    g_date_time_format: (P,*const c_char) -> *mut c_char,
    g_date_time_unref: (P) -> (),
    g_free: (P) -> (),
    gdk_pixbuf_loader_new: () -> P,
    gdk_pixbuf_loader_write: (P,*const u8,usize,P) -> I,
    gdk_pixbuf_loader_close: (P,P) -> I,
    gdk_pixbuf_loader_get_animation: (P) -> P,
    gdk_pixbuf_loader_get_pixbuf: (P) -> P,
    gtk_image_new_from_animation: (P) -> P,
    gtk_image_new_from_pixbuf: (P) -> P,
    gtk_css_provider_new: () -> P,
    gtk_css_provider_load_from_data: (P,*const c_char,isize,P) -> I,
    gtk_widget_get_style_context: (P) -> P,
    gtk_style_context_add_class: (P,*const c_char) -> (),
    gtk_widget_get_screen: (P) -> P,
    gtk_style_context_add_provider_for_screen: (P,P,u32) -> (),
    gtk_style_context_remove_provider_for_screen: (P,P) -> (),
    g_object_unref: (P) -> (),
    g_timeout_add: (u32,unsafe extern "C" fn(P)->I,P) -> u32,
    g_source_remove: (u32) -> I,
    gtk_dialog_response: (P,I) -> (),
    gtk_button_new_with_label: (*const c_char) -> P,
    gtk_button_clicked: (P) -> (),
    g_signal_connect_data: (P,*const c_char,*const c_void,P,P,u32) -> usize,
    gtk_check_button_new: () -> P,
    gtk_toggle_button_set_active: (P,I) -> (),
    gtk_toggle_button_get_active: (P) -> I,
    gtk_switch_new: () -> P,
    gtk_switch_set_active: (P,I) -> (),
    gtk_switch_get_active: (P) -> I,
    gtk_combo_box_text_new: () -> P,
    gtk_combo_box_text_append_text: (P,*const c_char) -> (),
    gtk_combo_box_set_active: (P,I) -> (),
    gtk_combo_box_get_active: (P) -> I,
    gtk_scale_new_with_range: (I,f64,f64,f64) -> P,
    gtk_range_set_value: (P,f64) -> (),
    gtk_range_get_value: (P) -> f64,
    gtk_spin_button_new_with_range: (f64,f64,f64) -> P,
    gtk_spin_button_set_value: (P,f64) -> (),
    gtk_spin_button_get_value_as_int: (P) -> I,
    gtk_calendar_new: () -> P,
    gtk_calendar_select_month: (P,u32,u32) -> (),
    gtk_calendar_select_day: (P,u32) -> (),
    gtk_calendar_get_date: (P,*mut u32,*mut u32,*mut u32) -> (),
    gtk_color_button_new_with_rgba: (*const Rgba) -> P,
    gtk_color_chooser_get_rgba: (P,*mut Rgba) -> (),
    gtk_color_chooser_set_rgba: (P,*const Rgba) -> (),
    gtk_entry_set_visibility: (P,I) -> (),
    gtk_init_check: (P,P) -> I,
    gtk_dialog_new: () -> P,
    gtk_dialog_get_content_area: (P) -> P,
    gtk_dialog_run: (P) -> I,
    gtk_window_set_title: (P,*const c_char) -> (),
    gtk_window_resize: (P,I,I) -> (),
    gtk_window_set_default_size: (P,I,I) -> (),
    gtk_window_set_resizable: (P,I) -> (),
    gtk_frame_new: (*const c_char) -> P,
    gtk_fixed_new: () -> P,
    gtk_fixed_put: (P,P,I,I) -> (),
    gtk_fixed_move: (P,P,I,I) -> (),
    gtk_scrolled_window_new: (P,P) -> P,
    gtk_scrolled_window_set_overlay_scrolling: (P,I) -> (),
    gtk_container_add: (P,P) -> (),
    gtk_box_pack_start: (P,P,I,I,u32) -> (),
    gtk_label_new: (*const c_char) -> P,
    gtk_label_set_text: (P,*const c_char) -> (),
    gtk_button_set_label: (P,*const c_char) -> (),
    gtk_label_set_line_wrap: (P,I) -> (),
    gtk_label_set_xalign: (P,f32) -> (),
    gtk_entry_new: () -> P,
    gtk_entry_set_text: (P,*const c_char) -> (),
    gtk_entry_set_max_length: (P,I) -> (),
    gtk_entry_get_text: (P) -> *const c_char,
    gtk_progress_bar_new: () -> P,
    gtk_progress_bar_set_fraction: (P,f64) -> (),
    gtk_progress_bar_set_show_text: (P,I) -> (),
    gtk_separator_new: (I) -> P,
    gtk_widget_set_size_request: (P,I,I) -> (),
    gtk_widget_show_all: (P) -> (),
    gtk_widget_destroy: (P) -> (),
    gtk_events_pending: () -> I,
    gtk_main_iteration_do: (I) -> I,
}
struct Callback {
    dialog: P,
    response: I,
    send: unsafe extern "C" fn(P, I),
    fired: bool,
}
unsafe extern "C" fn tick(data: P) -> I {
    unsafe {
        let callback = &*(data as *const Callback);
        (callback.send)(callback.dialog, 900);
    }
    1
}
unsafe extern "C" fn click(_: P, data: P) {
    unsafe {
        let c = &mut *(data as *mut Callback);
        c.fired = true;
        (c.send)(c.dialog, c.response);
    }
}
// GObject notify passes a GParamSpec before its callback data.
unsafe extern "C" fn notify_active(widget: P, _: P, data: P) {
    unsafe { click(widget, data) }
}

static API: std::sync::OnceLock<Result<Api>> = std::sync::OnceLock::new();

unsafe extern "C" fn clock_frame(label: P, _: P, mode: P) -> I {
    let Some(Ok(a)) = API.get() else { return 0 };
    unsafe {
        let second = ((a.g_get_real_time)() / 1_000_000) as P;
        let key = c"inf-clock-second".as_ptr();
        if (a.g_object_get_data)(label, key) == second {
            return 1;
        }
        (a.g_object_set_data)(label, key, second);
        let now = if mode.is_null() {
            (a.g_date_time_new_now_local)()
        } else {
            (a.g_date_time_new_now_utc)()
        };
        if !now.is_null() {
            let time = (a.g_date_time_format)(now, c"%H:%M:%S".as_ptr());
            if !time.is_null() {
                (a.gtk_label_set_text)(label, time);
                (a.g_free)(time.cast());
            }
            (a.g_date_time_unref)(now);
        }
    }
    1
}

unsafe extern "C" fn tone_click(_: P, _: P) {
    static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    use std::sync::atomic::Ordering;
    if BUSY.swap(true, Ordering::Relaxed) {
        return;
    }
    if std::thread::Builder::new()
        .spawn(|| {
            play_tone();
            BUSY.store(false, Ordering::Relaxed);
        })
        .is_err()
    {
        BUSY.store(false, Ordering::Relaxed);
    }
}

fn play_tone() {
    // Optional PulseAudio simple API, including PipeWire's compatibility server.
    #[repr(C)]
    struct Spec {
        format: I,
        rate: u32,
        channels: u8,
    }
    unsafe {
        let lib = dlopen(c"libpulse-simple.so.0".as_ptr(), 2);
        if lib.is_null() {
            return;
        }
        let open = dlsym(lib, c"pa_simple_new".as_ptr());
        let write = dlsym(lib, c"pa_simple_write".as_ptr());
        let drain = dlsym(lib, c"pa_simple_drain".as_ptr());
        let free = dlsym(lib, c"pa_simple_free".as_ptr());
        let null = std::ptr::null_mut();
        if ![open, write, drain, free].contains(&null) {
            let open: unsafe extern "C" fn(
                P,
                *const c_char,
                I,
                P,
                *const c_char,
                *const Spec,
                P,
                P,
                P,
            ) -> P = std::mem::transmute(open);
            let write: unsafe extern "C" fn(P, *const u8, usize, P) -> I =
                std::mem::transmute(write);
            let drain: unsafe extern "C" fn(P, P) -> I = std::mem::transmute(drain);
            let free: unsafe extern "C" fn(P) = std::mem::transmute(free);
            let spec = Spec {
                format: 3,
                rate: 8000,
                channels: 1,
            };
            let stream = open(
                null,
                c"INFINITE".as_ptr(),
                1,
                null,
                c"Test tone".as_ptr(),
                &spec,
                null,
                null,
                null,
            );
            if !stream.is_null() {
                let wav = super::TONE;
                if let Some(pos) = wav.windows(4).position(|v| v == b"data") {
                    let pcm = &wav[pos + 8..];
                    write(stream, pcm.as_ptr(), pcm.len(), null);
                    drain(stream, null);
                }
                free(stream);
            }
        }
        dlclose(lib);
    }
}

unsafe extern "C" fn animate(w: P, _: P, _: P) -> I {
    if let Some(Ok(a)) = API.get() {
        unsafe { (a.gtk_widget_queue_draw)(w) };
    }
    1
}

unsafe extern "C" fn draw_mark(w: P, ctx: P, data: P) -> I {
    let Some(Ok(a)) = API.get() else { return 0 };
    unsafe {
        let id = data as usize;
        let width = f64::from((a.gtk_widget_get_allocated_width)(w));
        let height = f64::from((a.gtk_widget_get_allocated_height)(w));
        let fx = (id & 15) < 9;
        let seconds = (a.g_get_monotonic_time)() as f64 / 1_000_000.0;
        let [x, y, sx, sy, angle, alpha] = super::motion(id & 15, seconds);
        let ink = if id & 16 != 0 { 0.94 } else { 0.08 };
        (a.cairo_translate)(ctx, width / 2.0 + x, height / 2.0 + y);
        (a.cairo_scale)(ctx, sx, sy);
        (a.cairo_rotate)(ctx, angle);
        (a.cairo_set_source_rgba)(ctx, ink, ink, ink, alpha);
        if fx {
            let unit = std::f64::consts::FRAC_PI_2;
            for (i, (cx, cy)) in [(10., -10.), (10., 10.), (-10., 10.), (-10., -10.)]
                .iter()
                .enumerate()
            {
                let end = i as f64 * unit;
                (a.cairo_arc)(ctx, *cx, *cy, 11., end - unit, end);
            }
            (a.cairo_fill)(ctx);
            let bg = 1.0 - ink;
            (a.cairo_set_source_rgba)(ctx, bg, bg, bg, alpha);
        }
        let r = if fx { 11.0 } else { (width * 0.39).min(98.0) };
        (a.cairo_set_line_width)(ctx, if fx { 2.5 } else { 7.0 });
        (a.cairo_move_to)(ctx, 0.0, 0.0);
        for i in 1..=120 {
            let t = f64::from(i) * std::f64::consts::TAU / 120.0;
            (a.cairo_line_to)(ctx, r * t.sin(), 0.46 * r * (2.0 * t).sin());
        }
        (a.cairo_stroke)(ctx);
    }
    1
}

unsafe extern "C" fn media_selected(w: P, _: P) {
    let Some(Ok(a)) = API.get() else { return };
    unsafe {
        use std::os::unix::ffi::OsStrExt;
        let path = (a.gtk_file_chooser_get_filename)(w);
        if !path.is_null() {
            let file = std::ffi::OsStr::from_bytes(CStr::from_ptr(path).to_bytes());
            let success = super::play_local(std::path::Path::new(file));
            (a.g_free)(path.cast());
            let hint = if success {
                c"Playing"
            } else {
                c"Install ffplay to play local files"
            };
            (a.gtk_widget_set_tooltip_text)(w, hint.as_ptr());
        }
    }
}

unsafe extern "C" fn drop_path(data: P, _: P) {
    unsafe { drop(Box::from_raw(data.cast::<String>())) };
}

unsafe extern "C" fn draw_path(w: P, ctx: P, data: P) -> I {
    let Some(Ok(a)) = API.get() else { return 0 };
    unsafe {
        let path = &*data.cast::<String>();
        let ink = if path.starts_with('1') { 0.94 } else { 0.08 };
        (a.cairo_set_source_rgba)(ctx, ink, ink, ink, 1.0);
        (a.cairo_set_line_width)(ctx, 3.0);
        let width = f64::from((a.gtk_widget_get_allocated_width)(w));
        let height = f64::from((a.gtk_widget_get_allocated_height)(w));
        let size = width.min(height * 2.) - 6.;
        for (start, x, y) in crate::ui_layout::strokes(&path[1..]).unwrap_or_default() {
            let draw = if start {
                a.cairo_move_to
            } else {
                a.cairo_line_to
            };
            draw(
                ctx,
                width / 2. + (x - 0.5) * size,
                height / 2. + (y - 0.5) * size / 2.,
            );
        }
        (a.cairo_stroke)(ctx);
    }
    1
}

unsafe fn local_widget(a: &Api, name: &str, dark: bool) -> P {
    unsafe {
        let null = std::ptr::null_mut();
        match name {
            "media" => {
                let w = (a.gtk_file_chooser_button_new)(c"Play local media".as_ptr(), 0);
                (a.g_signal_connect_data)(
                    w,
                    c"file-set".as_ptr(),
                    media_selected as *const c_void,
                    null,
                    null,
                    0,
                );
                w
            }
            path if path.starts_with("draw:") => {
                let w = (a.gtk_drawing_area_new)();
                let data = Box::new(format!("{}{path}", u8::from(dark)));
                (a.g_signal_connect_data)(
                    w,
                    c"draw".as_ptr(),
                    draw_path as *const c_void,
                    Box::into_raw(data).cast(),
                    drop_path as *const c_void as P,
                    0,
                );
                w
            }
            "file" => (a.gtk_file_chooser_button_new)(c"Choose file".as_ptr(), 0),
            "tone" => {
                let w = (a.gtk_button_new_with_label)(c"▶  Audio · WAV".as_ptr());
                (a.g_signal_connect_data)(
                    w,
                    c"clicked".as_ptr(),
                    tone_click as *const c_void,
                    null,
                    null,
                    0,
                );
                w
            }
            "scroll" => {
                let w = (a.gtk_scrolled_window_new)(null, null);
                let label = (a.gtk_label_new)(text(super::SCROLL_ITEMS).as_ptr());
                (a.gtk_label_set_selectable)(label, 1);
                (a.gtk_label_set_xalign)(label, 0.0);
                (a.gtk_scrolled_window_set_overlay_scrolling)(w, 0);
                (a.gtk_container_add)(w, label);
                w
            }
            "video" | "poster" => {
                let loader = (a.gdk_pixbuf_loader_new)();
                let bytes = super::PREVIEW;
                let ok = (a.gdk_pixbuf_loader_write)(loader, bytes.as_ptr(), bytes.len(), null);
                let closed = (a.gdk_pixbuf_loader_close)(loader, null);
                let image = if ok == 0 || closed == 0 {
                    (a.gtk_label_new)(c"GIF decoder unavailable".as_ptr())
                } else if name == "video" {
                    (a.gtk_image_new_from_animation)((a.gdk_pixbuf_loader_get_animation)(loader))
                } else {
                    (a.gtk_image_new_from_pixbuf)((a.gdk_pixbuf_loader_get_pixbuf)(loader))
                };
                (a.g_object_unref)(loader);
                image
            }
            "clock" | "utc" => {
                let w = (a.gtk_label_new)(c"".as_ptr());
                let mode = if name == "utc" { w } else { null };
                (a.gtk_style_context_add_class)(
                    (a.gtk_widget_get_style_context)(w),
                    c"inf-clock".as_ptr(),
                );
                clock_frame(w, null, mode);
                (a.gtk_widget_add_tick_callback)(w, clock_frame, mode, null);
                w
            }
            "motion" => {
                let w = (a.gtk_label_new)(c"●".as_ptr());
                (a.gtk_style_context_add_class)(
                    (a.gtk_widget_get_style_context)(w),
                    c"inf-motion".as_ptr(),
                );
                w
            }
            _ => {
                let w = (a.gtk_drawing_area_new)();
                let effect = crate::ui_layout::EFFECTS
                    .iter()
                    .position(|v| *v == name)
                    .unwrap_or(9);
                let id = effect + if dark { 16 } else { 0 };
                (a.g_signal_connect_data)(
                    w,
                    c"draw".as_ptr(),
                    draw_mark as *const c_void,
                    id as P,
                    null,
                    0,
                );
                if (1..9).contains(&effect) {
                    (a.gtk_widget_add_tick_callback)(w, animate, null, null);
                }
                w
            }
        }
    }
}

fn text(s: &str) -> CString {
    CString::new(s.replace('\0', "�")).expect("NUL removed")
}

pub fn availability() -> &'static str {
    if Api::load().is_err() {
        return "GTK3 unavailable; CLI and web UI remain available";
    }
    if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return "GTK3 available; no display environment detected";
    }
    "GTK3 available; display configured (use ui-native --smoke to test connection)"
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
    let a = API.get_or_init(Api::load).as_ref().map_err(Clone::clone)?;
    // The CLI invokes this adapter on the process main thread. All GTK
    // pointers are created/used/destroyed on this one thread.
    unsafe {
        if (a.gtk_init_check)(std::ptr::null_mut(), std::ptr::null_mut()) == 0 {
            return Err("GTK display is unavailable".into());
        }
        let dialog = (a.gtk_dialog_new)();
        if dialog.is_null() {
            return Err("cannot create GTK dialog".into());
        }
        let mut theme_provider = std::ptr::null_mut();
        let mut callbacks: Box<[_]> = (0..64)
            .map(|index| Callback {
                dialog,
                response: 1000 + index as I,
                send: a.gtk_dialog_response,
                fired: false,
            })
            .collect();
        let result = (|| {
            let title = text(&form.window.title);
            (a.gtk_window_set_title)(dialog, title.as_ptr());
            let p = form.palette;
            let mut style=format!("window, dialog, viewport, scrolledwindow {{ color: {}; background-color: {}; }} label {{ color: inherit; }} entry {{ background-color: {}; border-color: {}; border-radius: {}px; }} button {{ color: {}; background-color: {}; background-image: none; border-radius: {}px; }} button label {{ color: inherit; background-color: transparent; }} progressbar progress {{ background-color: {}; }} .inf-heading {{ font-size: 18px; font-weight: bold; }} .inf-caption {{ color: {}; }} .inf-callout {{ background-color: {}; border-radius: {}px; }}",p.text.css(),p.bg.css(),p.surface.css(),p.line.css(),p.radius,p.on_accent.css(),p.accent.css(),p.radius,p.accent.css(),p.muted.css(),p.raised.css(),p.radius);
            for (name, variant) in [
                ("secondary", Variant::Secondary),
                ("outline", Variant::Outline),
                ("ghost", Variant::Ghost),
                ("danger", Variant::Danger),
                ("chip", Variant::Chip),
            ] {
                let b = p.button(variant, false);
                let pressed = p.button(variant, true);
                use std::fmt::Write;
                write!(style," button.inf-{name} {{ background-color: {}; color: {}; border-color: {}; border-radius: {}px; }} button.inf-{name}:active {{ background-color: {}; color: {}; }}",b.background.css(),b.foreground.css(),b.border.css(),b.radius,pressed.background.css(),pressed.foreground.css()).unwrap();
            }
            use std::fmt::Write;
            write!(style, "label, entry, button {{ font-size: {}px; }} label.inf-heading {{ font-size: {}px; }}", p.body_size, p.heading_size).unwrap();
            for (class, variant) in [
                ("success", Variant::Secondary),
                ("danger", Variant::Danger),
                ("outline", Variant::Outline),
                ("warning", Variant::Chip),
            ] {
                let badge = p.badge(variant);
                write!(style, "label.inf-badge.inf-badge-{class} {{ background: {}; color: {}; border: 1px solid {}; border-radius: 7px; }}", badge.background.css(), badge.foreground.css(), badge.border.css()).unwrap();
            }
            if form.window.shadow > 0 {
                write!(style, "frame.inf-card, frame.inf-raised {{ box-shadow: 0 {}px {}px rgba(0,0,0,.30); }}", form.window.shadow/2, form.window.shadow).unwrap();
            }
            write!(style," frame.inf-card {{ background-color: {}; border: 1px solid {}; border-radius: {}px; }} frame.inf-raised {{ background-color: {}; border: 1px solid {}; border-radius: {}px; }}",p.surface.css(),p.line.css(),p.radius_md,p.raised.css(),p.line.css(),p.radius_md).unwrap();
            write!(style, "entry, combobox button, spinbutton {{ background-image: none; background-color: {}; color: {}; border: 1px solid {}; border-radius: {}px; }} entry:focus, button:focus, combobox button:focus {{ outline-color: {}; }} entry selection {{ background-color: {}; color: {}; }} scrollbar slider {{ min-width: 8px; min-height: 28px; background-color: {}; border-radius: {}px; }} scrollbar trough {{ background-color: {}; }} checkbutton check, switch {{ border-color: {}; background-color: {}; }} checkbutton check:checked, switch:checked {{ background-color: {}; color: {}; }} scale trough {{ background-color: {}; }} scale highlight {{ background-color: {}; }} scale slider {{ background-color: {}; border-color: {}; }} .inf-callout {{ padding: 4px 8px; }} .inf-code {{ font-family: monospace; background-color: {}; padding: 4px 8px; }} button {{ font-weight: 600; min-height: 24px; }}",
                p.surface.css(), p.text.css(), p.line.css(), p.radius, p.focus.css(),
                p.selection.css(), p.selection_text.css(), p.line.css(), p.radius_pill,
                p.bg.css(), p.line.css(), p.surface.css(), p.accent.css(), p.on_accent.css(),
                p.line.css(), p.accent.css(), p.accent.css(), p.line.css(), p.code_bg.css()).unwrap();
            write!(
                style,
                r#"
                .inf-clock {{ font: bold 30px monospace; }}
                @keyframes inf-motion {{ from {{ margin-right: 120px; }} to {{ margin-left: 120px; }} }}
                .inf-motion {{ font-size: 24px; animation: inf-motion 1.5s ease-in-out infinite alternate; }}
                frame > border {{ border: none; }}
                button, entry, spinbutton, switch, switch slider, checkbutton check,
                scale slider, scale trough, progressbar trough, progressbar progress {{
                    background-image: none; box-shadow: none; text-shadow: none;
                }}
                button {{ padding: 3px 10px; border: 1px solid {line}; }}
                button:hover {{ border-color: {muted}; }}
                separator {{ background: {line}; min-height: 1px; }}
                calendar, calendar.header, calendar.button, calendar.view {{
                    background: {surface}; color: {fg}; border-color: {line};
                }}
                calendar:selected, entry selection {{ background: {fg}; color: {bg}; }}
                calendar:indeterminate {{ color: {muted}; }}
                spinbutton button, button.color, combobox button {{
                    background: {surface}; color: {fg}; padding: 2px 6px;
                }}
                filechooserbutton button, filechooserbutton combobox button {{
                    background: {surface}; color: {fg}; border: 1px solid {line};
                }}
                label.inf-badge {{
                    background: {raised}; color: {fg}; border-radius: 7px;
                    padding: 2px 6px; font-size: 13px; font-weight: 600;
                }}
                switch {{ min-width: 38px; min-height: 18px; padding: 2px;
                    border: 1px solid {muted}; border-radius: 99px; color: transparent;
                    background: {raised}; }}
                switch slider {{ min-width: 18px; min-height: 18px; border: none;
                    background: {muted}; border-radius: 99px; }}
                switch:checked {{ color: transparent; background: {fg}; }}
                switch:checked slider {{ background: {bg}; }}
                checkbutton check {{ min-width: 18px; min-height: 18px;
                    background: {surface}; border: 1px solid {muted}; border-radius: 5px; }}
                checkbutton check:checked {{ background: {fg}; color: {bg}; }}
                scale value, progressbar, progressbar text {{ color: {fg}; text-shadow: none; }}
                progressbar trough, progressbar progress {{ min-height: 6px; border-radius: 3px; }}
                scale trough, progressbar trough {{ background: {line}; border: none; }}
                scale highlight, progressbar progress {{ background: {fg}; border: none; }}
                scale slider {{ background: {fg}; border: 1px solid {line}; }}
                "#,
                line = p.line.css(),
                surface = p.surface.css(),
                raised = p.raised.css(),
                fg = p.text.css(),
                bg = p.bg.css(),
                muted = p.muted.css(),
            )
            .unwrap();
            let css = text(&style);
            let provider = (a.gtk_css_provider_new)();
            if provider.is_null() {
                return Err("cannot create GTK style provider".into());
            }
            if (a.gtk_css_provider_load_from_data)(provider, css.as_ptr(), -1, std::ptr::null_mut())
                == 0
            {
                (a.g_object_unref)(provider);
                return Err("cannot load GTK native theme".into());
            }
            (a.gtk_style_context_add_provider_for_screen)(
                (a.gtk_widget_get_screen)(dialog),
                provider,
                600,
            );
            theme_provider = provider;

            // GTK dialogs reserve a separate action area; keep the complete
            // viewport visible instead of clipping the last row of controls.
            (a.gtk_window_set_default_size)(
                dialog,
                form.width + 20,
                form.height.clamp(64, 680) + 8,
            );
            // Width-specific native reflow is computed before construction.
            (a.gtk_window_set_resizable)(dialog, 0);
            let scroll = (a.gtk_scrolled_window_new)(std::ptr::null_mut(), std::ptr::null_mut());
            let fixed = (a.gtk_fixed_new)();
            if scroll.is_null() || fixed.is_null() {
                return Err("cannot create GTK layout".into());
            }
            (a.gtk_scrolled_window_set_overlay_scrolling)(scroll, 0);
            (a.gtk_widget_set_size_request)(fixed, form.width, form.height);
            (a.gtk_container_add)(scroll, fixed);
            (a.gtk_box_pack_start)((a.gtk_dialog_get_content_area)(dialog), scroll, 1, 1, 0);
            let mut controls = Controls::create(a, fixed, &form, &mut callbacks)?;
            (a.gtk_widget_show_all)(dialog);
            let mut smoke_steps = 0;
            let mut poll = false;
            loop {
                let smoke_tick = smoke && script.get(smoke_steps) == Some(&"@tick");
                let index = if smoke && !smoke_tick {
                    // Exercise actual in-place update code on a visible form.
                    // Only simple triggers have a known safe smoke input.
                    for _ in 0..16 {
                        if (a.gtk_events_pending)() == 0 {
                            break;
                        }
                        (a.gtk_main_iteration_do)(0);
                    }
                    if react.is_none() {
                        return Ok(None);
                    }
                    let Some(index) = smoke_action(&form, smoke_steps, script)? else {
                        return Ok(None);
                    };
                    smoke_steps += 1;
                    let button = form
                        .controls
                        .iter()
                        .position(|c| c.kind == Kind::Trigger(index))
                        .ok_or("smoke trigger missing")?;
                    callbacks[index].fired = false;
                    (a.gtk_button_clicked)(controls.widgets[button]);
                    if !callbacks[index].fired {
                        return Err("GTK smoke click did not reach callback".into());
                    }
                    index
                } else {
                    let source = if poll {
                        (a.g_timeout_add)(200, tick, (&mut callbacks[0] as *mut Callback).cast())
                    } else {
                        0
                    };
                    let response = (a.gtk_dialog_run)(dialog);
                    if source != 0 {
                        (a.g_source_remove)(source);
                    }
                    match response {
                        900 if host => TICK,
                        n if n >= 1000 => (n - 1000) as usize,
                        _ if host => CLOSE,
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
                    controls.read(a, &form, index)?
                };
                let Some(callback) = react.as_mut() else {
                    return Ok(Some((index, value)));
                };
                let mut values = Vec::new();
                if host && index < form.actions.len() {
                    for (i, action) in form.actions.iter().enumerate() {
                        if action.input != "trigger" {
                            values.push((i, controls.read(a, &form, i)?));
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
                        controls.patch(a, fixed, &form, &next)?;
                    } else {
                        // Rebuild only content, not dialog, style, or viewport.
                        controls.destroy(a);
                        controls = Controls::create(a, fixed, &next, &mut callbacks)?;
                        (a.gtk_widget_show_all)(fixed);
                    }
                    (a.gtk_widget_set_size_request)(fixed, next.width, next.height);
                    (a.gtk_window_set_title)(dialog, text(&next.window.title).as_ptr());
                    if !host && form.height != next.height {
                        let height = next.height.clamp(64, 680) + 8;
                        (a.gtk_window_resize)(dialog, next.width + 20, height);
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
                            (a.gtk_entry_set_text)(entry, c"".as_ptr());
                        }
                    }
                }
            }
        })();
        if !theme_provider.is_null() {
            (a.gtk_style_context_remove_provider_for_screen)(
                (a.gtk_widget_get_screen)(dialog),
                theme_provider,
            );
            (a.g_object_unref)(theme_provider);
        }
        (a.gtk_widget_destroy)(dialog);
        for _ in 0..16 {
            if (a.gtk_events_pending)() == 0 {
                break;
            }
            (a.gtk_main_iteration_do)(0);
        }
        result
    }
}

struct Controls {
    surfaces: Vec<P>,
    widgets: Vec<P>,
    entries: Vec<P>,
}

impl Controls {
    unsafe fn create(a: &Api, fixed: P, form: &Form, callbacks: &mut [Callback]) -> Result<Self> {
        unsafe {
            let mut surfaces = Vec::new();
            let mut widgets = Vec::new();
            for surface in &form.surfaces {
                let frame = (a.gtk_frame_new)(std::ptr::null());
                if frame.is_null() {
                    return Err("cannot create GTK panel".into());
                }
                (a.gtk_style_context_add_class)(
                    (a.gtk_widget_get_style_context)(frame),
                    if surface.raised {
                        c"inf-raised".as_ptr()
                    } else {
                        c"inf-card".as_ptr()
                    },
                );
                (a.gtk_widget_set_size_request)(frame, surface.w, surface.h);
                (a.gtk_fixed_put)(fixed, frame, surface.x, surface.y);
                surfaces.push(frame);
            }
            let mut entries = vec![std::ptr::null_mut(); form.actions.len()];
            for c in &form.controls {
                let label = text(&c.text);
                let widget = match c.kind {
                    Kind::Heading
                    | Kind::Label
                    | Kind::Badge
                    | Kind::Caption
                    | Kind::Callout
                    | Kind::Code
                    | Kind::ListItem => {
                        let w = (a.gtk_label_new)(label.as_ptr());
                        if !w.is_null() {
                            (a.gtk_label_set_line_wrap)(w, 1);
                            let center = matches!(c.kind, Kind::Badge);
                            if center {
                                let role = match c.variant {
                                    Variant::Secondary => c"inf-badge-success",
                                    Variant::Danger => c"inf-badge-danger",
                                    Variant::Outline => c"inf-badge-outline",
                                    Variant::Chip => c"inf-badge-warning",
                                    _ => c"inf-badge-default",
                                };
                                (a.gtk_style_context_add_class)(
                                    (a.gtk_widget_get_style_context)(w),
                                    role.as_ptr(),
                                );
                            }
                            (a.gtk_label_set_xalign)(w, if center { 0.5 } else { 0.0 });
                            let class = match c.kind {
                                Kind::Heading => Some(c"inf-heading"),
                                Kind::Caption => Some(c"inf-caption"),
                                Kind::Badge => Some(c"inf-badge"),
                                Kind::Callout => Some(c"inf-callout"),
                                Kind::Code => Some(c"inf-code"),
                                _ => None,
                            };
                            if let Some(class) = class {
                                (a.gtk_style_context_add_class)(
                                    (a.gtk_widget_get_style_context)(w),
                                    class.as_ptr(),
                                );
                            }
                        }
                        w
                    }
                    Kind::Widget => local_widget(a, &c.text, form.window.dark),
                    Kind::Divider => (a.gtk_separator_new)(0),
                    Kind::Progress(value) => {
                        let w = (a.gtk_progress_bar_new)();
                        if !w.is_null() {
                            (a.gtk_progress_bar_set_fraction)(w, f64::from(value) / 100.0);
                            (a.gtk_progress_bar_set_show_text)(w, 1);
                        }
                        w
                    }
                    Kind::Date(index) => {
                        let w = (a.gtk_calendar_new)();
                        if !w.is_null() {
                            let (y, m, d) =
                                crate::ui_layout::date_parts(&c.text).ok_or("invalid date")?;
                            (a.gtk_calendar_select_month)(w, u32::from(m - 1), u32::from(y));
                            (a.gtk_calendar_select_day)(w, u32::from(d));
                            entries[index] = w;
                        }
                        w
                    }
                    Kind::Color(index) => {
                        let c = crate::ui_theme::Color::parse(&c.text)?;
                        let color = Rgba {
                            red: f64::from(c.0) / 255.0,
                            green: f64::from(c.1) / 255.0,
                            blue: f64::from(c.2) / 255.0,
                            alpha: 1.0,
                        };
                        let w = (a.gtk_color_button_new_with_rgba)(&color);
                        if !w.is_null() {
                            entries[index] = w;
                        }
                        w
                    }
                    Kind::Input(index) | Kind::Password(index) | Kind::Time(index) => {
                        let w = (a.gtk_entry_new)();
                        if !w.is_null() {
                            (a.gtk_entry_set_max_length)(w, 4096);
                            (a.gtk_entry_set_text)(w, label.as_ptr());
                            if matches!(c.kind, Kind::Password(_)) {
                                (a.gtk_entry_set_visibility)(w, 0);
                            }
                            entries[index] = w;
                            if (a.g_signal_connect_data)(
                                w,
                                c"activate".as_ptr(),
                                click as *const c_void,
                                &mut callbacks[index] as *mut Callback as P,
                                std::ptr::null_mut(),
                                0,
                            ) == 0
                            {
                                return Err("cannot connect GTK entry submit".into());
                            }
                        }
                        w
                    }
                    Kind::Checkbox(index) | Kind::Switch(index) => {
                        let w = if matches!(c.kind, Kind::Switch(_)) {
                            (a.gtk_switch_new)()
                        } else {
                            (a.gtk_check_button_new)()
                        };
                        if !w.is_null() {
                            if matches!(c.kind, Kind::Switch(_)) {
                                (a.gtk_switch_set_active)(w, I::from(c.text == "true"));
                            } else {
                                (a.gtk_toggle_button_set_active)(w, I::from(c.text == "true"));
                            }
                            entries[index] = w;
                        }
                        w
                    }
                    Kind::Select(index) => {
                        let w = (a.gtk_combo_box_text_new)();
                        if !w.is_null() {
                            for option in &form.actions[index].options {
                                (a.gtk_combo_box_text_append_text)(w, text(option).as_ptr());
                            }
                            let selected = form.actions[index]
                                .options
                                .iter()
                                .position(|o| o == &c.text)
                                .ok_or("invalid select value")?;
                            (a.gtk_combo_box_set_active)(w, selected as I);
                            entries[index] = w;
                        }
                        w
                    }
                    Kind::Slider(index) | Kind::Number(index) => {
                        let number = matches!(c.kind, Kind::Number(_));
                        let w = if number {
                            (a.gtk_spin_button_new_with_range)(0.0, 100.0, 1.0)
                        } else {
                            (a.gtk_scale_new_with_range)(0, 0.0, 100.0, 1.0)
                        };
                        if !w.is_null() {
                            let value = c.text.parse::<f64>().map_err(|_| "invalid number")?;
                            if number {
                                (a.gtk_spin_button_set_value)(w, value);
                            } else {
                                (a.gtk_range_set_value)(w, value);
                            }
                            entries[index] = w;
                        }
                        w
                    }
                    Kind::Button(index) | Kind::Trigger(index) => {
                        let w = (a.gtk_button_new_with_label)(label.as_ptr());
                        if !w.is_null() {
                            (a.gtk_widget_set_tooltip_text)(w, label.as_ptr());
                            let class = match c.variant {
                                Variant::Primary => c"inf-primary",
                                Variant::Secondary => c"inf-secondary",
                                Variant::Outline => c"inf-outline",
                                Variant::Ghost => c"inf-ghost",
                                Variant::Danger => c"inf-danger",
                                Variant::Chip => c"inf-chip",
                            };
                            (a.gtk_style_context_add_class)(
                                (a.gtk_widget_get_style_context)(w),
                                class.as_ptr(),
                            );
                            if (a.g_signal_connect_data)(
                                w,
                                c"clicked".as_ptr(),
                                click as *const c_void,
                                &mut callbacks[index] as *mut Callback as P,
                                std::ptr::null_mut(),
                                0,
                            ) == 0
                            {
                                return Err("cannot connect GTK action".into());
                            }
                        }
                        w
                    }
                };
                if widget.is_null() {
                    return Err("cannot create GTK widget".into());
                }
                let signal = match c.kind {
                    Kind::Checkbox(i) => Some((i, c"toggled")),
                    Kind::Switch(i) => Some((i, c"notify::active")),
                    Kind::Slider(i) | Kind::Number(i) => Some((i, c"value-changed")),
                    Kind::Select(i) => Some((i, c"changed")),
                    Kind::Date(i) => Some((i, c"day-selected")),
                    Kind::Color(i) => Some((i, c"color-set")),
                    _ => None,
                };
                if let Some((i, name)) = signal {
                    // Explicit submit controls (including installer forms) retain their semantics.
                    let submit = form.controls.iter().any(|v| v.kind == Kind::Button(i));
                    let handler = if matches!(c.kind, Kind::Switch(_)) {
                        notify_active as *const c_void
                    } else {
                        click as *const c_void
                    };
                    if !submit
                        && (a.g_signal_connect_data)(
                            widget,
                            name.as_ptr(),
                            handler,
                            &mut callbacks[i] as *mut Callback as P,
                            std::ptr::null_mut(),
                            0,
                        ) == 0
                    {
                        return Err("cannot connect GTK field change".into());
                    }
                }
                (a.gtk_widget_set_size_request)(widget, control_width(c), c.h);
                (a.gtk_fixed_put)(fixed, widget, c.x, c.y);
                widgets.push(widget);
            }
            Ok(Self {
                surfaces,
                widgets,
                entries,
            })
        }
    }

    unsafe fn destroy(&self, a: &Api) {
        unsafe {
            for &widget in self.widgets.iter().chain(&self.surfaces) {
                (a.gtk_widget_destroy)(widget);
            }
        }
    }

    unsafe fn read(&self, a: &Api, form: &Form, index: usize) -> Result<String> {
        unsafe {
            let entries = &self.entries;
            if form
                .actions
                .get(index)
                .is_some_and(|action| action.input == "trigger")
            {
                return Ok("true".into());
            }
            let entry = *entries.get(index).ok_or("invalid GTK response")?;
            if entry.is_null() {
                return Err("GTK entry missing".into());
            }
            let action = &form.actions[index];
            let special = match action.input.as_str() {
                "date" => {
                    let (mut y, mut m, mut d) = (0, 0, 0);
                    (a.gtk_calendar_get_date)(entry, &mut y, &mut m, &mut d);
                    Some(format!("{y:04}-{:02}-{d:02}", m + 1))
                }
                "color" => {
                    let mut color = Rgba {
                        red: 0.0,
                        green: 0.0,
                        blue: 0.0,
                        alpha: 1.0,
                    };
                    (a.gtk_color_chooser_get_rgba)(entry, &mut color);
                    Some(
                        crate::ui_theme::Color(
                            (color.red * 255.0).round() as u8,
                            (color.green * 255.0).round() as u8,
                            (color.blue * 255.0).round() as u8,
                        )
                        .css(),
                    )
                }
                "checkbox" => Some(((a.gtk_toggle_button_get_active)(entry) != 0).to_string()),
                "switch" => Some(((a.gtk_switch_get_active)(entry) != 0).to_string()),
                "number" => Some((a.gtk_spin_button_get_value_as_int)(entry).to_string()),
                "slider" => Some(((a.gtk_range_get_value)(entry).round() as i32).to_string()),
                "select" => Some(
                    action
                        .options
                        .get((a.gtk_combo_box_get_active)(entry) as usize)
                        .ok_or("native select has no choice")?
                        .clone(),
                ),
                _ => None,
            };
            if let Some(value) = special {
                return Ok(value);
            }
            let p = (a.gtk_entry_get_text)(entry);
            if p.is_null() {
                return Err("GTK entry text missing".into());
            }
            let value = CStr::from_ptr(p)
                .to_str()
                .map_err(|_| "invalid GTK input")?
                .to_owned();
            Ok(value)
        }
    }

    unsafe fn patch(&self, a: &Api, fixed: P, old: &Form, next: &Form) -> Result<()> {
        unsafe {
            for ((previous, current), &widget) in
                old.surfaces.iter().zip(&next.surfaces).zip(&self.surfaces)
            {
                if (previous.x, previous.y) != (current.x, current.y) {
                    (a.gtk_fixed_move)(fixed, widget, current.x, current.y);
                }
                if (previous.w, previous.h) != (current.w, current.h) {
                    (a.gtk_widget_set_size_request)(widget, current.w, current.h);
                }
            }
            for ((previous, current), &widget) in
                old.controls.iter().zip(&next.controls).zip(&self.widgets)
            {
                if previous == current {
                    continue;
                }
                if (previous.x, previous.y) != (current.x, current.y) {
                    (a.gtk_fixed_move)(fixed, widget, current.x, current.y);
                }
                if (previous.w, previous.h) != (current.w, current.h) {
                    (a.gtk_widget_set_size_request)(widget, control_width(current), current.h);
                }
                if previous.text != current.text || previous.kind != current.kind {
                    update_value(a, widget, current, next)?;
                }
            }
        }
        Ok(())
    }
}

// GtkSwitch stretches its thumb across half of the allocated track.
fn control_width(c: &Control) -> I {
    if matches!(c.kind, Kind::Switch(_)) {
        c.w.min(44)
    } else {
        c.w
    }
}

unsafe fn update_value(a: &Api, widget: P, c: &Control, form: &Form) -> Result<()> {
    unsafe {
        let label = text(&c.text);
        match c.kind {
            Kind::Widget => {}
            Kind::Heading
            | Kind::Label
            | Kind::Badge
            | Kind::Caption
            | Kind::Callout
            | Kind::Code
            | Kind::ListItem => (a.gtk_label_set_text)(widget, label.as_ptr()),
            Kind::Button(_) | Kind::Trigger(_) => (a.gtk_button_set_label)(widget, label.as_ptr()),
            Kind::Input(_) | Kind::Password(_) | Kind::Time(_) => {
                (a.gtk_entry_set_text)(widget, label.as_ptr())
            }
            Kind::Progress(n) => (a.gtk_progress_bar_set_fraction)(widget, f64::from(n) / 100.0),
            Kind::Checkbox(_) => {
                (a.gtk_toggle_button_set_active)(widget, I::from(c.text == "true"))
            }
            Kind::Switch(_) => (a.gtk_switch_set_active)(widget, I::from(c.text == "true")),
            Kind::Select(index) => {
                let selected = form.actions[index]
                    .options
                    .iter()
                    .position(|option| option == &c.text)
                    .ok_or("invalid select value")?;
                (a.gtk_combo_box_set_active)(widget, selected as I);
            }
            Kind::Slider(_) => {
                (a.gtk_range_set_value)(widget, c.text.parse().map_err(|_| "invalid slider")?)
            }
            Kind::Number(_) => {
                (a.gtk_spin_button_set_value)(widget, c.text.parse().map_err(|_| "invalid number")?)
            }
            Kind::Date(_) => {
                let (y, m, d) = crate::ui_layout::date_parts(&c.text).ok_or("invalid date")?;
                (a.gtk_calendar_select_month)(widget, u32::from(m - 1), u32::from(y));
                (a.gtk_calendar_select_day)(widget, u32::from(d));
            }
            Kind::Color(_) => {
                let c = crate::ui_theme::Color::parse(&c.text)?;
                (a.gtk_color_chooser_set_rgba)(
                    widget,
                    &Rgba {
                        red: f64::from(c.0) / 255.0,
                        green: f64::from(c.1) / 255.0,
                        blue: f64::from(c.2) / 255.0,
                        alpha: 1.0,
                    },
                );
            }
            Kind::Divider => {}
        }
        Ok(())
    }
}
