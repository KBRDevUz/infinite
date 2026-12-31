//! Typed, transactional reactive UI state for trusted local applications.
//! Rendering uses text, never guest-controlled HTML or JavaScript execution.
use crate::{ast::Type, backend::Backend, value::Value};
use std::collections::HashSet;

const MAX_TEXT: usize = 65_536;
const MAX_INPUT: usize = 4096;

#[derive(Clone, Debug)]
pub struct Event {
    pub id: String,
    pub handler: String,
    pub input: Type,
    pub label: String,
}

pub struct Session {
    backend: Backend,
    state: Value,
    events: Vec<Event>,
    view: String,
    text: String,
    tree: bool,
    model: Option<crate::ui_layout::Node>,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn supported(ty: Type) -> bool {
    matches!(ty, Type::Int | Type::Float | Type::Bool | Type::String)
}

/// Decode an explicitly declared primitive at the event boundary. No source
/// evaluation, automatic numeric coercion, or request-selected export names.
pub fn parse_value(ty: Type, input: &str) -> Result<Value, String> {
    if input.len() > MAX_INPUT {
        return Err("UI input limit exceeded".into());
    }
    match ty {
        Type::Int => input
            .parse::<i64>()
            .map(Value::Int)
            .map_err(|_| "invalid integer UI input".into()),
        Type::Float => input
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map(Value::Float)
            .ok_or_else(|| "invalid finite float UI input".into()),
        Type::Bool => match input {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            _ => Err("invalid boolean UI input".into()),
        },
        Type::String => Ok(Value::String(input.into())),
        _ => Err("unsupported UI primitive type".into()),
    }
}

pub fn parse_type(name: &str) -> Result<Type, String> {
    match name {
        "int" => Ok(Type::Int),
        "float" => Ok(Type::Float),
        "bool" => Ok(Type::Bool),
        "string" => Ok(Type::String),
        _ => Err("UI type must be int, float, bool or string".into()),
    }
}

fn bounded_state(value: &Value) -> bool {
    match value {
        Value::String(value) => value.len() <= MAX_TEXT,
        Value::Float(value) => value.is_finite(),
        Value::Int(_) | Value::Bool(_) => true,
        _ => false,
    }
}

fn render(backend: &Backend, view: &str, state: &Value) -> Result<String, String> {
    let result = backend
        .invoke(view, vec![state.clone()])
        .map_err(|e| e.to_string())?;
    match result.value {
        Value::String(value) if value.len() <= MAX_TEXT => Ok(value.to_string()),
        _ => Err("UI view must return bounded text".into()),
    }
}

impl Session {
    pub fn new(source: &str, state: Value, view: &str, events: Vec<Event>) -> Result<Self, String> {
        Self::with_layout(source, state, view, events, false)
    }

    pub fn with_layout(
        source: &str,
        state: Value,
        view: &str,
        events: Vec<Event>,
        tree: bool,
    ) -> Result<Self, String> {
        if !bounded_state(&state) || !valid_id(view) || !(1..=32).contains(&events.len()) {
            return Err("invalid UI state, view, or event count".into());
        }
        let mut ids = HashSet::new();
        let mut exports = HashSet::from([view]);
        for event in &events {
            if !valid_id(&event.id)
                || !valid_id(&event.handler)
                || event.label.is_empty()
                || event.label.len() > 128
                || event.label.chars().any(char::is_control)
                || !supported(event.input)
                || !ids.insert(event.id.as_str())
                || event.handler == view
            {
                return Err("invalid or duplicate UI event definition".into());
            }
            exports.insert(event.handler.as_str());
        }
        let exports: Vec<_> = exports.into_iter().collect();
        let backend = Backend::compile(source, &exports).map_err(|e| e.to_string())?;
        if backend.signature(view) != Some((&[state.ty()][..], Type::String)) {
            return Err("UI view must take state and return string".into());
        }
        for event in &events {
            if backend.signature(&event.handler)
                != Some((&[state.ty(), event.input][..], state.ty()))
            {
                return Err("UI handler must take state and typed input and return state".into());
            }
        }
        let text = render(&backend, view, &state)?;
        let model = if tree {
            Some(crate::ui_layout::parse(&text, &events)?)
        } else {
            None
        };
        let text = match &model {
            Some(node) => crate::ui_layout::serialize(node)?,
            None => text,
        };
        Ok(Self {
            backend,
            state,
            events,
            view: view.into(),
            text,
            tree,
            model,
        })
    }

