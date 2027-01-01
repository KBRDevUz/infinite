//! Conservative, verified stack-IR optimization. No evaluation of calls,
//! no reassociation, no speculation of trapping primitive operations.
use crate::{
    ast::Result,
    ir::{Instruction, Kind, Module},
    primitives::{binary, negate},
    value::Value,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptimizationStats {
    pub instructions_before: usize,
    pub instructions_after: usize,
    pub constants_folded: usize,
    pub branches_simplified: usize,
    pub unreachable_removed: usize,
    pub unused_literals_removed: usize,
    pub fallthrough_jumps_removed: usize,
}

fn primitive(value: &Value) -> bool {
    matches!(
        value,
        Value::Int(_) | Value::Float(_) | Value::Bool(_) | Value::Unit
    )
}

fn push_value(inst: &Instruction) -> Option<Value> {
    match &inst.kind {
        Kind::Push(v) if primitive(v) => Some(v.clone()),
        _ => None,
    }
}

fn reachable(code: &[Instruction]) -> Vec<bool> {
    let mut seen = vec![false; code.len()];
    let mut work = vec![0];
    while let Some(pc) = work.pop() {
        if seen[pc] {
            continue;
        }
        seen[pc] = true;
        match code[pc].kind {
            Kind::Jump(target) => work.push(target),
            Kind::BranchFalse(target) | Kind::BeginCatch(target, _) => {
                work.push(target);
                work.push(pc + 1);
            }
            Kind::Return(_) | Kind::Unreachable | Kind::Throw => {}
            _ => work.push(pc + 1),
        }
    }
    seen
}

fn rewrite_targets(code: &mut [Instruction], map: &[usize]) {
    for inst in code {
        match &mut inst.kind {
            Kind::Jump(target) | Kind::BranchFalse(target) | Kind::BeginCatch(target, _) => {
                *target = map[*target]
            }
            _ => {}
        }
    }
}

fn trim_unreachable(code: &mut Vec<Instruction>, stats: &mut OptimizationStats) {
    let seen = reachable(code);
    let mut map = vec![0; code.len()];
    let mut next = Vec::new();
    for (pc, inst) in code.drain(..).enumerate() {
        if seen[pc] {
            map[pc] = next.len();
            next.push(inst);
        } else {
            stats.unreachable_removed += 1;
        }
    }
    rewrite_targets(&mut next, &map);
    *code = next;
}

fn fold_blocks(code: &mut Vec<Instruction>, stats: &mut OptimizationStats) {
    let mut leader = vec![false; code.len()];
    leader[0] = true;
    for (pc, inst) in code.iter().enumerate() {
        match inst.kind {
            Kind::Jump(target) | Kind::BranchFalse(target) | Kind::BeginCatch(target, _) => {
                leader[target] = true;
                if pc + 1 < code.len() {
                    leader[pc + 1] = true;
                }
            }
            Kind::Return(_) | Kind::Unreachable | Kind::Throw | Kind::EndCatch
                if pc + 1 < code.len() =>
            {
                leader[pc + 1] = true;
            }
            _ => {}
        }
    }
    let mut map = vec![0; code.len()];
    let mut next = Vec::<Instruction>::new();
    let mut floor = 0;
    for (pc, mut inst) in code.drain(..).enumerate() {
        if leader[pc] {
            map[pc] = next.len();
            floor = next.len();
        }
        let available = next.len() - floor;
        // Propagate an immediately stored primitive without deleting the store:
        // the local remains initialized and no ownership/move semantics change.
        if available >= 2 {
            if let (Kind::Load(slot), Kind::Store(stored)) =
                (&inst.kind, &next[next.len() - 1].kind)
            {
                if slot == stored {
                    if let Some(value) = push_value(&next[next.len() - 2]) {
                        inst.kind = Kind::Push(value);
                        stats.constants_folded += 1;
                    }
                }
            }
        }
        let last = if available > 0 {
            next.last().and_then(push_value)
        } else {
            None
        };
        let folded = match (&inst.kind, last.as_ref()) {
            (Kind::Neg(_), Some(v)) => negate(inst.span, v.clone()).ok(),
            (Kind::Not, Some(Value::Bool(v))) => Some(Value::Bool(!v)),
            (Kind::Binary(op, _, _), Some(right)) if available >= 2 => {
                push_value(&next[next.len() - 2])
                    .and_then(|left| binary(inst.span, *op, left, right.clone()).ok())
            }
            _ => None,
        };
        if let Some(value) = folded {
            let consumed = if matches!(inst.kind, Kind::Binary(..)) {
                2
            } else {
                1
            };
            next.truncate(next.len() - consumed);
            inst.kind = Kind::Push(value);
            stats.constants_folded += 1;
        } else {
            match (&inst.kind, last) {
                (Kind::BranchFalse(target), Some(Value::Bool(condition))) => {
                    next.pop();
                    inst.kind = Kind::Jump(if condition { pc + 1 } else { *target });
                    stats.branches_simplified += 1;
                }
                (Kind::Drop(_), Some(_)) => {
                    next.pop();
                    stats.unused_literals_removed += 1;
                    continue;
                }
                _ => {}
            }
        }
        next.push(inst);
    }
    rewrite_targets(&mut next, &map);
    *code = next;
}

fn remove_fallthrough_jumps(code: &mut Vec<Instruction>, stats: &mut OptimizationStats) {
    let mut map = vec![0; code.len()];
    let mut next = Vec::new();
    for (pc, inst) in code.drain(..).enumerate() {
        // A removed jump redirects any incoming edge to its immediate successor.
        map[pc] = next.len();
        if matches!(inst.kind,Kind::Jump(target) if target==pc+1) {
            stats.fallthrough_jumps_removed += 1;
        } else {
            next.push(inst);
        }
    }
    rewrite_targets(&mut next, &map);
    *code = next;
}

/// Validate before and after each pass. Successful primitive literal operations
/// can be folded, but trapping operations retain their original instructions
/// and spans. Step-budget timing may differ between optimized and raw IR.
pub fn optimize(module: &Module) -> Result<(Module, OptimizationStats)> {
    module.verify()?;
    let mut result = module.clone();
    let mut stats = OptimizationStats {
        instructions_before: result.functions.iter().map(|f| f.code.len()).sum(),
        ..OptimizationStats::default()
    };
    for function in &mut result.functions {
        trim_unreachable(&mut function.code, &mut stats);
    }
    result.verify()?;
    // Every transforming pass strictly reduces instruction count.
    for _ in 0..16 {
        let before: usize = result.functions.iter().map(|f| f.code.len()).sum();
        for function in &mut result.functions {
            fold_blocks(&mut function.code, &mut stats);
            trim_unreachable(&mut function.code, &mut stats);
            remove_fallthrough_jumps(&mut function.code, &mut stats);
        }
        result.verify()?;
        let after: usize = result.functions.iter().map(|f| f.code.len()).sum();
        if after == before {
            break;
        }
    }
    stats.instructions_after = result.functions.iter().map(|f| f.code.len()).sum();
    Ok((result, stats))
}

#[cfg(test)]
mod local_tests {
    #[test]
    fn adjacent_primitive_load_preserves_output() {
        let source = "fn main() { let x: int = 3; print(x + 4); }";
        let module = crate::ir::compile(source).unwrap();
        let (optimized, stats) = super::optimize(&module).unwrap();
        assert!(stats.constants_folded > 0);
        assert_eq!(
            crate::vm::execute(&optimized).unwrap(),
            crate::run(source).unwrap()
        );
    }
}

/// Strip unreachable functions only at an executable boundary. Embedding
/// APIs still support later selection of arbitrary exported functions.
pub fn for_app(mut module: Module, config: Option<&crate::ui_config::Config>) -> Result<Module> {
    let mut pending = vec!["main".to_string()];
    if let Some(cfg) = config {
        pending.push(cfg.view.clone());
        pending.extend(cfg.events.iter().map(|e| e.handler.clone()));
    }
    let mut keep = std::collections::HashSet::new();
    while let Some(name) = pending.pop() {
        if !keep.insert(name.clone()) {
            continue;
        }
        if let Some(fun) = module.functions.iter().find(|f| f.name == name) {
            for ins in &fun.code {
                if let Kind::Call(callee, _, _) = &ins.kind {
                    pending.push(callee.clone());
                }
            }
        }
    }
    module.functions.retain(|f| keep.contains(&f.name));
    module.verify()?;
    Ok(module)
}
