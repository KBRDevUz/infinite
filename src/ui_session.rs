//! VM-backed browser adapter; the typed transactional model is shared with Rust AOT.
pub use crate::ui_core::{parse_type, parse_value, Event, Session};
use crate::{ast::Type, backend::Backend, value::Value};
use std::collections::HashSet;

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
        let mut exports = HashSet::from([view]);
        exports.extend(events.iter().map(|event| event.handler.as_str()));
        let backend = Backend::compile(source, &exports.into_iter().collect::<Vec<_>>())
            .map_err(|e| e.to_string())?;
        Self::from_backend(backend, state, view, events, tree)
    }

    pub fn from_backend(
        backend: Backend,
        state: Value,
        view: &str,
        events: Vec<Event>,
        tree: bool,
    ) -> Result<Self, String> {
        validate_signatures(&backend, &state, view, &events)?;
        Self::with_invoker(state, view, events, tree, move |name, args| {
            backend
                .invoke(name, args)
                .map(|result| result.value)
                .map_err(|e| e.to_string())
        })
    }

    /// Accessible browser-native controls. Guest state is fetched separately
    /// as text after bearer authorization. Labels are escaped.
    pub fn page(&self) -> String {
        let mut page = String::from(
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>INFINITE UI</title><link rel=\"stylesheet\" href=\"/app.css\"><script src=\"/app.js\" defer></script></head><body><main><h1>INFINITE UI</h1><section><label for=\"token\">Local access token</label><div class=\"row\"><input id=\"token\" type=\"password\" autocomplete=\"off\" spellcheck=\"false\"><button type=\"button\" id=\"connect\">Connect</button></div></section><section><h2>Application state</h2><div id=\"state\" aria-live=\"polite\"></div></section><section id=\"events\" aria-label=\"Application actions\">",
        );
        use std::fmt::Write;
        for event in self.events().iter().filter(|_| self.model().is_none()) {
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

pub fn validate_signatures(
    backend: &Backend,
    state: &Value,
    view: &str,
    events: &[Event],
) -> Result<(), String> {
    if backend.signature(view) != Some((&[state.ty()][..], Type::String)) {
        return Err("UI view must take state and return string".into());
    }
    for event in events {
        if backend.signature(&event.handler) != Some((&[state.ty(), event.input][..], state.ty())) {
            return Err("UI handler must take state and typed input and return state".into());
        }
    }
    Ok(())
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
