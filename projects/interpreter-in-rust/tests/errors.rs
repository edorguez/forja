use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn write_script(name: &str, source: &str) -> PathBuf {
    let directory = std::env::temp_dir().join("forja-lox-tests");
    fs::create_dir_all(&directory).expect("temp directory should be writable");
    let path = directory.join(format!("{name}.lox"));
    fs::write(&path, source).expect("script should be writable");
    path
}

fn run_script(name: &str, source: &str) -> Output {
    let path = write_script(name, source);
    Command::new(env!("CARGO_BIN_EXE_lox"))
        .arg(path)
        .output()
        .expect("binary should run")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn scan_errors_reach_stderr() {
    let output = run_script("scan", "@\n");
    assert!(!output.status.success());
    assert!(stderr(&output).contains("scan error"));
}

#[test]
fn parse_errors_reach_stderr() {
    let output = run_script("parse", "print ;\n");
    assert!(!output.status.success());
    assert!(stderr(&output).contains("parse error"));
}

#[test]
fn resolve_errors_reach_stderr() {
    let output = run_script("resolve", "return 1;\n");
    assert!(!output.status.success());
    assert!(stderr(&output).contains("resolve error"));
}

#[test]
fn runtime_errors_reach_stderr() {
    let output = run_script("runtime", "print \"a\" + 1;\n");
    assert!(!output.status.success());
    assert!(stderr(&output).contains("runtime error"));
}

#[test]
fn the_repl_survives_errors() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lox"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("binary should start");

    {
        let stdin = child.stdin.as_mut().expect("stdin should be piped");
        stdin
            .write_all(b"print missing;\nprint 1 + 1;\n")
            .expect("repl input should be writable");
    }

    let output = child.wait_with_output().expect("binary should finish");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stdout.contains("2\n"), "stdout was: {stdout}");
    assert!(stderr.contains("undefined variable"), "stderr was: {stderr}");
}
