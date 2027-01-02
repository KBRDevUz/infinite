//! AppKit native desktop adapter. Objective-C calls use typed host ABI
//! signatures and fixed selectors only; guest values are NSString data.
use super::{can_reuse, smoke_action, Control, Form, Kind, React, Result, CLOSE, TICK};
use std::cell::Cell;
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
    fn objc_allocateClassPair(superclass: P, name: *const c_char, extra: usize) -> P;
    fn objc_registerClassPair(class: P);
    fn class_addMethod(
        class: P,
        selector: P,
        implementation: *const c_void,
        types: *const c_char,
    ) -> i8;
}
#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    static NSApp: P;
    static NSForegroundColorAttributeName: P;
    static NSFontAttributeName: P;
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

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

thread_local! {
    static RESPONSE: Cell<isize> = const { Cell::new(-1) };
    static MODAL: Cell<bool> = const { Cell::new(false) };
}

unsafe fn respond(code: isize) {
    RESPONSE.with(|r| r.set(code));
    if MODAL.with(Cell::get) {
        unsafe {
            let app = send!(
                objc_getClass(c"NSApplication".as_ptr()),
                "sharedApplication",
                P
            );
            send!(app,"stopModalWithCode:",(),code=>isize);
        }
    }
}
unsafe extern "C" fn clicked(_: P, _: P, sender: P) {
    unsafe {
        match send!(sender, "tag", isize) {
            tag @ (100 | 102) => {
                let panel = send!(objc_getClass(c"NSOpenPanel".as_ptr()), "openPanel", P);
                let result = send!(panel, "runModal", isize);
                if result == 1 {
                    let url = send!(panel, "URL", P);
                    let mut file = send!(url, "lastPathComponent", P);
                    if tag == 102 {
                        let path = send!(url, "fileSystemRepresentation", *const c_char);
                        if path.is_null()
                            || !super::play_local(std::path::Path::new(
                                CStr::from_ptr(path).to_string_lossy().as_ref(),
                            ))
                        {
                            file = string("Install ffplay to play local files");
                        }
                    }
                    send!(sender,"setTitle:",(),file=>P);
                }
            }
            101 => {
                let bytes = super::TONE;
                let data = send!(objc_getClass(c"NSData".as_ptr()),"dataWithBytes:length:",P,bytes.as_ptr()=>*const u8,bytes.len()=>usize);
                let sound = send!(objc_getClass(c"NSSound".as_ptr()), "alloc", P);
                let sound = send!(sound,"initWithData:",P,data=>P);
                send!(sound, "play", i8);
                send!(sound, "autorelease", P);
            }
            tag => respond(1000 + tag),
        }
    }
}
unsafe extern "C" fn timer_tick(_: P, _: P, _: P) {
    unsafe {
        respond(900);
    }
}
unsafe extern "C" fn should_close(_: P, _: P, _: P) -> i8 {
    unsafe {
        respond(-2);
    }
    0 // The owner tears down the window, never the delegate.
}
unsafe fn target() -> Result<P> {
    unsafe {
        let name = c"INFINITEReactiveTargetV2";
        let mut class = objc_getClass(name.as_ptr());
        if class.is_null() {
            class = objc_allocateClassPair(objc_getClass(c"NSObject".as_ptr()), name.as_ptr(), 0);
            if class.is_null() {
                return Err("cannot create AppKit target class".into());
            }
            if class_addMethod(
                class,
                sel_registerName(c"infAction:".as_ptr()),
                clicked as *const c_void,
                c"v@:@".as_ptr(),
            ) == 0
                || class_addMethod(
                    class,
                    sel_registerName(c"infTick:".as_ptr()),
                    timer_tick as *const c_void,
                    c"v@:@".as_ptr(),
                ) == 0
                || class_addMethod(
                    class,
                    sel_registerName(c"windowShouldClose:".as_ptr()),
                    should_close as *const c_void,
                    c"c@:@".as_ptr(),
                ) == 0
            {
                return Err("cannot bind AppKit action methods".into());
            }
            objc_registerClassPair(class);
        }
        let value = send!(class, "new", P);
        if value.is_null() {
            Err("cannot create AppKit target".into())
        } else {
            Ok(value)
        }
    }
}

