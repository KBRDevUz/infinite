//! Bounded declarative UI tree. Guest strings are data, not markup or code.
use crate::ui_core::Event;
use std::fmt::Write;

const MAX_NODES: usize = 128;
const MAX_DEPTH: usize = 8;
const MAX_FIELD: usize = 2048;

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: &'static str,
    pub text: String,
    pub input: String,
    pub children: Vec<Node>,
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
    out.push_str(",\"children\":[");
    for (index, child) in node.children.iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        json(child, out);
    }
    out.push_str("]}");
}

fn layout(kind: &'static str) -> Node {
    Node {
        kind,
        text: String::new(),
        input: String::new(),
        children: Vec::new(),
    }
}

/// Grammar: INFINITE-UI 1, tab-separated leaf data, row/column/grid/card/end.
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
            "column" => Some("column"),
            "grid" => Some("grid"),
            "card" => Some("card"),
            _ => None,
        };
        if let Some(group) = group {
            if !data.is_empty() || stack.len() >= MAX_DEPTH {
                return Err("invalid UI group or nesting limit".into());
            }
            stack.push(layout(group));
            continue;
        }
        if data.len() > MAX_FIELD || data.chars().any(|ch| ch.is_control()) {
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
            "divider" if data.is_empty() => layout("divider"),
            _ => return Err("unknown UI component".into()),
        };
        if kind == "progress" && !data.parse::<u8>().is_ok_and(|n| n <= 100) {
            return Err("progress must be an integer from 0 to 100".into());
        }
        if matches!(kind, "action" | "button") {
            let event = events
                .iter()
                .find(|event| event.id == data)
                .ok_or("unknown UI action")?;
            if kind == "button" && event.input != crate::ast::Type::Bool {
                return Err("UI button requires a boolean event".into());
            }
            node.text = event.label.clone();
            // No guest-provided handler, URL, HTML or script.
            node.input = format!("{}:{}", event.id, event.input);
        } else {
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
