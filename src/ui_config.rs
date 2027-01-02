//! Portable, bounded build manifest for the native UI backend (not HTML/CSS execution).
use crate::{
    ui_core::{parse_type, parse_value, Event},
    ui_theme::{Color, Palette},
    value::Value,
};
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct Window {
    pub title: String,
    pub width: i32,
    pub min_height: i32,
    pub shadow: i32,
    pub styles: Vec<(String, String)>,
    pub dark: bool,
    pub custom: bool,
    pub title_height: i32,
    pub title_bg: Option<Color>,
    pub title_fg: Option<Color>,
    pub minimize: bool,
    pub maximize: bool,
    pub close_label: String,
    pub minimize_label: String,
    pub maximize_label: String,
}
impl Default for Window {
    fn default() -> Self {
        Self {
            title: "INFINITE".into(),
            width: 640,
            min_height: 0,
            shadow: 0,
            styles: Vec::new(),
            dark: false,
            custom: false,
            title_height: 40,
            title_bg: None,
            title_fg: None,
            minimize: true,
            maximize: true,
            close_label: "×".into(),
            minimize_label: "−".into(),
            maximize_label: "□".into(),
        }
    }
}
impl Window {
    pub fn palette(&self) -> Result<Palette, String> {
        let mut palette = Palette::load(self.dark)?;
        for (key, value) in &self.styles {
            match key.as_str() {
                "background" => palette.bg = Color::parse(value)?,
                "surface" => palette.surface = Color::parse(value)?,
                "raised" => palette.raised = Color::parse(value)?,
                "foreground" => palette.text = Color::parse(value)?,
                "muted" => palette.muted = Color::parse(value)?,
                "border" => palette.line = Color::parse(value)?,
                "accent" => palette.accent = Color::parse(value)?,
                "on-accent" => palette.on_accent = Color::parse(value)?,
                "gap" => palette.gap = number(value, 0..=48)?,
                "padding" => palette.padding = number(value, 0..=48)?,
                "radius" => {
                    palette.radius = number(value, 0..=48)?;
                    palette.radius_md = palette.radius;
                }
                "control-height" => palette.control_height = number(value, 32..=128)?,
                "font-size" => palette.body_size = number(value, 10..=32)?,
                "heading-size" => palette.heading_size = number(value, 12..=48)?,
                _ => return Err(format!("unknown style {key}")),
            }
        }
        Ok(palette)
    }
}
#[derive(Clone, Debug)]
pub struct Config {
    pub state: Value,
    pub view: String,
    pub events: Vec<Event>,
    pub window: Window,
}

fn flag(value: &str) -> Result<bool, String> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err("expected true or false".into()),
    }
}
fn number(value: &str, range: std::ops::RangeInclusive<i32>) -> Result<i32, String> {
    value
        .parse()
        .ok()
        .filter(|n| range.contains(n))
        .ok_or("window value out of range".into())
}
fn label(value: &str, max: usize) -> Result<String, String> {
    if value.is_empty() || value.len() > max || value.chars().any(char::is_control) {
        return Err("invalid UI label".into());
    }
    Ok(value.into())
}
fn id(s: &str) -> Result<String, String> {
    if s.is_empty()
        || s.len() > 64
        || s == "main"
        || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err("invalid UI identifier".into());
    }
    Ok(s.into())
}
pub fn parse(source: &str) -> Result<Config, String> {
    if source.len() > 32_768 {
        return Err("native UI config exceeds 32 KiB".into());
    }
    let mut lines = source.lines();
    if lines.next() != Some("INFINITE-NATIVE 1") {
        return Err("expected INFINITE-NATIVE 1".into());
    }
    let mut window = Window::default();
    let mut state = None;
    let mut view = None;
    let mut events = Vec::new();
    let mut fields = HashSet::new();
    let mut event_ids = HashSet::new();
    for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let (key, value) = line
            .split_once('\t')
            .ok_or("native UI config requires tab-separated fields")?;
        if key != "event" && !fields.insert(key) {
            return Err(format!("duplicate native UI field {key}"));
        }
        match key {
            "state" => {
                let (ty, initial) = value
                    .split_once('\t')
                    .ok_or("state requires type and initial value")?;
                state = Some(parse_value(parse_type(ty)?, initial)?);
            }
            "view" => view = Some(id(value)?),
            "event" => {
                let parts: Vec<_> = value.split('\t').collect();
                let [event, handler, ty, caption] = parts.as_slice() else {
                    return Err("event requires ID, handler, type and label".into());
                };
                if events.len() == 256 || !event_ids.insert(*event) {
                    return Err("too many or duplicate UI events".into());
                }
                events.push(Event {
                    id: id(event)?,
                    handler: id(handler)?,
                    input: parse_type(ty)?,
                    label: label(caption, 128)?,
                });
            }
            "title" => window.title = label(value, 128)?,
            "width" => window.width = number(value, 360..=1200)?,
            "height" => window.min_height = number(value, 100..=2400)?,
            "shadow" => window.shadow = number(value, 0..=16)?,
            "background" | "surface" | "raised" | "foreground" | "muted" | "border" | "accent"
            | "on-accent" | "gap" | "padding" | "radius" | "control-height" | "font-size"
            | "heading-size" => window.styles.push((key.into(), value.into())),
            "theme" => {
                window.dark = match value {
                    "light" => false,
                    "dark" => true,
                    _ => return Err("theme must be light or dark".into()),
                }
            }
            "chrome" => {
                window.custom = match value {
                    "system" => false,
                    "custom" => true,
                    _ => return Err("chrome must be system or custom".into()),
                }
            }
            "title-height" => window.title_height = number(value, 32..=80)?,
            "title-bg" => window.title_bg = Some(Color::parse(value)?),
            "title-fg" => window.title_fg = Some(Color::parse(value)?),
            "minimize" => window.minimize = flag(value)?,
            "maximize" => window.maximize = flag(value)?,
            "close-label" => window.close_label = label(value, 16)?,
            "minimize-label" => window.minimize_label = label(value, 16)?,
            "maximize-label" => window.maximize_label = label(value, 16)?,
            _ => return Err(format!("unknown native UI field {key}")),
        }
    }
    let state = state.ok_or("native UI state required")?;
    let view = view.ok_or("native UI view required")?;
    if events.is_empty() || events.iter().any(|e| e.handler == view) {
        return Err("native UI requires distinct view and event handler".into());
    }
    window.palette()?;
    Ok(Config {
        state,
        view,
        events,
        window,
    })
}

#[cfg(test)]
mod registry_tests {
    use super::parse;

    #[test]
    fn routed_native_event_registry_is_bounded() {
        let mut config = String::from("INFINITE-NATIVE 1\nstate\tint\t0\nview\tview\n");
        for index in 0..256 {
            config.push_str(&format!("event\te{index}\th{index}\tbool\tAction\n"));
        }
        assert_eq!(parse(&config).unwrap().events.len(), 256);
        config.push_str("event\toverflow\toverflow\tbool\tOverflow\n");
        assert!(parse(&config).is_err());
    }
}
