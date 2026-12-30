use infinite::{check, run, run_ir, run_optimized, stdlib};
use std::collections::BTreeSet;

fn unquote(cell: &str) -> &str {
    cell.strip_prefix('`')
        .and_then(|s| s.strip_suffix('`'))
        .expect("reference code cell")
}

fn verify_example(source: &str, kind: &str) {
    match kind {
        "ok" => {
            check(source).unwrap_or_else(|e| panic!("{source}: {e}"));
            let ast = run(source).unwrap_or_else(|e| panic!("{source}: {e}"));
            assert_eq!(ast, run_ir(source).unwrap(), "{source}");
            assert_eq!(ast, run_optimized(source).unwrap(), "{source}");
        }
        "static-error" => {
            assert!(check(source).is_err(), "unexpected valid source: {source}");
            assert!(run_ir(source).is_err(), "{source}");
            assert!(run_optimized(source).is_err(), "{source}");
        }
        "runtime-error" => {
            check(source).unwrap_or_else(|e| panic!("{source}: {e}"));
            assert!(run(source).is_err(), "{source}");
            assert!(run_ir(source).is_err(), "{source}");
            assert!(run_optimized(source).is_err(), "{source}");
        }
        _ => panic!("unknown example category: {kind}"),
    }
}

#[test]
fn complete_reference_signatures_and_examples() {
    let catalog = stdlib::catalog();
    let expected: BTreeSet<_> = catalog
        .lines()
        .map(|line| line.split_once(" — ").unwrap().0)
        .collect();
    let mut found = BTreeSet::new();
    let reference = include_str!("../docs/lang/REFERENCE.md");
    for row in reference.lines().filter(|line| line.starts_with("| `")) {
        let cells: Vec<_> = row
            .strip_prefix("| ")
            .unwrap()
            .strip_suffix(" |")
            .unwrap()
            .split(" | ")
            .collect();
        assert_eq!(cells.len(), 4, "{row}");
        assert!(found.insert(unquote(cells[0])), "duplicate: {row}");
        verify_example(
            &format!("fn main() {{ print({}); }}", unquote(cells[2])),
            "ok",
        );
        verify_example(
            &format!("fn main() {{ print({}); }}", unquote(cells[3])),
            "static-error",
        );
    }
    assert_eq!(found, expected, "reference must cover the entire catalog");
    assert_eq!(found.len(), stdlib::BUILTINS.len() + 21);
}

#[test]
fn uzbek_guide_and_error_examples() {
    let mut count = 0;
    for doc in [
        include_str!("../docs/lang/GUIDE_UZ.md"),
        include_str!("../docs/lang/ERRORS_UZ.md"),
    ] {
        let mut lines = doc.lines();
        let mut category = None;
        while let Some(line) = lines.next() {
            if let Some(kind) = line
                .strip_prefix("<!-- inf:")
                .and_then(|s| s.strip_suffix(" -->"))
            {
                assert!(category.replace(kind).is_none(), "unused category");
            } else if line == "```inf" {
                let kind = category.take().expect("label every INFINITE example");
                let mut source = String::new();
                loop {
                    let code = lines.next().expect("unclosed example");
                    if code == "```" {
                        break;
                    }
                    source.push_str(code);
                    source.push('\n');
                }
                verify_example(&source, kind);
                count += 1;
            }
        }
        assert!(category.is_none(), "unused category");
    }
    assert!(count >= 80, "tutorial/error example coverage regressed");
}
