//! Source-line and instruction-level debugger for the checked raw IR VM.
use crate::{ast::Diagnostic, ir, vm, web};
use std::{
    collections::BTreeSet,
    io::{BufRead, Write},
};

#[derive(Clone, Copy)]
enum Mode {
    Step,
    Next,
    Instruction,
    Continue,
}

fn quote(text: &str) -> String {
    web::json_quote(text).unwrap_or_else(|_| "\"<display limit exceeded>\"".into())
}

fn snapshot(view: &vm::DebugView<'_>) -> String {
    let mut frames = Vec::new();
    for frame in &view.frames {
        let mut locals = Vec::new();
        for (slot, (name, value)) in frame.names.iter().zip(frame.locals).enumerate() {
            let (ty, value) = value.as_ref().map_or_else(
                || {
                    (
                        "unavailable".to_owned(),
                        "<uninitialized or moved>".to_owned(),
                    )
                },
                |value| {
                    (
                        value.ty().to_string(),
                        value.render(256).unwrap_or_else(|_| "<large value>".into()),
                    )
                },
            );
            locals.push(format!(
                "{{\"slot\":{slot},\"name\":{},\"type\":{},\"value\":{}}}",
                quote(name),
                quote(&ty),
                quote(&value)
            ));
            if locals.len() == 128 {
                break;
            }
        }
        frames.push(format!(
            "{{\"function\":{},\"line\":{},\"column\":{},\"locals\":[{}]}}",
            quote(frame.function),
            frame.span.line,
            frame.span.column,
            locals.join(",")
        ));
    }
    format!(
        "{{\"event\":\"stopped\",\"line\":{},\"column\":{},\"pc\":{},\"frames\":[{}]}}",
        view.span.line,
        view.span.column,
        view.pc,
        frames.join(",")
    )
}

/// The machine protocol uses newline-delimited JSON events and plain
/// line commands. Human mode provides readable stops and local inspection.
pub fn session(
    source: &str,
    input: &mut impl BufRead,
    output: &mut impl Write,
    machine: bool,
) -> Result<(), String> {
    let module = ir::compile(source).map_err(|e| e.to_string())?;
    let mut breaks = BTreeSet::new();
    let mut mode = Mode::Step;
    let mut last: Option<(String, usize, usize)> = None;
    let mut stop_depth = 0;
    let mut stopped = false;
    let result = vm::debug(&module, &mut |view| {
        let depth = view.frames.len();
        let function = view.frames[0].function;
        let location = (function.to_owned(), view.span.line, depth);
        let changed = last.as_ref() != Some(&location);
        let hit = changed && breaks.contains(&view.span.line);
        let pause = hit
            || match mode {
                Mode::Step => changed,
                Mode::Next => changed && depth <= stop_depth,
                Mode::Instruction => true,
                Mode::Continue => false,
            };
        last = Some(location);
        if !pause {
            return Ok(());
        }
        if machine {
            writeln!(output, "{}", snapshot(&view))
                .map_err(|e| Diagnostic::new(view.span, e.to_string()))?;
        } else {
            writeln!(
                output,
                "Stopped {function}:{}:{} (instruction {}, depth {depth})",
                view.span.line, view.span.column, view.pc
            )
            .map_err(|e| Diagnostic::new(view.span, e.to_string()))?;
        }
        loop {
            if !machine {
                write!(output, "debug> ").map_err(|e| Diagnostic::new(view.span, e.to_string()))?;
            }
            output
                .flush()
                .map_err(|e| Diagnostic::new(view.span, e.to_string()))?;
            let mut command = String::new();
            if input
                .read_line(&mut command)
                .map_err(|e| Diagnostic::new(view.span, e.to_string()))?
                == 0
            {
                stopped = true;
                return Err(Diagnostic::new(view.span, "debug session ended"));
            }
            let parts: Vec<_> = command.split_whitespace().collect();
            match parts.as_slice() {
                ["step"] | ["s"] => {
                    mode = Mode::Step;
                    break;
                }
                ["next"] | ["n"] => {
                    mode = Mode::Next;
                    stop_depth = depth;
                    break;
                }
                ["stepi"] => {
                    mode = Mode::Instruction;
                    break;
                }
                ["continue"] | ["c"] => {
                    mode = Mode::Continue;
                    break;
                }
                ["quit"] | ["q"] => {
                    stopped = true;
                    return Err(Diagnostic::new(view.span, "debug session ended"));
                }
                ["clear-all"] => {
                    breaks.clear();
                }
                ["break", line] | ["clear", line] => {
                    if let Ok(line) = line.parse::<usize>() {
                        if line > 0 && parts[0] == "break" {
                            breaks.insert(line);
                        } else {
                            breaks.remove(&line);
                        }
                    }
                }
                ["locals"] => {
                    let frame = &view.frames[0];
                    for (slot, (name, value)) in frame.names.iter().zip(frame.locals).enumerate() {
                        let rendered = value.as_ref().map_or_else(
                            || "<uninitialized or moved>".to_owned(),
                            |value| value.render(256).unwrap_or_else(|_| "<large value>".into()),
                        );
                        writeln!(output, "{name} [slot {slot}] = {rendered}")
                            .map_err(|e| Diagnostic::new(view.span, e.to_string()))?;
                    }
                }
                ["stack"] => {
                    for frame in &view.frames {
                        writeln!(
                            output,
                            "{} @ {}:{}",
                            frame.function, frame.span.line, frame.span.column
                        )
                        .map_err(|e| Diagnostic::new(view.span, e.to_string()))?;
                    }
                }
                _ if !machine => {
                    writeln!(output, "Commands: break N, clear N, clear-all, step, next, stepi, continue, locals, stack, quit")
                        .map_err(|e| Diagnostic::new(view.span, e.to_string()))?;
                }
                _ => {}
            }
        }
        Ok(())
    });
    match result {
        Ok(program_output) => {
            if machine {
                let mut chunk = String::new();
                for ch in program_output.chars() {
                    chunk.push(ch);
                    if chunk.len() >= 8192 {
                        writeln!(output, r#"{{"event":"output","text":{}}}"#, quote(&chunk))
                            .map_err(|e| e.to_string())?;
                        chunk.clear();
                    }
                }
                if !chunk.is_empty() {
                    writeln!(output, r#"{{"event":"output","text":{}}}"#, quote(&chunk))
                        .map_err(|e| e.to_string())?;
                }
            } else {
                write!(output, "{program_output}").map_err(|e| e.to_string())?;
            }
        }
        Err(_) if stopped => {}
        Err(error) => return Err(error.to_string()),
    }
    if machine {
        writeln!(output, "{{\"event\":\"terminated\"}}").map_err(|e| e.to_string())?;
    }
    output.flush().map_err(|e| e.to_string())?;
    Ok(())
}
