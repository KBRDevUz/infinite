//! Bounded declarative UI tree. Guest strings are data, not markup or code.
use crate::ui_core::Event;
use std::fmt::Write;

const MAX_NODES: usize = 256;
const MAX_DEPTH: usize = 12;
const MAX_FIELD: usize = 2048;

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: &'static str,
    pub text: String,
    pub input: String,
    pub children: Vec<Node>,
    pub variant: &'static str,
    pub value: String,
    pub options: Vec<String>,
}

fn string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch.is_control() => write!(out, "\\u{:04x}", ch as u32).unwrap(),
            ch => out.push(ch),
        }
    }
    out.push('"');
}

fn json(node: &Node, out: &mut String) {
    out.push_str("{\"kind\":");
    string(out, node.kind);
    out.push_str(",\"text\":");
    string(out, &node.text);
    out.push_str(",\"input\":");
    string(out, &node.input);
    out.push_str(",\"variant\":");
    string(out, node.variant);
    out.push_str(",\"value\":");
    string(out, &node.value);
    out.push_str(",\"options\":[");
    for (index, option) in node.options.iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        string(out, option);
    }
    out.push_str("],\"children\":[");
    for (index, child) in node.children.iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        json(child, out);
    }
    out.push_str("]}");
}

// Fixed, local presentations. Guest strings cannot specify files or URLs.
pub const EFFECTS: [&str; 9] = [
    "still", "fade", "slide", "scale", "pulse", "spin", "bounce", "flip", "shimmer",
];

// Normalized strokes, with a new move at each slash. No markup or URLs.
pub fn strokes(name: &str) -> Option<Vec<(bool, f64, f64)>> {
    let mut points = Vec::new();
    for line in name.strip_prefix("draw:")?.split('/') {
        let start = points.len();
        for point in line.split(' ') {
            let (x, y) = point.split_once(',')?;
            let x = x.parse::<u16>().ok()?;
            let y = y.parse::<u16>().ok()?;
            if x > 1000 || y > 1000 || points.len() >= 256 {
                return None;
            }
            points.push((
                points.len() == start,
                f64::from(x) / 1000.,
                f64::from(y) / 1000.,
            ));
        }
        if points.len() - start < 2 {
            return None;
        }
    }
    Some(points)
}

pub fn widget_height(name: &str) -> Option<i32> {
    match name {
        _ if EFFECTS.contains(&name) => Some(98),
        "clock" | "utc" => Some(56),
        "media" | "file" | "tone" | "motion" => Some(48),
        _ if strokes(name).is_some() => Some(112),
        "scroll" | "vector" => Some(112),
        "video" | "poster" => Some(144),
        _ => None,
    }
}

fn layout(kind: &'static str) -> Node {
    Node {
        kind,
        text: String::new(),
        input: String::new(),
        children: Vec::new(),
        variant: "primary",
        value: String::new(),
        options: Vec::new(),
    }
}

