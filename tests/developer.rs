use infinite::{backend::Backend, check, run, run_ir, run_optimized, value::Value};

#[test]
fn recovery_is_typed_and_continues_in_all_engines() {
    let source = "fn main(){print(try.int.div(9,0,42));print(try.math.sqrt(-1.0,2.5));print(try.int.div(12,3,99));print(7);}";
    for actual in [run(source), run_ir(source), run_optimized(source)] {
        assert_eq!(actual.unwrap(), "42\n2.5\n4\n7\n");
    }
    assert!(check("fn main(){print(try.int.div(1,0,false));}").is_err());
    assert!(run("fn main(){print(try.int.div(1/0,1,42));}").is_err());
}

#[test]
fn parallel_exports_preserve_order_and_independent_errors() {
    let b = Backend::compile("fn main(){} fn work(x:int)->int{return 10/x;}", &["work"]).unwrap();
    let results = b
        .invoke_parallel(
            "work",
            vec![
                vec![Value::Int(2)],
                vec![Value::Int(0)],
                vec![Value::Int(5)],
            ],
            2,
        )
        .unwrap();
    assert_eq!(results[0].as_ref().unwrap().value, Value::Int(5));
    assert!(results[1].is_err());
    assert_eq!(results[2].as_ref().unwrap().value, Value::Int(2));
    assert!(b.invoke_parallel("work", vec![], 9).is_err());
}

#[test]
fn parallel_matrix_matches_sequential() {
    let source = "fn main(){let a=matrix.new(2,2,[1.0,2.0,3.0,4.0]);print(parallel.matrix_mul(a,a,2)==matrix.mul(a,a));}";
    for actual in [run(source), run_ir(source), run_optimized(source)] {
        assert_eq!(actual.unwrap(), "true\n");
    }
    assert!(
        run("fn main(){parallel.matrix_mul(matrix.identity(2),matrix.identity(2),0);}").is_err()
    );
}

#[test]
fn debugger_breakpoint_and_actual_slot_values() {
    let source = "fn main(){\n let mut x=5;\n x=x+2;\n print(x);\n}";
    let mut input = std::io::Cursor::new(b"break 4\ncontinue\nlocals\nstack\ncontinue\n");
    let mut output = Vec::new();
    infinite::debugger::session(source, &mut input, &mut output, false).unwrap();
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains("Stopped main:4:"));
    assert!(output.contains("x [slot 0] = 7"));
    assert!(output.ends_with("7\n"));
}

#[test]
fn debugger_machine_events_and_exit() {
    let mut input = std::io::Cursor::new(b"continue\n");
    let mut output = Vec::new();
    infinite::debugger::session("fn main(){print(42);}", &mut input, &mut output, true).unwrap();
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains("\"event\":\"stopped\""));
    assert!(output.contains("\"event\":\"output\",\"text\":\"42\\n\""));
    assert!(output.contains("\"event\":\"terminated\""));
}

#[test]
fn mutable_index_assignment_preserves_value_semantics() {
    let source =
        "fn main(){let mut a=array.new::<int>(1,2,3);let b=a;a[1]=a[0]+9;print(a[1]);print(b[1]);}";
    for actual in [run(source), run_ir(source), run_optimized(source)] {
        assert_eq!(actual.unwrap(), "10\n2\n");
    }
    assert!(check("fn main(){let a=array.new::<int>(1);a[0]=2;}").is_err());
    assert!(check("fn main(){let mut a=array.new::<int>(1);a[0]=false;}").is_err());
    assert!(run_ir("fn main(){let a=array.new::<int>(1);print(a[2]);}").is_err());
}

