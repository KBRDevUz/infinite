//! Typed, transactional reactive UI state for trusted local applications.
//! Rendering uses text, never guest-controlled HTML or JavaScript execution.
use crate::{ast::Type, value::Value};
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

type Invoke = dyn Fn(&str, Vec<Value>) -> Result<Value, String>;

pub struct Session {
    invoke: Box<Invoke>,
    state: Value,
    events: Vec<Event>,
    view: String,
    text: String,
    raw_view: Option<String>,
    tree: bool,
    model: Option<crate::ui_layout::Node>,
    revision: u64,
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

fn render(invoke: &Invoke, view: &str, state: &Value) -> Result<String, String> {
    match invoke(view, vec![state.clone()])? {
        Value::String(value) if value.len() <= MAX_TEXT => Ok(value.to_string()),
        _ => Err("UI view must return bounded text".into()),
    }
}

impl Session {
    /// The caller supplies a checked, allowlisted function implementation.
    pub fn with_invoker(
        state: Value,
        view: &str,
        events: Vec<Event>,
        tree: bool,
        invoke: impl Fn(&str, Vec<Value>) -> Result<Value, String> + 'static,
    ) -> Result<Self, String> {
        // Routed trees can register several pages; each visible form keeps its
        // own stricter widget limit. Legacy flat sessions remain at 64.
        let max_events = if tree { 256 } else { 64 };
        if !bounded_state(&state) || !valid_id(view) || !(1..=max_events).contains(&events.len()) {
            return Err("invalid UI state, view, or event count".into());
        }
        let mut ids = HashSet::new();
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
        }
        let text = render(&invoke, view, &state)?;
        let model = if tree {
            Some(crate::ui_layout::parse(&text, &events)?)
        } else {
            None
        };
        let raw_view = tree.then(|| text.clone());
        let text = match &model {
            Some(node) => crate::ui_layout::serialize(node)?,
            None => text,
        };
        Ok(Self {
            invoke: Box::new(invoke),
            state,
            events,
            view: view.into(),
            text,
            raw_view,
            tree,
            model,
            revision: 0,
        })
    }

    pub fn revision(&self) -> u64 {
        self.revision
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
        if let Some(model) = &self.model {
            crate::ui_layout::validate_input(model, &event.id, input)?;
        }
        let value = parse_value(event.input, input)?;
        let next = (self.invoke)(&event.handler, vec![self.state.clone(), value])?;
        if next.ty() != self.state.ty() || !bounded_state(&next) {
            return Err("UI handler returned invalid state".into());
        }
        // Views are deterministic guest functions. A no-op event must not
        // rebuild or revalidate an otherwise identical model.
        if next == self.state {
            return Ok(&self.text);
        }
        let text = render(&*self.invoke, &self.view, &next)?;
        // Internal state can change without changing any visible widget.
        // Reuse the last validated view and skip parsing and serialization.
        if self.raw_view.as_deref() == Some(text.as_str()) {
            self.state = next;
            return Ok(&self.text);
        }
        let model = if self.tree {
            Some(crate::ui_layout::parse(&text, &self.events)?)
        } else {
            None
        };
        let raw_view = self.tree.then(|| text.clone());
        let text = match &model {
            Some(node) => crate::ui_layout::serialize(node)?,
            None => text,
        };
        self.raw_view = raw_view;
        self.state = next;
        if self.text != text {
            self.revision = self.revision.saturating_add(1);
            self.text = text;
            self.model = model;
        }
        Ok(&self.text)
    }
}
