//! GTK 3 native widget adapter. The system library is loaded only when a
//! native desktop is requested; headless CLI operation has no GTK dependency.
use super::{Form, Kind, Result};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
type P = *mut c_void;
type I = c_int;

#[link(name = "dl")]
unsafe extern "C" {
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
    gtk_css_provider_new: () -> P,
    gtk_css_provider_load_from_data: (P,*const c_char,isize,P) -> I,
    gtk_widget_get_style_context: (P) -> P,
    gtk_style_context_add_class: (P,*const c_char) -> (),
    gtk_widget_get_screen: (P) -> P,
    gtk_style_context_add_provider_for_screen: (P,P,u32) -> (),
    gtk_style_context_remove_provider_for_screen: (P,P) -> (),
    g_object_unref: (P) -> (),
    gtk_init_check: (P,P) -> I,
    gtk_dialog_new: () -> P,
    gtk_dialog_get_content_area: (P) -> P,
    gtk_dialog_add_button: (P,*const c_char,I) -> P,
    gtk_dialog_run: (P) -> I,
    gtk_window_set_title: (P,*const c_char) -> (),
    gtk_window_set_default_size: (P,I,I) -> (),
    gtk_window_set_resizable: (P,I) -> (),
    gtk_fixed_new: () -> P,
    gtk_fixed_put: (P,P,I,I) -> (),
    gtk_scrolled_window_new: (P,P) -> P,
    gtk_container_add: (P,P) -> (),
    gtk_box_pack_start: (P,P,I,I,u32) -> (),
    gtk_label_new: (*const c_char) -> P,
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
    static API: std::sync::OnceLock<Result<Api>> = std::sync::OnceLock::new();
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
        let result = (|| {
            let title = text(&form.window.title);
            (a.gtk_window_set_title)(dialog, title.as_ptr());
            let p = form.palette;
            let css=text(&format!("* {{ color: {}; background-color: {}; }} entry {{ background-color: {}; border-color: {}; border-radius: {}px; }} button {{ color: {}; background-color: {}; background-image: none; border-radius: {}px; }} progressbar progress {{ background-color: {}; }} .inf-heading {{ font-size: 18px; font-weight: bold; }} .inf-caption {{ color: {}; }} .inf-callout {{ background-color: {}; border-radius: {}px; }}",p.text.css(),p.bg.css(),p.surface.css(),p.line.css(),p.radius,p.on_accent.css(),p.accent.css(),p.radius,p.accent.css(),p.muted.css(),p.raised.css(),p.radius));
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

            (a.gtk_window_set_default_size)(dialog, form.width + 36, form.height.clamp(240, 650));
            // Width-specific native reflow is computed before construction.
            (a.gtk_window_set_resizable)(dialog, 0);
            let scroll = (a.gtk_scrolled_window_new)(std::ptr::null_mut(), std::ptr::null_mut());
            let fixed = (a.gtk_fixed_new)();
            if scroll.is_null() || fixed.is_null() {
                return Err("cannot create GTK layout".into());
            }
            (a.gtk_widget_set_size_request)(fixed, form.width, form.height);
            (a.gtk_container_add)(scroll, fixed);
            (a.gtk_box_pack_start)((a.gtk_dialog_get_content_area)(dialog), scroll, 1, 1, 0);
            (a.gtk_dialog_add_button)(dialog, c"Close".as_ptr(), -7);
            let mut entries = vec![std::ptr::null_mut(); form.actions.len()];
            for c in &form.controls {
                let label = text(&c.text);
                let widget = match c.kind {
                    Kind::Heading | Kind::Label | Kind::Badge | Kind::Caption | Kind::Callout => {
                        let w = (a.gtk_label_new)(label.as_ptr());
                        if !w.is_null() {
                            (a.gtk_label_set_line_wrap)(w, 1);
                            (a.gtk_label_set_xalign)(w, 0.0);
                            let class = match c.kind {
                                Kind::Heading => Some(c"inf-heading"),
                                Kind::Caption => Some(c"inf-caption"),
                                Kind::Badge | Kind::Callout => Some(c"inf-callout"),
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
                    Kind::Divider => (a.gtk_separator_new)(0),
                    Kind::Progress(value) => {
                        let w = (a.gtk_progress_bar_new)();
                        if !w.is_null() {
                            (a.gtk_progress_bar_set_fraction)(w, f64::from(value) / 100.0);
                            (a.gtk_progress_bar_set_show_text)(w, 1);
                        }
                        w
                    }
                    Kind::Input(index) => {
                        let w = (a.gtk_entry_new)();
                        if !w.is_null() {
                            (a.gtk_entry_set_max_length)(w, 4096);
                            (a.gtk_entry_set_text)(w, label.as_ptr());
                            entries[index] = w;
                        }
                        w
                    }
                    Kind::Button(index) | Kind::Trigger(index) => {
                        let label = text(&form.actions[index].label);
                        if (a.gtk_dialog_add_button)(dialog, label.as_ptr(), 1000 + index as I)
                            .is_null()
                        {
                            return Err("cannot create GTK action".into());
                        }
                        continue;
                    }
                };
                if widget.is_null() {
                    return Err("cannot create GTK widget".into());
                }
                (a.gtk_widget_set_size_request)(widget, c.w, c.h);
                (a.gtk_fixed_put)(fixed, widget, c.x, c.y);
            }
            (a.gtk_widget_show_all)(dialog);
            if smoke {
                for _ in 0..16 {
                    if (a.gtk_events_pending)() == 0 {
                        break;
                    }
                    (a.gtk_main_iteration_do)(0);
                }
                return Ok(None);
            }
            let response = (a.gtk_dialog_run)(dialog);
            if response < 1000 {
                return Ok(None);
            }
            let index = (response - 1000) as usize;
            if form
                .actions
                .get(index)
                .is_some_and(|action| action.input == "trigger")
            {
                return Ok(Some((index, "true".into())));
            }
            let entry = *entries.get(index).ok_or("invalid GTK response")?;
            if entry.is_null() {
                return Err("GTK entry missing".into());
            }
            let p = (a.gtk_entry_get_text)(entry);
            if p.is_null() {
                return Err("GTK entry text missing".into());
            }
            let value = CStr::from_ptr(p)
                .to_str()
                .map_err(|_| "invalid GTK input")?
                .to_owned();
            Ok(Some((index, value)))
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
