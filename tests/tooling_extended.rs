use std::{
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn inspect_reports_actual_optimizer_statistics() {
    let output = Command::new(env!("CARGO_BIN_EXE_inf"))
        .args(["inspect", "examples/advanced.infy"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("IR instructions:"));
    assert!(text.contains("Optimized instructions:"));
    assert!(text.contains("Constants folded:"));
}

#[test]
fn native_verification_runs_all_four_modes() {
    let output = Command::new(env!("CARGO_BIN_EXE_inf"))
        .args(["verify", "examples/native_full.infy", "--native"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("Verified AST, IR, optimized IR, native"));
    assert!(text.contains("SHA-256:"));
}

#[test]
fn terminal_remains_open_after_child_error_and_handles_pwd() {
    let mut command = Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("shell")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    command
        .stdin
        .take()
        .unwrap()
        .write_all(b"bad-command\npwd\nversion\nexit\n")
        .unwrap();
    let output = command.wait_with_output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("inf 0."));
    assert!(String::from_utf8_lossy(&output.stderr).contains("shell remains open"));
}

#[test]
fn supervised_run_has_the_same_result_as_direct_execution() {
    let direct = Command::new(env!("CARGO_BIN_EXE_inf"))
        .args(["run-opt", "examples/hello.infy"])
        .output()
        .unwrap();
    let supervised = Command::new(env!("CARGO_BIN_EXE_inf"))
        .args(["supervise", "examples/hello.infy"])
        .output()
        .unwrap();
    assert!(direct.status.success() && supervised.status.success());
    assert_eq!(direct.stdout, supervised.stdout);
}