#[test]
fn file_capability_is_read_only_and_confined() {
    let root = std::env::temp_dir().join(format!("inf-host-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("text.txt"), "hello").unwrap();
    std::fs::write(root.join("binary.dat"), [0, 255, 16]).unwrap();
    let files = infinite::host::Files::new(&root).unwrap();
    assert_eq!(
        files
            .read(std::path::Path::new("text.txt"), "text")
            .unwrap(),
        "hello"
    );
    assert_eq!(
        files
            .read(std::path::Path::new("binary.dat"), "hex")
            .unwrap(),
        "00ff10"
    );
    assert_eq!(
        files.read(std::path::Path::new("."), "list").unwrap(),
        r#"["binary.dat","text.txt"]"#
    );
    assert!(files.read(std::path::Path::new("../bad"), "text").is_err());
    assert!(files.read(&root.join("text.txt"), "text").is_err());
    assert!(files
        .read(std::path::Path::new("binary.dat"), "text")
        .is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.parent().unwrap(), root.join("escape")).unwrap();
        assert!(files.read(std::path::Path::new("escape"), "list").is_err());
        std::fs::remove_file(root.join("escape")).unwrap();
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(any(unix, windows))]
#[test]
fn trusted_native_bridge_calls_real_c_abi_library() {
    let root = std::env::temp_dir().join(format!("inf-ffi-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let fixture = root.join("bridge.rs");
    let extension = if cfg!(windows) {
        "dll"
    } else if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let lib = root.join(format!("bridge.{extension}"));
    std::fs::write(&fixture, "#[no_mangle] pub extern \"C\" fn twice(x:i64)->i64{x*2}\n#[no_mangle] pub extern \"C\" fn half(x:f64)->f64{x/2.0}").unwrap();
    let compile = std::process::Command::new(infinite::native::compiler().unwrap())
        .args(["--edition=2021", "--crate-type=cdylib"])
        .arg(&fixture)
        .arg("-o")
        .arg(&lib)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    // Fixture was just compiled from our trusted source and signatures are exact.
    unsafe {
        assert_eq!(infinite::host_ffi::call_i64(&lib, "twice", 21).unwrap(), 42);
        assert_eq!(
            infinite::host_ffi::call_f64(&lib, "half", 5.0).unwrap(),
            2.5
        );
        assert!(infinite::host_ffi::call_i64(&lib, "missing", 0).is_err());
        assert!(
            infinite::host_ffi::call_i64(std::path::Path::new("relative.so"), "twice", 1).is_err()
        );
    }
    let source = root.join("bridge.infy");
    std::fs::write(&source, "fn main(){} fn answer(x:int)->int{return x+1;}").unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("ffi-run")
        .arg(&source)
        .args(["answer", "--trust-native"])
        .arg(&lib)
        .args(["twice", "i64", "21"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "43\n");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn explicit_host_writes_never_overwrite_and_reject_escape() {
    use infinite::host::Files;
    use std::path::Path;
    let root = std::env::temp_dir().join(format!("inf-write-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let files = Files::new(&root).unwrap();
    files.create_directory(Path::new("logs")).unwrap();
    files
        .create_text(Path::new("logs/note.txt"), "hello")
        .unwrap();
    assert!(files
        .create_text(Path::new("logs/note.txt"), "changed")
        .is_err());
    assert!(files.create_text(Path::new("../escape.txt"), "no").is_err());
    assert!(files.create_text(Path::new("CON.txt"), "no").is_err());
    assert!(files
        .create_text(Path::new("oversize.txt"), &"x".repeat(1_048_577))
        .is_err());
    assert_eq!(
        files.read(Path::new("logs/note.txt"), "text").unwrap(),
        "hello"
    );
    assert_eq!(
        files.read(Path::new("logs/note.txt"), "stat").unwrap(),
        r#"{"type":"file","bytes":5}"#
    );
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.parent().unwrap(), root.join("escape")).unwrap();
        assert!(files
            .create_text(Path::new("escape/inf-escape"), "no")
            .is_err());
    }
    let source = root.join("generate.infy");
    std::fs::write(
        &source,
        "fn main(){} fn report()->string{return \"generated\";}",
    )
    .unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("file-write")
        .arg(source)
        .arg("report")
        .arg(&root)
        .arg("report.txt")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(root.join("report.txt")).unwrap(),
        "generated"
    );
    std::fs::remove_dir_all(root).unwrap();
}