unsafe fn style_button(button: P, c: &Control, form: &Form) {
    unsafe {
        let style = form.palette.button(c.variant, false);
        send!(button,"setBordered:",(),0i8=>i8);
        send!(button,"setButtonType:",(),0isize=>isize);
        send!(button,"setWantsLayer:",(),1i8=>i8);
        let layer = send!(button, "layer", P);
        if !layer.is_null() {
            let bg = send!(color(style.background), "CGColor", P);
            let line = send!(color(style.border), "CGColor", P);
            send!(layer,"setBackgroundColor:",(),bg=>P);
            send!(layer,"setBorderColor:",(),line=>P);
            send!(layer,"setBorderWidth:",(),1.0f64=>f64);
            send!(layer,"setCornerRadius:",(),f64::from(style.radius.min(c.h/2))=>f64);
        }
        let attrs = send!(
            objc_getClass(c"NSMutableDictionary".as_ptr()),
            "dictionary",
            P
        );
        let font = send!(objc_getClass(c"NSFont".as_ptr()),"systemFontOfSize:weight:",P,f64::from(form.palette.body_size)=>f64,0.23f64=>f64);
        send!(attrs,"setObject:forKey:",(),color(style.foreground)=>P,NSForegroundColorAttributeName=>P);
        send!(attrs,"setObject:forKey:",(),font=>P,NSFontAttributeName=>P);
        let title = send!(objc_getClass(c"NSAttributedString".as_ptr()), "alloc", P);
        let title = send!(title,"initWithString:attributes:",P,string(&c.text)=>P,attrs=>P);
        if !title.is_null() {
            send!(button,"setAttributedTitle:",(),title=>P);
            send!(title, "release", ());
        }
    }
}

unsafe fn set_date(field: P, c: &Control) -> Result<()> {
    unsafe {
        let is_date = matches!(c.kind, Kind::Date(_));
        let (y, m, d, h, minute) = if is_date {
            let (y, m, d) = crate::ui_layout::date_parts(&c.text).ok_or("invalid date")?;
            (y, m, d, 12, 0)
        } else {
            let (h, m) = crate::ui_layout::time_parts(&c.text).ok_or("invalid time")?;
            (2026, 1, 1, h, m)
        };
        let calendar = send!(objc_getClass(c"NSCalendar".as_ptr()),"calendarWithIdentifier:",P,string("gregorian")=>P);
        let components = send!(objc_getClass(c"NSDateComponents".as_ptr()), "new", P);
        send!(components,"setYear:",(),y as isize=>isize);
        send!(components,"setMonth:",(),m as isize=>isize);
        send!(components,"setDay:",(),d as isize=>isize);
        send!(components,"setHour:",(),h as isize=>isize);
        send!(components,"setMinute:",(),minute as isize=>isize);
        let date = send!(calendar,"dateFromComponents:",P,components=>P);
        send!(components, "release", ());
        if date.is_null() {
            return Err("cannot initialize date picker".into());
        }
        send!(field,"setDatePickerElements:",(),if is_date{0xe0usize}else{0x0cusize}=>usize);
        send!(field,"setDateValue:",(),date=>P);
        Ok(())
    }
}

pub fn present(form: &Form, smoke: bool) -> Result<Option<(usize, String)>> {
    present_live(form, smoke, None, false, &[])
}