    pub fn model(&self) -> Option<&crate::ui_layout::Node> {
        self.model.as_ref()
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn content_type(&self) -> &'static str {
        if self.tree {
            "application/json; charset=utf-8"
        } else {
            "text/plain; charset=utf-8"
        }
    }

    pub fn state(&self) -> &Value {
        &self.state
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Commit only after the handler AND the view succeed; failure preserves
    /// the old value and old visible state. Each invocation uses VM quotas.
    pub fn dispatch(&mut self, event: &str, input: &str) -> Result<&str, String> {
        let event = self
            .events
            .iter()
            .find(|definition| definition.id == event)
            .ok_or("unknown UI event")?;
        let value = parse_value(event.input, input)?;
        let next = self
            .backend
            .invoke(&event.handler, vec![self.state.clone(), value])
            .map_err(|e| e.to_string())?
            .value;
        if next.ty() != self.state.ty() || !bounded_state(&next) {
            return Err("UI handler returned invalid state".into());
        }
        let text = render(&self.backend, &self.view, &next)?;
        let model = if self.tree {
            Some(crate::ui_layout::parse(&text, &self.events)?)
        } else {
            None
        };
        let text = match &model {
            Some(node) => crate::ui_layout::serialize(node)?,
            None => text,
        };
        self.state = next;
        self.text = text;
        self.model = model;
        Ok(&self.text)
    }

    /// Accessible browser-native controls. Guest state is fetched separately
    /// as text after bearer authorization. Labels are escaped.
    pub fn page(&self) -> String {
        let mut page = String::from(
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>INFINITE UI</title><link rel=\"stylesheet\" href=\"/app.css\"><script src=\"/app.js\" defer></script></head><body><main><h1>INFINITE UI</h1><section><label for=\"token\">Local access token</label><div class=\"row\"><input id=\"token\" type=\"password\" autocomplete=\"off\" spellcheck=\"false\"><button type=\"button\" id=\"connect\">Connect</button></div></section><section><h2>Application state</h2><div id=\"state\" aria-live=\"polite\"></div></section><section id=\"events\" aria-label=\"Application actions\">",
        );
        use std::fmt::Write;
        for event in self.events.iter().filter(|_| !self.tree) {
            let label = escape(&event.label);
            let id = &event.id;
            let kind = match event.input {
                Type::Bool => "<select aria-label=\"Boolean value\"><option value=\"true\">True</option><option value=\"false\">False</option></select>".to_owned(),
                Type::Int => "<input type=\"text\" inputmode=\"numeric\" aria-label=\"Integer value\" required>".into(),
                Type::Float => "<input type=\"text\" inputmode=\"decimal\" aria-label=\"Number value\" required>".into(),
                _ => "<input type=\"text\" aria-label=\"Text value\" maxlength=\"4096\">".into(),
            };
            write!(
                page,
                "<form data-event=\"{id}\"><label>{label}{kind}</label><button type=\"submit\">Apply</button></form>"
            )
            .expect("writing a string");
        }
        page.push_str("</section><p id=\"status\" role=\"status\"></p></main></body></html>");
        page
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub const CSS: &str = concat!(
    include_str!("../uilibs/infinite.css"),
    "\n",
    include_str!("../assets/ui/app.css")
);
pub const JS: &str = include_str!("../assets/ui/app.js");