/// Grammar: INFINITE-UI 1, tab-separated leaf data, row/inline/column/grid/card/end.
/// Only configured event identifiers can become interactive actions.
pub fn parse(source: &str, events: &[Event]) -> Result<Node, String> {
    if source.len() > 65_536 {
        return Err("UI tree input limit exceeded".into());
    }
    let mut lines = source.lines();
    if lines.next() != Some("INFINITE-UI 1") {
        return Err("UI tree requires INFINITE-UI 1 header".into());
    }
    let mut stack = vec![layout("column")];
    let mut count = 0;
    for line in lines {
        if line == "end" {
            if stack.len() <= 1 {
                return Err("unmatched UI end".into());
            }
            let node = stack.pop().expect("checked stack");
            stack.last_mut().expect("root").children.push(node);
            continue;
        }
        count += 1;
        if count > MAX_NODES {
            return Err("UI node limit exceeded".into());
        }
        let (kind, data) = line.split_once('\t').unwrap_or((line, ""));
        let group = match kind {
            "row" => Some("row"),
            "inline" => Some("inline"),
            "column" => Some("column"),
            "grid" => Some("grid"),
            "card" => Some("card"),
            "toolbar" => Some("toolbar"),
            "navigation" => Some("navigation"),
            "list" => Some("list"),
            "panel" => Some("panel"),
            _ => None,
        };
        if let Some(group) = group {
            if !data.is_empty() || stack.len() >= MAX_DEPTH {
                return Err("invalid UI group or nesting limit".into());
            }
            stack.push(layout(group));
            continue;
        }
        if data.len() > MAX_FIELD || data.chars().any(|ch| ch.is_control() && ch != '\t') {
            return Err("invalid UI field".into());
        }
        let mut node = match kind {
            "heading" => layout("heading"),
            "text" => layout("text"),
            "badge" => layout("badge"),
            "caption" => layout("caption"),
            "callout" => layout("callout"),
            "progress" => layout("progress"),
            "action" => layout("action"),
            "button" => layout("button"),
            "checkbox" => layout("checkbox"),
            "switch" => layout("switch"),
            "select" => layout("select"),
            "slider" => layout("slider"),
            "password" => layout("password"),
            "timed-input" => layout("timed-input"),
            "date" => layout("date"),
            "color" => layout("color"),
            "time" => layout("time"),
            "number" => layout("number"),
            "input" => layout("input"),
            "widget" if widget_height(data).is_some() => layout("widget"),
            "code" => layout("code"),
            "list-item" => layout("list-item"),
            "spacer" if data.is_empty() => layout("spacer"),
            "divider" if data.is_empty() => layout("divider"),
            _ => return Err("unknown UI component".into()),
        };
        if kind == "progress" && !data.parse::<u8>().is_ok_and(|n| n <= 100) {
            return Err("progress must be an integer from 0 to 100".into());
        }
        if matches!(
            kind,
            "action"
                | "button"
                | "checkbox"
                | "switch"
                | "select"
                | "slider"
                | "password"
                | "timed-input"
                | "date"
                | "color"
                | "time"
                | "number"
                | "input"
        ) {
            let parts: Vec<_> = data.split('\t').collect();
            let event = events
                .iter()
                .find(|event| event.id == parts[0])
                .ok_or("unknown UI action")?;
            use crate::ast::Type;
            match kind {
                "button" => {
                    if event.input != Type::Bool || parts.len() > 2 {
                        return Err(
                            "UI button requires a boolean event and optional variant".into()
                        );
                    }
                    node.variant = match parts.get(1).copied().unwrap_or("primary") {
                        "primary" => "primary",
                        "secondary" => "secondary",
                        "outline" => "outline",
                        "ghost" => "ghost",
                        "danger" => "danger",
                        "chip" => "chip",
                        _ => return Err("invalid button variant".into()),
                    };
                }
                "checkbox" | "switch" => {
                    if event.input != Type::Bool
                        || parts.len() != 2
                        || !matches!(parts[1], "true" | "false")
                    {
                        return Err(
                            "checkbox/switch requires boolean event and initial value".into()
                        );
                    }
                    node.value = parts[1].into();
                }
                "slider" | "number" => {
                    if event.input != Type::Int
                        || parts.len() != 2
                        || !parts[1].parse::<u8>().is_ok_and(|n| n <= 100)
                    {
                        return Err(
                            "slider/number requires int event and initial value 0..100".into()
                        );
                    }
                    node.value = parts[1].into();
                }
                "select" => {
                    if event.input != Type::String
                        || !(3..=22).contains(&parts.len())
                        || !parts[2..].contains(&parts[1])
                        || parts[2..].iter().any(|s| s.is_empty() || s.len() > 128)
                    {
                        return Err(
                            "select requires string event, initial value and 1..20 choices".into(),
                        );
                    }
                    let unique: std::collections::HashSet<_> = parts[2..].iter().collect();
                    if unique.len() != parts.len() - 2 {
                        return Err("duplicate select choice".into());
                    }
                    node.value = parts[1].into();
                    node.options = parts[2..].iter().map(|s| (*s).into()).collect();
                }
                "date" | "color" | "time" => {
                    if event.input != Type::String
                        || parts.len() != 2
                        || !picker_valid(kind, parts[1])
                    {
                        return Err("picker needs a valid string initial value".into());
                    }
                    node.value = parts[1].into();
                }
                "timed-input" | "password" => {
                    if event.input != Type::String || parts.len() != 1 {
                        return Err(
                            "password/timed-input requires string event without initial value"
                                .into(),
                        );
                    }
                }
                "input" => {
                    if parts.len() != 2
                        || crate::ui_core::parse_value(event.input, parts[1]).is_err()
                    {
                        return Err("input requires a typed initial value".into());
                    }
                    node.value = parts[1].into();
                }
                _ if parts.len() != 1 => return Err("action requires only an event ID".into()),
                _ => {}
            }
            node.text = event.label.clone();
            node.input = format!("{}:{}", event.id, event.input);
        } else if kind == "badge" {
            let (role, label) = data.split_once('\t').unwrap_or(("primary", data));
            node.variant = match role {
                "primary" => "primary",
                "success" => "success",
                "danger" => "danger",
                "warning" => "warning",
                "outline" => "outline",
                _ => return Err("invalid badge role".into()),
            };
            if label.contains('\t') {
                return Err("invalid badge label".into());
            }
            node.text = label.into();
        } else {
            if data.contains('\t') {
                return Err("unexpected tab in text field".into());
            }
            node.text = data.to_owned();
        }
        stack.last_mut().expect("root").children.push(node);
    }
    if stack.len() != 1 || count == 0 {
        return Err("unclosed or empty UI tree".into());
    }
    Ok(stack.pop().expect("root"))
}

