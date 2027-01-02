//! Native desktop UI using system widgets and the same typed transactional
//! component tree as the browser. No Python, network server, JS or shell.
use crate::{ui_core::Session, ui_layout::Node};

use crate::{
    ui_config::Window,
    ui_theme::{Palette, Variant},
};
#[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
const PREVIEW: &[u8] = include_bytes!("ui_assets/preview.gif");
#[cfg(not(target_arch = "wasm32"))]
const TONE: &[u8] = include_bytes!("../page/assets/media/test-tone.wav");
const SCROLL_ITEMS: &str = "INFINITE 1\n\nINFINITE 2\n\nINFINITE 3\n\nINFINITE 4\n\nINFINITE 5\n\nINFINITE 6\n\nINFINITE 7";

// Only a local picker can supply this path. Use an installed media decoder,
// never the file association or a shell. Do not allow nested file/network URLs.
#[cfg(not(target_arch = "wasm32"))]
fn play_local(path: &std::path::Path) -> bool {
    if !path.is_absolute() || !path.is_file() {
        return false;
    }
    let Some(player) = [
        "/usr/bin/ffplay",
        "/usr/local/bin/ffplay",
        "/opt/homebrew/bin/ffplay",
        r"C:\ffmpeg\bin\ffplay.exe",
        r"C:\Program Files\ffmpeg\bin\ffplay.exe",
    ]
    .iter()
    .find(|p| std::path::Path::new(p).is_file() && cfg!(windows) == p.ends_with(".exe")) else {
        return false;
    };
    let Ok(file) = std::fs::File::open(path) else {
        return false;
    };
    let mut cmd = std::process::Command::new(player);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x08000000);
    cmd.args(["-autoexit", "-protocol_whitelist", "pipe", "-i", "pipe:0"]);
    let Ok(mut child) = cmd.stdin(file).spawn() else {
        return false;
    };
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    true
}

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Heading,
    Label,
    Badge,
    Caption,
    Callout,
    Trigger(usize),
    Checkbox(usize),
    Switch(usize),
    Select(usize),
    Slider(usize),
    Number(usize),
    Password(usize),
    Date(usize),
    Time(usize),
    Color(usize),
    Widget,
    Code,
    ListItem,
    Divider,
    Progress(u8),
    Input(usize),
    Button(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub kind: Kind,
    pub text: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub variant: Variant,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub event: String,
    pub label: String,
    pub input: String,
    pub options: Vec<String>,
    pub initial: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Surface {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub raised: bool,
}
#[derive(Clone, Debug)]
pub struct Form {
    pub width: i32,
    pub height: i32,
    pub controls: Vec<Control>,
    pub actions: Vec<Action>,
    pub surfaces: Vec<Surface>,
    pub window: Window,
    pub palette: Palette,
    // Studio consumes the same preorder boxes as desktop, without OS widgets.
    #[cfg(target_arch = "wasm32")]
    pub boxes: Vec<[i32; 4]>,
}

// Shared transform for the eight catalog effects. Index zero is stopped.
pub fn motion(index: usize, seconds: f64) -> [f64; 6] {
    let t = (seconds / 1.8).rem_euclid(1.0);
    let phase = t * std::f64::consts::TAU;
    let ease = |v: f64| {
        let v = v.clamp(0.0, 1.0);
        v * v * (3.0 - 2.0 * v)
    };
    let rise = ease((t / 0.45).min((1.0 - t) / 0.4));
    let cycle = (1.0 - phase.cos()) * 0.5;
    let mut frame = [0.0, 0.0, 1.0, 1.0, 0.0, 1.0];
    match index {
        1 => frame[5] = 0.22 + 0.78 * rise,
        2 => frame[0] = -24.0 + 48.0 * rise,
        3 => {
            frame[2] = 0.65 + 0.53 * cycle;
            frame[3] = frame[2];
        }
        4 => {
            frame[2] = 1.0 + 0.12 * cycle;
            frame[3] = frame[2];
        }
        5 => frame[4] = phase,
        6 => frame[1] = 10.0 - 25.0 * phase.sin().powi(2),
        7 => frame[2] = phase.cos().abs().max(0.05),
        8 => {}
        _ => {}
    }
    frame
}

fn control(form: &mut Form, kind: Kind, text: &str, x: i32, y: i32, w: i32, h: i32) {
    form.controls.push(Control {
        kind,
        text: text.into(),
        x,
        y,
        w,
        h,
        variant: Variant::Primary,
    });
}
fn text_height(text: &str, width: i32, glyph_width: i32, line_height: i32) -> i32 {
    let columns = (width / glyph_width).max(1) as usize;
    let lines: usize = text
        .split('\n')
        .map(|line| {
            line.chars()
                .map(|ch| match ch as u32 {
                    0x1100..=0x115f
                    | 0x2e80..=0xa4cf
                    | 0xac00..=0xd7af
                    | 0xf900..=0xfaff
                    | 0xfe10..=0xfe6f
                    | 0xff00..=0xff60
                    | 0x1f300..=0x1faff
                    | 0x20000..=0x3ffff => 2usize,
                    _ => 1,
                })
                .sum::<usize>()
                .div_ceil(columns)
                .max(1)
        })
        .sum();
    ((lines.min(512) as i32) * line_height + 8).max(line_height + 8)
}

fn layout(form: &mut Form, node: &Node, x: i32, y: i32, w: i32) -> Result<i32> {
    #[cfg(target_arch = "wasm32")]
    let index = {
        form.boxes.push([x, y, w, 0]);
        form.boxes.len() - 1
    };
    let bottom = layout_node(form, node, x, y, w)?;
    #[cfg(target_arch = "wasm32")]
    {
        form.boxes[index][3] = bottom - y;
    }
    Ok(bottom)
}

fn layout_node(form: &mut Form, node: &Node, x: i32, y: i32, w: i32) -> Result<i32> {
    let gap = form.palette.gap;
    let body = form.palette.body_size;
    let label_height = |s: &str, width| text_height(s, width, body / 2 + 1, body + 7);
    let control_h = form.palette.control_height.max(form.palette.body_size + 14);
    // Intrinsic-width controls wrap instead of stretching across the window.
    // Ordinary rows retain their equal-width layout for forms and dashboards.
    if node.kind == "inline" {
        let mut left = x;
        let mut top = y;
        let mut bottom = y;
        for child in &node.children {
            let width = if matches!(child.kind, "button" | "badge") {
                let glyphs = child.text.chars().count().min(2048) as i32;
                (glyphs * (body / 2 + 3) + 24).max(control_h).min(w)
            } else {
                w
            };
            if left > x && left + width > x + w {
                top = bottom + gap;
                left = x;
            }
            bottom = bottom.max(layout(form, child, left, top, width)?);
            left += width + gap;
        }
        return Ok(bottom);
    }
    if matches!(
        node.kind,
        "row" | "grid" | "column" | "card" | "toolbar" | "navigation" | "list" | "panel"
    ) {
        let pad = if matches!(node.kind, "card" | "panel" | "toolbar" | "navigation") && w >= 80 {
            form.palette.padding.min(((w - 112) / 2).max(0))
        } else {
            0
        };
        let outer_w = w;
        let surface = if matches!(node.kind, "card" | "panel" | "toolbar" | "navigation") {
            let index = form.surfaces.len();
            form.surfaces.push(Surface {
                x,
                y,
                w: outer_w,
                h: 0,
                raised: matches!(node.kind, "toolbar" | "navigation"),
            });
            Some(index)
        } else {
            None
        };
        let w = (w - 2 * pad).max(1);
        let icons = matches!(node.kind, "row" | "toolbar")
            && node.children.iter().all(|n| {
                n.kind == "button"
                    && n.text.chars().count() == 1
                    && !n.text.chars().any(char::is_alphanumeric)
            });
        let cols = if icons {
            ((w + gap) / (control_h + gap)).max(1) as usize
        } else if matches!(node.kind, "row" | "grid" | "toolbar" | "navigation") {
            let compact = node.children.iter().all(|n| {
                if n.kind == "column" && n.children.first().is_some_and(|c| c.kind == "widget") {
                    return true;
                }
                let short_title = node.kind == "toolbar" && n.kind == "heading";
                (n.kind == "button" || short_title) && n.text.chars().count() <= 12
            });
            let tiles = node
                .children
                .iter()
                .all(|n| n.kind == "badge" && n.text.chars().count() <= 6);
            let minimum = if tiles {
                56
            } else if compact {
                124
            } else {
                180
            };
            let fit = ((w + gap) / (minimum + gap)).max(1) as usize;
            let limit = if node.kind == "grid" { 2 } else { 4 };
            fit.min(limit).min(node.children.len().max(1))
        } else {
            1
        };
        let cell = if icons {
            control_h.min(w)
        } else {
            (w - (cols as i32 - 1) * gap) / cols as i32
        };
        let mut top = y + pad;
        for row in node.children.chunks(cols) {
            let mut bottom = top;
            for (col, child) in row.iter().enumerate() {
                // Distribute integer remainders so a row ends exactly at the inset.
                let col = col as i32;
                let extra = if icons { 0 } else { (w + gap) % cols as i32 };
                let left = x + pad + col * (cell + gap) + col.min(extra);
                let width = cell + i32::from(col < extra);
                bottom = bottom.max(layout(form, child, left, top, width)?);
            }
            top = bottom + gap;
        }
        if !node.children.is_empty() {
            top -= gap;
        }
        if let Some(index) = surface {
            top = top.max(y + 1);
            form.surfaces[index].h = (top + pad - y).max(1);
        }
        return Ok(top + pad);
    }
    let h = match node.kind {
        "heading" | "text" | "badge" | "caption" | "callout" | "code" | "list-item" => {
            let (glyph, line) = if node.kind == "heading" {
                (
                    form.palette.heading_size / 2 + 1,
                    form.palette.heading_size + 6,
                )
            } else if node.kind == "caption" {
                (7, 19)
            } else {
                (form.palette.body_size / 2 + 2, form.palette.body_size + 9)
            };
            let inset = if matches!(node.kind, "code" | "badge" | "callout") {
                16
            } else {
                0
            };
            let mut h = text_height(&node.text, w - inset, glyph, line);
            if node.kind == "badge" && node.text.chars().count() <= 3 {
                h = h.max(control_h);
            }
            let kind = match node.kind {
                "heading" => Kind::Heading,
                "badge" => Kind::Badge,
                "caption" => Kind::Caption,
                "callout" => Kind::Callout,
                "code" => Kind::Code,
                "list-item" => Kind::ListItem,
                _ => Kind::Label,
            };
            control(form, kind, &node.text, x, y, w, h);
            if kind == Kind::Badge {
                form.controls.last_mut().expect("badge control").variant = match node.variant {
                    "success" => Variant::Secondary,
                    "danger" => Variant::Danger,
                    "warning" => Variant::Chip,
                    "outline" => Variant::Outline,
                    _ => Variant::Primary,
                };
            }
            h
        }
        "widget" => {
            let h = crate::ui_layout::widget_height(&node.text).ok_or("invalid widget")?;
            control(form, Kind::Widget, &node.text, x, y, w, h);
            h
        }
        "spacer" => form.palette.space_4,
        "divider" => {
            control(form, Kind::Divider, "", x, y, w, 4);
            4
        }
        "progress" => {
            let n = node
                .text
                .parse::<u8>()
                .map_err(|_| "invalid native progress")?;
            if n > 100 {
                return Err("invalid native progress".into());
            }
            control(form, Kind::Progress(n), &format!("{n}%"), x, y, w, 24);
            24
        }
        "button" | "action" | "checkbox" | "switch" | "select" | "slider" | "password"
        | "number" | "input" | "date" | "time" | "color" | "timed-input" => {
            let (event, input) = node.input.split_once(':').ok_or("invalid native action")?;
            if !matches!(input, "int" | "float" | "bool" | "string") {
                return Err("invalid native input type".into());
            }
            let index = form.actions.len();
            if index >= 64 {
                return Err("native form permits at most 64 visible actions".into());
            }
            form.actions.push(Action {
                event: event.into(),
                label: node.text.clone(),
                input: if node.kind == "button" {
                    "trigger".into()
                } else if node.kind == "action" || node.kind == "input" {
                    input.into()
                } else {
                    node.kind.into()
                },
                options: node.options.clone(),
                initial: node.value.clone(),
            });
            if node.kind == "button" {
                let h = text_height(
                    &node.text,
                    (w - 16).max(1),
                    form.palette.body_size / 2 + 3,
                    form.palette.body_size + 9,
                )
                .max(control_h);
                control(form, Kind::Trigger(index), &node.text, x, y, w, h);
                form.controls.last_mut().expect("new button").variant = match node.variant {
                    "secondary" => Variant::Secondary,
                    "outline" => Variant::Outline,
                    "ghost" => Variant::Ghost,
                    "danger" => Variant::Danger,
                    "chip" => Variant::Chip,
                    _ => Variant::Primary,
                };
                return Ok(y + h);
            }
            // All desktop adapters commit toggles directly. Keep labels inline.
            if matches!(node.kind, "checkbox" | "switch") {
                let (kind, size) = if node.kind == "switch" {
                    (Kind::Switch(index), 44)
                } else {
                    (Kind::Checkbox(index), 22)
                };
                let inset = size + gap;
                let label_h = label_height(&node.text, w - inset);
                control(form, kind, &node.value, x, y + 3, size, 24);
                control(
                    form,
                    Kind::Label,
                    &node.text,
                    x + inset,
                    y,
                    w - inset,
                    label_h,
                );
                return Ok(y + label_h.max(30));
            }
            let label_h = label_height(&node.text, w);
            control(form, Kind::Label, &node.text, x, y, w, label_h);
            let initial = if node.kind == "action" && input == "bool" {
                "true"
            } else {
                &node.value
            };
            let field = match node.kind {
                "checkbox" => Kind::Checkbox(index),
                "switch" => Kind::Switch(index),
                "select" => Kind::Select(index),
                "slider" => Kind::Slider(index),
                "password" => Kind::Password(index),
                "date" => Kind::Date(index),
                "time" => Kind::Time(index),
                "color" => Kind::Color(index),
                "number" => Kind::Number(index),
                _ => Kind::Input(index),
            };
            let field_h = if cfg!(target_os = "linux") && matches!(field, Kind::Date(_)) {
                190
            } else {
                control_h
            };
            if matches!(
                node.kind,
                "input" | "number" | "password" | "select" | "slider"
            ) || (cfg!(target_os = "linux") && !matches!(node.kind, "action" | "timed-input"))
                || (cfg!(any(target_os = "windows", target_arch = "wasm32"))
                    && node.kind == "color")
            {
                let width = match field {
                    Kind::Date(_) => w.min(350),
                    _ => w,
                };
                control(form, field, initial, x, y + label_h, width, field_h);
                return Ok(y + label_h + field_h);
            }
            let button_w = (body * 4 + 24).max(84);
            if w < 220.max(button_w + gap + 100) || field_h > control_h {
                control(form, field, initial, x, y + label_h, w, field_h);
                control(
                    form,
                    Kind::Button(index),
                    "Apply",
                    x,
                    y + label_h + field_h + gap,
                    w,
                    control_h,
                );
                label_h + field_h + control_h + gap
            } else {
                control(
                    form,
                    field,
                    initial,
                    x,
                    y + label_h,
                    w - button_w - gap,
                    control_h,
                );
                control(
                    form,
                    Kind::Button(index),
                    "Apply",
                    x + w - button_w,
                    y + label_h,
                    button_w,
                    control_h,
                );
                label_h + control_h
            }
        }
        _ => return Err("unknown native component".into()),
    };
    Ok(y + h)
}
impl Form {
    pub fn from_session(session: &Session, width: i32, status: &str) -> Result<Self> {
        Self::with_window(
            session,
            &Window {
                width,
                ..Window::default()
            },
            status,
        )
    }

    pub fn with_window(session: &Session, window: &Window, status: &str) -> Result<Self> {
        let width = window.width;
        if !(360..=1200).contains(&width) {
            return Err("native window width must be 360..1200".into());
        }
        let node = session
            .model()
            .ok_or("native desktop requires a declarative UI tree")?;
        let mut form = Self {
            width,
            height: 0,
            controls: Vec::new(),
            actions: Vec::new(),
            surfaces: Vec::new(),
            window: window.clone(),
            palette: window.palette()?,
            #[cfg(target_arch = "wasm32")]
            boxes: Vec::new(),
        };
        let padding = form.palette.padding;
        let mut bottom = layout(&mut form, node, padding, padding, width - 2 * padding)?;
        if !status.is_empty() {
            let status: String = status.chars().take(512).collect();
            let height = text_height(&status, width - 24, 12, 22);
            control(
                &mut form,
                Kind::Label,
                &status,
                12,
                bottom + 8,
                width - 24,
                height,
            );
            bottom += height + 8;
        }
        form.height = (bottom + padding.max(8)).max(window.min_height);
        for (i, a) in form.controls.iter().enumerate() {
            if a.x < 0
                || a.y < 0
                || a.w <= 0
                || a.h <= 0
                || a.x + a.w > form.width
                || a.y + a.h > form.height
            {
                return Err("native control exceeds form bounds".into());
            }
            if form.controls[..i]
                .iter()
                .any(|b| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h)
            {
                return Err("native controls overlap".into());
            }
        }
        Ok(form)
    }
    pub fn surface_at(&self, c: &Control) -> Option<&Surface> {
        self.surfaces
            .iter()
            .rev()
            .find(|s| c.x >= s.x && c.y >= s.y && c.x + c.w <= s.x + s.w && c.y + c.h <= s.y + s.h)
    }
    pub fn describe(&self) -> String {
        use std::fmt::Write;
        let mut s = format!(
            "Native form {}x{}\nTheme {} background {} text {}\nWindow {} ({})\n",
            self.width,
            self.height,
            if self.window.dark { "dark" } else { "light" },
            self.palette.bg.css(),
            self.palette.text.css(),
            self.window.title,
            if self.window.custom {
                "custom"
            } else {
                "system"
            }
        );
        for c in &self.controls {
            writeln!(s, "{:?} {} {} {} {} {}", c.kind, c.x, c.y, c.w, c.h, c.text).unwrap();
        }
        for c in self
            .controls
            .iter()
            .filter(|c| matches!(c.kind, Kind::Trigger(_)))
        {
            let style = self.palette.button(c.variant, false);
            writeln!(
                s,
                "Style {:?} {:?} {} {} {}",
                c.kind,
                c.variant,
                style.background.css(),
                style.foreground.css(),
                style.radius
            )
            .unwrap();
        }
        s
    }
}
/// In-place reconciliation is safe when widget classes and event bindings
/// are unchanged. Geometry, text, progress and input values may still differ.
pub fn can_reuse(old: &Form, new: &Form) -> bool {
    old.controls.len() == new.controls.len()
        && old.surfaces.len() == new.surfaces.len()
        && old
            .surfaces
            .iter()
            .zip(&new.surfaces)
            .all(|(a, b)| a.raised == b.raised)
        && old.actions.len() == new.actions.len()
        && old
            .actions
            .iter()
            .zip(&new.actions)
            .all(|(a, b)| a.event == b.event && a.input == b.input && a.options == b.options)
        && old.controls.iter().zip(&new.controls).all(|(a, b)| {
            (a.kind == b.kind || matches!((a.kind, b.kind), (Kind::Progress(_), Kind::Progress(_))))
                && (a.kind != Kind::Widget || a.text == b.text)
                && a.variant == b.variant
        })
}

pub(crate) struct Reaction {
    pub form: Option<Form>,
    pub clear_input: bool,
    pub close: bool,
    pub poll: bool,
}
/// Trusted host workflows can receive clock and window-close events in addition
/// to the same validated widget actions. Guest sessions never receive these.
pub enum HostEvent {
    Action(usize, String, Vec<(usize, String)>),
    Tick,
    Close,
}
#[derive(Default)]
pub struct HostUpdate {
    pub form: Option<Form>,
    pub close: bool,
    pub poll: bool,
}
pub(crate) const TICK: usize = usize::MAX;
pub(crate) const CLOSE: usize = usize::MAX - 1;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub(crate) fn smoke_action(form: &Form, step: usize, script: &[&str]) -> Result<Option<usize>> {
    if script.is_empty() {
        return Ok(if step < 2 {
            form.actions.iter().position(|a| a.input == "trigger")
        } else {
            None
        });
    }
    script
        .get(step)
        .map(|id| {
            form.actions
                .iter()
                .position(|a| a.event == *id && a.input == "trigger")
                .ok_or_else(|| format!("missing native smoke action {id}"))
        })
        .transpose()
}

/// Retain the outer native window for an entire trusted host workflow.
/// Polling is opt-in and runs on the UI thread; the worker never touches widgets.
pub fn present_host(
    initial: &Form,
    smoke: bool,
    script: &[&str],
    mut handler: impl FnMut(&Form, HostEvent) -> Result<HostUpdate>,
) -> Result<()> {
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    {
        let mut react = |form: &Form, index: usize, value: String, values: Vec<(usize, String)>| {
            let event = match index {
                TICK => HostEvent::Tick,
                CLOSE => HostEvent::Close,
                _ => HostEvent::Action(index, value, values),
            };
            let update = handler(form, event)?;
            Ok(Reaction {
                form: update.form,
                clear_input: false,
                close: update.close,
                poll: update.poll,
            })
        };
        platform::present_live(initial, smoke, Some(&mut react), true, script)?;
        Ok(())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = (initial, smoke, script, &mut handler);
        Err("no native desktop adapter for this host".into())
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub(crate) type React<'a> =
    dyn FnMut(&Form, usize, String, Vec<(usize, String)>) -> Result<Reaction> + 'a;

#[cfg(target_os = "linux")]
#[path = "native_ui_gtk.rs"]
mod platform;
#[cfg(target_os = "windows")]
#[path = "native_ui_win.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "native_ui_mac.rs"]
mod platform;
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
mod platform {
    pub fn present(_: &super::Form, _: bool) -> super::Result<Option<(usize, String)>> {
        Err("no native desktop adapter for this host".into())
    }
}

/// Headless dependency probe; never creates a window.
pub fn availability() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        platform::availability()
    }
    #[cfg(target_os = "windows")]
    {
        "Win32 adapter built in (interactive desktop required)"
    }
    #[cfg(target_os = "macos")]
    {
        "AppKit adapter built in (interactive desktop required)"
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        "native desktop adapter unavailable; CLI and web UI remain available"
    }
}

/// Native events use the same Session::dispatch validation/rollback as web,
/// but cross no HTTP or foreign scripting boundary.
pub fn run(session: &mut Session, width: i32, smoke: bool) -> Result<()> {
    run_with_window(
        session,
        &Window {
            width,
            ..Window::default()
        },
        smoke,
    )
}

/// Present a validated form once, returning its selected action and typed value.
/// Trusted host workflows (such as native setup) use this same renderer.
pub fn present_form(form: &Form, smoke: bool) -> Result<Option<(usize, String)>> {
    if form.window.custom && !cfg!(windows) {
        return Err("custom window chrome is currently supported on Windows only".into());
    }
    platform::present(form, smoke)
}

pub fn run_with_window(session: &mut Session, window: &Window, smoke: bool) -> Result<()> {
    if window.custom && !cfg!(windows) {
        return Err("custom window chrome is currently supported on Windows only".into());
    }
    let mut status = String::new();
    let initial = Form::with_window(session, window, "")?;
    let mut started = std::time::Instant::now();
    let mut react = |form: &Form,
                     index: usize,
                     value: String,
                     _values: Vec<(usize, String)>|
     -> Result<Reaction> {
        let action = form
            .actions
            .get(index)
            .ok_or("invalid native event index")?;
        let timed = action.input == "timed-input";
        let value = if timed {
            format!(
                "{:08}{value}",
                started.elapsed().as_millis().clamp(1, 99_999_999)
            )
        } else {
            value
        };
        let before = session.revision();
        let previous_status = std::mem::take(&mut status);
        let success = match session.dispatch(&action.event, &value) {
            Ok(_) => true,
            Err(error) => {
                status = error;
                false
            }
        };
        let changed = before != session.revision();
        if success && (timed || changed) {
            started = std::time::Instant::now();
        }
        let next = if changed || status != previous_status {
            Some(Form::with_window(session, window, &status)?)
        } else {
            None
        };
        Ok(Reaction {
            form: next,
            clear_input: success && matches!(action.input.as_str(), "timed-input" | "password"),
            close: false,
            poll: false,
        })
    };
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    {
        platform::present_live(&initial, smoke, Some(&mut react), false, &[])?;
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        // Unsupported-platform fallback.
        let mut form = initial;
        while let Some((index, value)) = platform::present(&form, smoke)? {
            let update = react(&form, index, value, Vec::new())?;
            let _ = update.clear_input;
            if let Some(next) = update.form {
                form = next;
            }
            if smoke {
                break;
            }
        }
    }
    Ok(())
}
