//! AppKit native desktop adapter. Objective-C calls use typed host ABI
//! signatures and fixed selectors only; guest values are NSString data.
use super::{Form, Kind, Result};
use std::ffi::{c_char, c_void, CStr, CString};
type P = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}
#[link(name = "objc")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> P;
    fn sel_registerName(name: *const c_char) -> P;
    fn objc_msgSend();
}
#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    static NSApp: P;
}
macro_rules! send {
    ($object:expr,$selector:literal,$ret:ty $(,$value:expr => $ty:ty)* $(,)?) => {{
        let call: unsafe extern "C" fn(P,P $(,$ty)*) -> $ret =
            std::mem::transmute(objc_msgSend as *const ());
        call($object,sel_registerName(concat!($selector,"\0").as_ptr().cast()) $(,$value)*)
    }}
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect {
        x: f64::from(x),
        y: f64::from(y),
        w: f64::from(w),
        h: f64::from(h),
    }
}
unsafe fn string(s: &str) -> P {
    let s = CString::new(s.replace('\0', "�")).expect("NUL removed");
    unsafe {
        send!(objc_getClass(c"NSString".as_ptr()),"stringWithUTF8String:",P,s.as_ptr()=>*const c_char)
    }
}
unsafe fn color(c: crate::ui_theme::Color) -> P {
    unsafe {
        send!(objc_getClass(c"NSColor".as_ptr()),"colorWithSRGBRed:green:blue:alpha:",P,
            f64::from(c.0)/255.0=>f64,f64::from(c.1)/255.0=>f64,f64::from(c.2)/255.0=>f64,1.0f64=>f64)
    }
}
unsafe fn view(class: &CStr, r: Rect) -> P {
    unsafe {
        let object = send!(objc_getClass(class.as_ptr()), "alloc", P);
        send!(object,"initWithFrame:",P,r=>Rect)
    }
}
pub fn present(form: &Form, smoke: bool) -> Result<Option<(usize, String)>> {
    // Entry is the CLI main thread. Retained AppKit children remain alive
    // through the modal interaction and are released with the alert.
    unsafe {
        let _ = std::ptr::read_volatile(&raw const NSApp); // retain AppKit linkage
        let pool = send!(objc_getClass(c"NSAutoreleasePool".as_ptr()), "new", P);
        let result = (|| {
            let app = send!(
                objc_getClass(c"NSApplication".as_ptr()),
                "sharedApplication",
                P
            );
            if app.is_null() {
                return Err("AppKit application unavailable".into());
            }
            let _ = send!(app,"setActivationPolicy:",i8,0isize=>isize);
            send!(app,"activateIgnoringOtherApps:",(),1i8=>i8);
            let alert = send!(objc_getClass(c"NSAlert".as_ptr()), "new", P);
            if alert.is_null() {
                return Err("cannot create AppKit alert".into());
            }
            let rendered = (|| {
                send!(alert,"setMessageText:",(),string(&form.window.title)=>P);
                let _ = send!(alert,"addButtonWithTitle:",P,string("Close")=>P);
                let scroll = view(
                    c"NSScrollView",
                    rect(0, 0, form.width, form.height.clamp(180, 530)),
                );
                let content = view(c"NSView", rect(0, 0, form.width, form.height));
                if scroll.is_null() || content.is_null() {
                    return Err("cannot create AppKit native layout".into());
                }
                send!(scroll,"setHasVerticalScroller:",(),1i8=>i8);
                send!(scroll,"setDocumentView:",(),content=>P);
                send!(alert,"setAccessoryView:",(),scroll=>P);
                let mut entries = vec![std::ptr::null_mut(); form.actions.len()];
                for c in &form.controls {
                    let bounds = rect(c.x, form.height - c.y - c.h, c.w, c.h);
                    let widget = match c.kind {
                        Kind::Button(index) | Kind::Trigger(index) => {
                            let _ = send!(alert,"addButtonWithTitle:",P,string(&form.actions[index].label)=>P);
                            continue;
                        }
                        Kind::Progress(n) => {
                            let progress = view(c"NSProgressIndicator", bounds);
                            send!(progress,"setIndeterminate:",(),0i8=>i8);
                            send!(progress,"setMinValue:",(),0.0f64=>f64);
                            send!(progress,"setMaxValue:",(),100.0f64=>f64);
                            send!(progress,"setDoubleValue:",(),f64::from(n)=>f64);
                            progress
                        }
                        Kind::Divider => {
                            let line = view(c"NSBox", bounds);
                            send!(line,"setBoxType:",(),2isize=>isize);
                            line
                        }
                        _ => {
                            let field = view(c"NSTextField", bounds);
                            send!(field,"setStringValue:",(),string(&c.text)=>P);
                            let palette = form.palette;
                            send!(field,"setTextColor:",(),color(if c.kind==Kind::Caption{palette.muted}else{palette.text})=>P);
                            if c.kind == Kind::Heading {
                                let font = send!(objc_getClass(c"NSFont".as_ptr()),"boldSystemFontOfSize:",P,18.0f64=>f64);
                                send!(field,"setFont:",(),font=>P);
                            }
                            if let Kind::Input(index) = c.kind {
                                entries[index] = field;
                                send!(field,"setEditable:",(),1i8=>i8);
                                send!(field,"setSelectable:",(),1i8=>i8);
                            } else {
                                send!(field,"setEditable:",(),0i8=>i8);
                                send!(field,"setBordered:",(),0i8=>i8);
                                let raised = matches!(c.kind, Kind::Badge | Kind::Callout);
                                send!(field,"setDrawsBackground:",(),i8::from(raised)=>i8);
                                if raised {
                                    send!(field,"setBackgroundColor:",(),color(palette.raised)=>P);
                                }
                                let cell = send!(field, "cell", P);
                                send!(cell,"setWraps:",(),1i8=>i8);
                            }
                            field
                        }
                    };
                    if widget.is_null() {
                        return Err("cannot create AppKit native widget".into());
                    }
                    send!(content,"addSubview:",(),widget=>P);
                    send!(widget, "release", ());
                }
                send!(content, "release", ());
                send!(scroll, "release", ());
                let window = send!(alert, "window", P);
                if window.is_null() {
                    return Err("AppKit window unavailable".into());
                }
                let appearance = send!(objc_getClass(c"NSAppearance".as_ptr()),"appearanceNamed:",P,
                    string(if form.window.dark {"NSAppearanceNameDarkAqua"}else{"NSAppearanceNameAqua"})=>P);
                if !appearance.is_null() {
                    send!(window,"setAppearance:",(),appearance=>P);
                }
                if smoke {
                    return Ok(None);
                }
                let response = send!(alert, "runModal", isize);
                if response <= 1000 {
                    return Ok(None);
                }
                let index = (response - 1001) as usize;
                if form
                    .actions
                    .get(index)
                    .is_some_and(|action| action.input == "trigger")
                {
                    return Ok(Some((index, "true".into())));
                }
                let entry = *entries.get(index).ok_or("invalid AppKit response")?;
                if entry.is_null() {
                    return Err("missing AppKit input".into());
                }
                let value = send!(entry, "stringValue", P);
                let ptr = send!(value, "UTF8String", *const c_char);
                if ptr.is_null() {
                    return Err("AppKit input unavailable".into());
                }
                let value = CStr::from_ptr(ptr)
                    .to_str()
                    .map_err(|_| "invalid AppKit input")?;
                if value.len() > 4096 {
                    return Err("native input limit exceeded".into());
                }
                Ok(Some((index, value.to_owned())))
            })();
            send!(alert, "release", ());
            rendered
        })();
        send!(pool, "drain", ());
        result
    }
}