pub fn serialize(node: &Node) -> Result<String, String> {
    let mut output = String::new();
    json(node, &mut output);
    if output.len() > 262_144 {
        return Err("UI tree serialization limit exceeded".into());
    }
    Ok(output)
}

pub fn render(source: &str, events: &[Event]) -> Result<String, String> {
    serialize(&parse(source, events)?)
}

/// Validate actual native/web widget payloads before any guest handler runs.
pub fn validate_input(node: &Node, event: &str, input: &str) -> Result<(), String> {
    if node
        .input
        .split_once(':')
        .is_some_and(|(id, _)| id == event)
    {
        let valid = match node.kind {
            "select" => node.options.iter().any(|option| option == input),
            "slider" | "number" => input.parse::<u8>().is_ok_and(|n| n <= 100),
            "button" => input == "true",
            "timed-input" => {
                input.as_bytes().get(..8).is_some_and(|prefix| {
                    prefix.iter().all(u8::is_ascii_digit) && prefix != b"00000000"
                }) && input.len() <= 4096
            }
            "date" | "color" | "time" => picker_valid(node.kind, input),
            _ => true,
        };
        if !valid {
            return Err("input outside UI widget domain".into());
        }
    }
    for child in &node.children {
        validate_input(child, event, input)?;
    }
    Ok(())
}

pub fn date_parts(input: &str) -> Option<(u16, u16, u16)> {
    let [y, m, d]: [&str; 3] = input.split('-').collect::<Vec<_>>().try_into().ok()?;
    if y.len() != 4
        || m.len() != 2
        || d.len() != 2
        || !input.bytes().all(|b| b.is_ascii_digit() || b == b'-')
    {
        return None;
    }
    let y = y.parse::<u16>().ok()?;
    let m = m.parse::<u16>().ok()?;
    let d = d.parse::<u16>().ok()?;
    if !(1601..=9999).contains(&y) {
        return None;
    }
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400)) {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    (d >= 1 && d <= days).then_some((y, m, d))
}
pub fn time_parts(input: &str) -> Option<(u16, u16)> {
    let (h, m) = input.split_once(':')?;
    if h.len() != 2 || m.len() != 2 || !h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let h = h.parse::<u16>().ok()?;
    let m = m.parse::<u16>().ok()?;
    (h < 24 && m < 60).then_some((h, m))
}
fn picker_valid(kind: &str, value: &str) -> bool {
    match kind {
        "date" => date_parts(value).is_some(),
        "time" => time_parts(value).is_some(),
        "color" => crate::ui_theme::Color::parse(value).is_ok(),
        _ => false,
    }
}

#[cfg(test)]
mod widget_tests {
    #[test]
    fn fixed_widgets_reject_paths_and_arguments() {
        for key in [
            "clock", "utc", "file", "motion", "scroll", "vector", "video", "poster", "tone",
        ] {
            assert!(super::parse(&format!("INFINITE-UI 1\nwidget\t{key}"), &[]).is_ok());
        }
        for key in ["", "file\tsecret", "https://example.invalid/", "video.mp4"] {
            assert!(super::parse(&format!("INFINITE-UI 1\nwidget\t{key}"), &[]).is_err());
        }
    }
}
