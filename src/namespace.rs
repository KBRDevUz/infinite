use crate::ast::{Expr, ExprKind, Stmt, StmtKind};
use crate::stdlib;
use std::collections::BTreeMap;
type PResult<T> = std::result::Result<T, String>;

fn valid_name(s: &str) -> bool {
    let mut chars = s.bytes();
    let first = chars.next();
    s.len() <= 64
        && first.is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
fn shift_expr(
    expr: &mut Expr,
    offset: usize,
    prefix: &str,
    aliases: &BTreeMap<String, String>,
) -> PResult<()> {
    expr.span.line += offset;
    match &mut expr.kind {
        ExprKind::Call(name, args) | ExprKind::GenericCall(name, _, args) => {
            for arg in args {
                shift_expr(arg, offset, prefix, aliases)?;
            }
            if let Some((alias, fun)) = name.split_once('.') {
                if stdlib::resolve(name).is_none() && crate::ast::ArrayOp::lookup(name).is_none() {
                    if !aliases.contains_key(alias) || !valid_name(fun) {
                        return Err(format!("unresolved dependency call '{name}'"));
                    }
                    *name = format!("{prefix}{name}");
                }
            } else {
                *name = format!("{prefix}{name}");
            }
        }
        ExprKind::Neg(x) | ExprKind::Not(x) | ExprKind::Member(x, _) => {
            shift_expr(x, offset, prefix, aliases)?
        }
        ExprKind::IndexSet(a, b, c) => {
            shift_expr(a, offset, prefix, aliases)?;
            shift_expr(b, offset, prefix, aliases)?;
            shift_expr(c, offset, prefix, aliases)?;
        }
        ExprKind::Binary(a, _, b)
        | ExprKind::Index(a, b)
        | ExprKind::Recover(a, _, b)
        | ExprKind::MemberSet(a, _, b) => {
            shift_expr(a, offset, prefix, aliases)?;
            shift_expr(b, offset, prefix, aliases)?;
        }
        ExprKind::List(xs) | ExprKind::RecordNew(_, xs) => {
            for x in xs {
                shift_expr(x, offset, prefix, aliases)?;
            }
        }
        _ => {}
    }
    Ok(())
}
pub(crate) fn shift_block(
    body: &mut [Stmt],
    offset: usize,
    prefix: &str,
    aliases: &BTreeMap<String, String>,
) -> PResult<()> {
    for stmt in body {
        stmt.span.line += offset;
        match &mut stmt.kind {
            StmtKind::Let(_, _, _, x)
            | StmtKind::Assign(_, x)
            | StmtKind::Print(x)
            | StmtKind::Throw(x)
            | StmtKind::Expr(x) => shift_expr(x, offset, prefix, aliases)?,
            StmtKind::Return(Some(x)) => shift_expr(x, offset, prefix, aliases)?,
            StmtKind::Return(None) => {}
            StmtKind::If(x, a, b) => {
                shift_expr(x, offset, prefix, aliases)?;
                shift_block(a, offset, prefix, aliases)?;
                shift_block(b, offset, prefix, aliases)?;
            }
            StmtKind::While(x, b) => {
                shift_expr(x, offset, prefix, aliases)?;
                shift_block(b, offset, prefix, aliases)?;
            }
        }
    }
    Ok(())
}
