//! Derive a native manifest from checked function signatures, without running guest code.
use crate::{ast::Type, ir::Module, ui_config};
use std::fmt::Write;

/// A portable source can carry the exact same settings as ui/native.conf.
/// Only contiguous, explicitly prefixed header comments are metadata.
pub fn embedded(source: &str) -> Result<Option<String>, String> {
    let mut config = String::new();
    for line in source.trim_start().lines() {
        let Some(field) = line.strip_prefix("// @ui ") else {
            break;
        };
        if config.len() + field.len() + 1 > 32_768 {
            return Err("embedded UI config exceeds 32 KiB".into());
        }
        writeln!(config, "{field}").unwrap();
    }
    if config.is_empty() {
        return Ok(None);
    }
    ui_config::parse(&config)?;
    Ok(Some(config))
}

pub fn infer(module: &Module, initial: Option<&str>) -> Result<String, String> {
    let view = module
        .functions
        .iter()
        .find(|f| f.name == "view")
        .ok_or("expected fn view(state: T) -> string")?;
    let [state] = view.params.as_slice() else {
        return Err("view must take exactly one state argument".into());
    };
    if view.result != Type::String {
        return Err("view must return string".into());
    }
    let default = match state {
        Type::Int | Type::Float => "0",
        Type::Bool => "false",
        Type::String => "Ready",
        _ => return Err("UI state must be int, float, string or bool".into()),
    };
    let value = initial.unwrap_or(default);
    if value.chars().any(char::is_control) {
        return Err("invalid control character in initial state".into());
    }
    let mut out = format!("INFINITE-NATIVE 1\nstate\t{state}\t{value}\nview\tview\n");
    for f in &module.functions {
        if let [first, input] = f.params.as_slice() {
            if first == state
                && f.result == *state
                && !f.name.contains('.')
                && matches!(input, Type::Int | Type::Float | Type::Bool | Type::String)
            {
                let id = &f.name;
                let label = id.replace('_', " ");
                writeln!(out, "event\t{id}\t{id}\t{input}\t{label}").unwrap();
            }
        }
    }
    out.push_str("title\tINFINITE\nwidth\t640\ntheme\tdark\n");
    ui_config::parse(&out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_settings_are_bounded_and_header_only() {
        let header = "// @ui INFINITE-NATIVE 1\r\n// @ui state\tint\t5\r\n// @ui view\tview\r\n// @ui event\tgo\tgo\tbool\tNext\r\n// @ui width\t530\r\n";
        assert!(embedded(header).unwrap().unwrap().ends_with("width\t530\n"));
        assert!(embedded(&format!("fn main() {{}}\n{header}"))
            .unwrap()
            .is_none());
        assert!(embedded("// @ui wrong").is_err());
    }
    #[test]
    fn keeps_typed_handlers_and_rejects_injected_settings() {
        let module = crate::ir::compile("fn view(x:int)->string{return \"INFINITE-UI 1\\nbutton\\tadd_one\";} fn add_one(x:int,b:bool)->int{return x+1;} fn main(){}").unwrap();
        let text = infer(&module, Some("7")).unwrap();
        assert!(text.contains("event\tadd_one\tadd_one\tbool\tadd one"));
        assert!(infer(&module, Some("7\ntheme\tlight")).is_err());
    }
}