pub(super) fn present_live(
    initial: &Form,
    smoke: bool,
    mut react: Option<&mut React<'_>>,
    host: bool,
    script: &[&str],
) -> Result<Option<(usize, String)>> {
    unsafe {
        let _ = std::ptr::read_volatile(&raw const NSApp);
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
            send!(app, "finishLaunching", ());
            let viewport = initial.height.clamp(240, 650);
            let window = send!(objc_getClass(c"NSWindow".as_ptr()), "alloc", P);
            let mask = 1usize | 2 | if initial.window.minimize { 4 } else { 0 };
            let window = send!(window,"initWithContentRect:styleMask:backing:defer:",P,rect(0,0,initial.width+24,viewport)=>Rect,mask=>usize,2usize=>usize,0i8=>i8);
            if window.is_null() {
                return Err("cannot create AppKit window".into());
            }
            send!(window,"setReleasedWhenClosed:",(),0i8=>i8);
            let mut target_value = std::ptr::null_mut();
            let result = (|| {
                target_value = target()?;
                let target = target_value;
                send!(window,"setDelegate:",(),target=>P);
                send!(window,"setTitle:",(),string(&initial.window.title)=>P);
                send!(window,"setBackgroundColor:",(),color(initial.palette.bg)=>P);
                let appearance = send!(objc_getClass(c"NSAppearance".as_ptr()),"appearanceNamed:",P,string(if initial.window.dark {"NSAppearanceNameDarkAqua"} else {"NSAppearanceNameAqua"})=>P);
                if !appearance.is_null() {
                    send!(window,"setAppearance:",(),appearance=>P);
                }
                let scroll = view(c"NSScrollView", rect(0, 0, initial.width + 24, viewport));
                let content = view(
                    c"NSView",
                    rect(0, 0, initial.width, initial.height.max(viewport)),
                );
                if scroll.is_null() || content.is_null() {
                    return Err("cannot create AppKit native layout".into());
                }
                send!(scroll,"setHasVerticalScroller:",(),1i8=>i8);
                send!(scroll,"setAutohidesScrollers:",(),1i8=>i8);
                send!(scroll,"setDrawsBackground:",(),1i8=>i8);
                send!(scroll,"setBackgroundColor:",(),color(initial.palette.bg)=>P);
                send!(scroll,"setDocumentView:",(),content=>P);
                send!(window,"setContentView:",(),scroll=>P);
                send!(content, "release", ());
                send!(scroll, "release", ());
                let mut form = initial.clone();
                let mut controls = Controls::create(content, &form, target, viewport)?;
                send!(window, "center", ());
                send!(window,"makeKeyAndOrderFront:",(),std::ptr::null_mut::<c_void>()=>P);
                send!(app,"activateIgnoringOtherApps:",(),1i8=>i8);
                send!(content,"scrollPoint:",(),Point {x:0.0,y:f64::from((form.height-viewport).max(0))}=>Point);
                let mut smoke_steps = 0;
                let mut poll = false;
                loop {
                    RESPONSE.with(|r| r.set(-1));
                    let mut clock = false;
                    for (c, &widget) in form.controls.iter().zip(&controls.widgets) {
                        if c.kind == Kind::Widget {
                            if let Some(index) =
                                crate::ui_layout::EFFECTS.iter().position(|v| *v == c.text)
                            {
                                clock |= index != 0;
                                let now = send!(
                                    objc_getClass(c"NSDate".as_ptr()),
                                    "timeIntervalSinceReferenceDate",
                                    f64
                                );
                                let [x, y, sx, sy, angle, opacity] = super::motion(index, now);
                                let size = 42.0 * (sx * sy).sqrt();
                                let font = send!(objc_getClass(c"NSFont".as_ptr()),"systemFontOfSize:",P,size=>f64);
                                send!(widget,"setFont:",(),font=>P);
                                send!(widget,"setAlphaValue:",(),opacity=>f64);
                                let origin = Point {
                                    x: f64::from(c.x) + x,
                                    y: f64::from(form.height.max(viewport) - c.y - c.h) - y,
                                };
                                send!(widget,"setFrameOrigin:",(),origin=>Point);
                                send!(widget,"setFrameCenterRotation:",(),angle.to_degrees()=>f64);
                            }
                        }
                        if c.kind == Kind::Widget && matches!(c.text.as_str(), "clock" | "utc") {
                            clock = true;
                            let date = send!(objc_getClass(c"NSDate".as_ptr()), "date", P);
                            let fmt = send!(objc_getClass(c"NSDateFormatter".as_ptr()), "new", P);
                            if c.text == "utc" {
                                let zone = send!(objc_getClass(c"NSTimeZone".as_ptr()),"timeZoneForSecondsFromGMT:",P,0isize=>isize);
                                send!(fmt,"setTimeZone:",(),zone=>P);
                            }
                            send!(fmt,"setDateFormat:",(),string("HH:mm:ss")=>P);
                            let value = send!(fmt,"stringFromDate:",P,date=>P);
                            send!(widget,"setStringValue:",(),value=>P);
                            send!(fmt, "release", ());
                        }
                    }
                    let smoke_tick = smoke && script.get(smoke_steps) == Some(&"@tick");
                    let code = if smoke && !smoke_tick {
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
                        send!(controls.widgets[button],"performClick:",(),std::ptr::null_mut::<c_void>()=>P);
                        let code = RESPONSE.with(Cell::get);
                        if code != 1000 + index as isize {
                            return Err("AppKit smoke click did not reach callback".into());
                        }
                        code
                    } else {
                        let timer = if poll || clock {
                            let timer = send!(objc_getClass(c"NSTimer".as_ptr()),"timerWithTimeInterval:target:selector:userInfo:repeats:",P,0.2f64=>f64,target=>P,sel_registerName(c"infTick:".as_ptr())=>P,std::ptr::null_mut::<c_void>()=>P,0i8=>i8);
                            let runloop =
                                send!(objc_getClass(c"NSRunLoop".as_ptr()), "currentRunLoop", P);
                            send!(runloop,"addTimer:forMode:",(),timer=>P,string("NSModalPanelRunLoopMode")=>P);
                            timer
                        } else {
                            std::ptr::null_mut()
                        };
                        MODAL.with(|m| m.set(true));
                        let code = send!(app,"runModalForWindow:",isize,window=>P);
                        MODAL.with(|m| m.set(false));
                        if !timer.is_null() {
                            send!(timer, "invalidate", ());
                        }
                        code
                    };
                    if clock && !poll && code == 900 {
                        continue;
                    }
                    let index = match code {
                        900 if host => TICK,
                        n if n >= 1000 => (n - 1000) as usize,
                        _ if host => CLOSE,
                        _ => return Ok(None),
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
                        if form.height != next.height {
                            send!(content,"setFrame:",(),rect(0,0,next.width,next.height.max(viewport))=>Rect);
                        }
                        if can_reuse(&form, &next) {
                            controls.patch(&form, &next, viewport)?;
                        } else {
                            controls.destroy();
                            controls = Controls::create(content, &next, target, viewport)?;
                        }
                        if form.window.title != next.window.title {
                            send!(window,"setTitle:",(),string(&next.window.title)=>P);
                        }
                        form = next;
                    }
                    if update.clear_input {
                        if let Some(index) = form.actions.iter().position(|a| {
                            Some(&a.event) == event.as_ref()
                                && matches!(a.input.as_str(), "password" | "timed-input")
                        }) {
                            let entry = controls.entries[index];
                            if !entry.is_null() {
                                send!(entry,"setStringValue:",(),string("")=>P);
                            }
                        }
                    }
                }
            })();
            MODAL.with(|m| m.set(false));
            send!(window,"setDelegate:",(),std::ptr::null_mut::<c_void>()=>P);
            send!(window,"orderOut:",(),std::ptr::null_mut::<c_void>()=>P);
            send!(window, "close", ());
            send!(window, "release", ());
            if !target_value.is_null() {
                send!(target_value, "release", ());
            }
            result
        })();
        send!(pool, "drain", ());
        result
    }
}

struct Controls {
    surfaces: Vec<P>,
    widgets: Vec<P>,
    entries: Vec<P>,
}
fn bounds(form: &Form, viewport: i32, x: i32, y: i32, w: i32, h: i32) -> Rect {
    rect(x, form.height.max(viewport) - y - h, w, h)
}
impl Controls {
    unsafe fn create(content: P, form: &Form, target: P, viewport: i32) -> Result<Self> {
        unsafe {
            let mut surfaces = Vec::new();
            let mut widgets = Vec::new();
            for surface in &form.surfaces {
                let panel = view(
                    c"NSBox",
                    rect(
                        surface.x,
                        form.height.max(viewport) - surface.y - surface.h,
                        surface.w,
                        surface.h,
                    ),
                );
                if panel.is_null() {
                    return Err("cannot create AppKit panel".into());
                }
                send!(panel,"setBoxType:",(),4isize=>isize);
                send!(panel,"setTitlePosition:",(),0isize=>isize);
                send!(panel,"setBorderColor:",(),color(form.palette.line)=>P);
                send!(panel,"setFillColor:",(),color(if surface.raised{form.palette.raised}else{form.palette.surface})=>P);
                send!(panel,"setCornerRadius:",(),f64::from(form.palette.radius_md)=>f64);
                if form.window.shadow > 0 {
                    let shadow = send!(objc_getClass(c"NSShadow".as_ptr()), "new", P);
                    let depth = f64::from(form.window.shadow);
                    send!(shadow,"setShadowBlurRadius:",(),depth=>f64);
                    send!(shadow,"setShadowOffset:",(),Point{x:0.,y:-depth/2.}=>Point);
                    send!(panel,"setWantsLayer:",(),1i8=>i8);
                    send!(panel,"setShadow:",(),shadow=>P);
                    send!(shadow, "release", ());
                }
                send!(content,"addSubview:",(),panel=>P);
                surfaces.push(panel);
                send!(panel, "release", ());
            }
            let mut entries = vec![std::ptr::null_mut(); form.actions.len()];
            for c in &form.controls {
                let bounds = rect(c.x, form.height.max(viewport) - c.y - c.h, c.w, c.h);
                let widget = match c.kind {
                    Kind::Widget if matches!(c.text.as_str(), "file" | "tone" | "media") => {
                        let button = view(c"NSButton", bounds);
                        let file = c.text == "file";
                        send!(button,"setTag:",(),if c.text=="media" {102isize} else if file {100isize} else {101isize}=>isize);
                        send!(button,"setTitle:",(),string(if c.text=="media" {"▶  Play local file"} else if file {"Choose file"} else {"▶  Audio · WAV"})=>P);
                        send!(button,"setTarget:",(),target=>P);
                        send!(button,"setAction:",(),sel_registerName(c"infAction:".as_ptr())=>P);
                        button
                    }
                    Kind::Widget if matches!(c.text.as_str(), "video" | "poster") => {
                        let image = view(c"NSImageView", bounds);
                        let bytes = super::PREVIEW;
                        let data = send!(objc_getClass(c"NSData".as_ptr()),"dataWithBytes:length:",P,bytes.as_ptr()=>*const u8,bytes.len()=>usize);
                        let obj = send!(objc_getClass(c"NSImage".as_ptr()), "alloc", P);
                        let obj = send!(obj,"initWithData:",P,data=>P);
                        send!(image,"setImage:",(),obj=>P);
                        send!(image,"setAnimates:",(),i8::from(c.text=="video")=>i8);
                        send!(obj, "release", ());
                        image
                    }
                    Kind::Widget if c.text.starts_with("draw:") => {
                        let image = view(c"NSImageView", bounds);
                        let obj = send!(objc_getClass(c"NSImage".as_ptr()), "alloc", P);
                        let obj = send!(obj,"initWithSize:",P,Point{x:220.,y:112.}=>Point);
                        send!(obj, "lockFocus", ());
                        send!(color(form.palette.text), "setStroke", ());
                        let line = send!(objc_getClass(c"NSBezierPath".as_ptr()), "bezierPath", P);
                        send!(line,"setLineWidth:",(),3.0f64=>f64);
                        for (start, x, y) in crate::ui_layout::strokes(&c.text).unwrap_or_default()
                        {
                            let pt = Point {
                                x: 4. + x * 212.,
                                y: 109. - y * 106.,
                            };
                            if start {
                                send!(line,"moveToPoint:",(),pt=>Point);
                            } else {
                                send!(line,"lineToPoint:",(),pt=>Point);
                            }
                        }
                        send!(line, "stroke", ());
                        send!(obj, "unlockFocus", ());
                        send!(image,"setImage:",(),obj=>P);
                        send!(obj, "release", ());
                        image
                    }
                    Kind::Widget if c.text == "scroll" => {
                        let scroll = view(c"NSScrollView", bounds);
                        let field = view(c"NSTextView", rect(0, 0, c.w - 18, 280));
                        send!(field,"setString:",(),string(super::SCROLL_ITEMS)=>P);
                        send!(field,"setEditable:",(),0i8=>i8);
                        send!(scroll,"setHasVerticalScroller:",(),1i8=>i8);
                        send!(scroll,"setDocumentView:",(),field=>P);
                        send!(field, "release", ());
                        scroll
                    }
                    Kind::Widget if c.text == "motion" => {
                        let progress = view(c"NSProgressIndicator", bounds);
                        send!(progress,"setIndeterminate:",(),1i8=>i8);
                        send!(progress,"startAnimation:",(),target=>P);
                        progress
                    }
                    Kind::Button(index) | Kind::Trigger(index) => {
                        let button = view(c"NSButton", bounds);
                        send!(button,"setTag:",(),index as isize=>isize);
                        send!(button,"setTarget:",(),target=>P);
                        send!(button,"setAction:",(),sel_registerName(c"infAction:".as_ptr())=>P);
                        style_button(button, c, form);
                        send!(button,"setToolTip:",(),string(&c.text)=>P);
                        button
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
                    Kind::Color(index) => {
                        let field = view(c"NSColorWell", bounds);
                        send!(field,"setColor:",(),color(crate::ui_theme::Color::parse(&c.text)?)=>P);
                        entries[index] = field;
                        field
                    }
                    Kind::Date(index) | Kind::Time(index) => {
                        let field = view(c"NSDatePicker", bounds);
                        set_date(field, c)?;
                        entries[index] = field;
                        field
                    }
                    Kind::Checkbox(index) | Kind::Switch(index) => {
                        let field = if matches!(c.kind, Kind::Switch(_)) {
                            view(c"NSSwitch", bounds)
                        } else {
                            let check = view(c"NSButton", bounds);
                            send!(check,"setButtonType:",(),3isize=>isize);
                            send!(check,"setTitle:",(),string("")=>P);
                            check
                        };
                        send!(field,"setState:",(),isize::from(c.text=="true")=>isize);
                        entries[index] = field;
                        field
                    }
                    Kind::Select(index) => {
                        let field = view(c"NSPopUpButton", bounds);
                        for option in &form.actions[index].options {
                            send!(field,"addItemWithTitle:",(),string(option)=>P);
                        }
                        let selected = form.actions[index]
                            .options
                            .iter()
                            .position(|o| o == &c.text)
                            .ok_or("invalid select value")?;
                        send!(field,"selectItemAtIndex:",(),selected as isize=>isize);
                        entries[index] = field;
                        field
                    }
                    Kind::Slider(index) => {
                        let field = view(c"NSSlider", bounds);
                        send!(field,"setMinValue:",(),0.0f64=>f64);
                        send!(field,"setMaxValue:",(),100.0f64=>f64);
                        send!(field,"setDoubleValue:",(),c.text.parse::<f64>().map_err(|_|"invalid slider")?=>f64);
                        entries[index] = field;
                        field
                    }
                    _ => {
                        let field = if matches!(c.kind, Kind::Password(_)) {
                            view(c"NSSecureTextField", bounds)
                        } else {
                            view(c"NSTextField", bounds)
                        };
                        send!(field,"setStringValue:",(),string(&c.text)=>P);
                        let palette = form.palette;
                        let badge = palette.badge(c.variant);
                        send!(field,"setTextColor:",(),color(if c.kind==Kind::Caption{palette.muted}else if c.kind==Kind::Badge{badge.foreground}else{palette.text})=>P);
                        let font = send!(objc_getClass(c"NSFont".as_ptr()),"systemFontOfSize:",P,f64::from(if c.kind==Kind::Caption{palette.caption_size}else{palette.body_size})=>f64);
                        send!(field,"setFont:",(),font=>P);
                        if c.kind == Kind::Widget {
                            let size = if c.text == "vector" { 76.0 } else { 30.0 };
                            let font = send!(objc_getClass(c"NSFont".as_ptr()),"systemFontOfSize:",P,size=>f64);
                            send!(field,"setFont:",(),font=>P);
                            send!(field,"setAlignment:",(),1isize=>isize);
                            send!(field,"setStringValue:",(),string("∞")=>P);
                        }
                        if c.kind == Kind::Code {
                            let font = send!(objc_getClass(c"NSFont".as_ptr()),"monospacedSystemFontOfSize:weight:",P,f64::from(palette.body_size)=>f64,0.0f64=>f64);
                            send!(field,"setFont:",(),font=>P);
                        }
                        if c.kind == Kind::Heading {
                            let font = send!(objc_getClass(c"NSFont".as_ptr()),"boldSystemFontOfSize:",P,f64::from(palette.heading_size)=>f64);
                            send!(field,"setFont:",(),font=>P);
                        }
                        if let Kind::Input(index) | Kind::Password(index) | Kind::Number(index) =
                            c.kind
                        {
                            entries[index] = field;
                            send!(field,"setEditable:",(),1i8=>i8);
                            send!(field,"setSelectable:",(),1i8=>i8);
                            send!(field,"setDrawsBackground:",(),1i8=>i8);
                            send!(field,"setBackgroundColor:",(),color(palette.surface)=>P);
                        } else {
                            send!(field,"setEditable:",(),0i8=>i8);
                            send!(field,"setBordered:",(),0i8=>i8);
                            let raised = matches!(c.kind, Kind::Badge | Kind::Callout | Kind::Code);
                            send!(field,"setDrawsBackground:",(),i8::from(raised)=>i8);
                            if raised {
                                send!(field,"setBackgroundColor:",(),color(if c.kind == Kind::Badge {badge.background} else {palette.raised})=>P);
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
                if let Kind::Checkbox(index)
                | Kind::Switch(index)
                | Kind::Slider(index)
                | Kind::Select(index)
                | Kind::Number(index)
                | Kind::Password(index)
                | Kind::Input(index) = c.kind
                {
                    send!(widget,"setTag:",(),index as isize=>isize);
                    send!(widget,"setTarget:",(),target=>P);
                    send!(widget,"setAction:",(),sel_registerName(c"infAction:".as_ptr())=>P);
                    send!(widget,"setContinuous:",(),0i8=>i8);
                }
                send!(content,"addSubview:",(),widget=>P);
                widgets.push(widget);
                send!(widget, "release", ());
            }

            Ok(Self {
                surfaces,
                widgets,
                entries,
            })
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
            let entry = *entries.get(index).ok_or("invalid AppKit response")?;
            if entry.is_null() {
                return Err("missing AppKit input".into());
            }
            let action = &form.actions[index];
            let special = match action.input.as_str() {
                "date" | "time" => {
                    let selected = send!(entry, "dateValue", P);
                    let calendar = send!(objc_getClass(c"NSCalendar".as_ptr()),"calendarWithIdentifier:",P,string("gregorian")=>P);
                    let components = send!(calendar,"components:fromDate:",P,(1usize<<2)|(1<<3)|(1<<4)|(1<<5)|(1<<6)=>usize,selected=>P);
                    if action.input == "date" {
                        Some(format!(
                            "{:04}-{:02}-{:02}",
                            send!(components, "year", isize),
                            send!(components, "month", isize),
                            send!(components, "day", isize)
                        ))
                    } else {
                        Some(format!(
                            "{:02}:{:02}",
                            send!(components, "hour", isize),
                            send!(components, "minute", isize)
                        ))
                    }
                }
                "color" => {
                    let selected = send!(entry, "color", P);
                    let space = send!(objc_getClass(c"NSColorSpace".as_ptr()), "sRGBColorSpace", P);
                    let c = send!(selected,"colorUsingColorSpace:",P,space=>P);
                    if c.is_null() {
                        return Err("invalid native color".into());
                    }
                    Some(
                        crate::ui_theme::Color(
                            (send!(c, "redComponent", f64) * 255.0).round() as u8,
                            (send!(c, "greenComponent", f64) * 255.0).round() as u8,
                            (send!(c, "blueComponent", f64) * 255.0).round() as u8,
                        )
                        .css(),
                    )
                }
                "checkbox" | "switch" => Some((send!(entry, "state", isize) != 0).to_string()),
                "slider" => Some((send!(entry, "doubleValue", f64).round() as i32).to_string()),
                "select" => Some(
                    action
                        .options
                        .get(send!(entry, "indexOfSelectedItem", isize) as usize)
                        .ok_or("native select has no choice")?
                        .clone(),
                ),
                _ => None,
            };
            if let Some(value) = special {
                return Ok(value);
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
            Ok(value.to_owned())
        }
    }
    unsafe fn destroy(&self) {
        unsafe {
            for &widget in self.widgets.iter().chain(&self.surfaces) {
                send!(widget, "removeFromSuperview", ());
            }
        }
    }
    unsafe fn patch(&self, old: &Form, next: &Form, viewport: i32) -> Result<()> {
        unsafe {
            for (surface, &panel) in next.surfaces.iter().zip(&self.surfaces) {
                send!(panel,"setFrame:",(),bounds(next,viewport,surface.x,surface.y,surface.w,surface.h)=>Rect);
            }
            for ((previous, current), &widget) in
                old.controls.iter().zip(&next.controls).zip(&self.widgets)
            {
                if old.height != next.height
                    || (previous.x, previous.y, previous.w, previous.h)
                        != (current.x, current.y, current.w, current.h)
                {
                    send!(widget,"setFrame:",(),bounds(next,viewport,current.x,current.y,current.w,current.h)=>Rect);
                }
                if previous.kind != current.kind || previous.text != current.text {
                    match current.kind {
                        Kind::Trigger(_) | Kind::Button(_) => style_button(widget, current, next),
                        Kind::Progress(n) => send!(widget,"setDoubleValue:",(),f64::from(n)=>f64),
                        Kind::Checkbox(_) | Kind::Switch(_) => {
                            send!(widget,"setState:",(),isize::from(current.text=="true")=>isize)
                        }
                        Kind::Select(index) => {
                            let i = next.actions[index]
                                .options
                                .iter()
                                .position(|option| option == &current.text)
                                .ok_or("invalid select")?;
                            send!(widget,"selectItemAtIndex:",(),i as isize=>isize);
                        }
                        Kind::Slider(_) => {
                            send!(widget,"setDoubleValue:",(),current.text.parse::<f64>().map_err(|_|"invalid slider")?=>f64)
                        }
                        Kind::Date(_) | Kind::Time(_) => set_date(widget, current)?,
                        Kind::Color(_) => {
                            send!(widget,"setColor:",(),color(crate::ui_theme::Color::parse(&current.text)?)=>P)
                        }
                        Kind::Divider => {}
                        _ => send!(widget,"setStringValue:",(),string(&current.text)=>P),
                    }
                }
            }
        }
        Ok(())
    }
}
