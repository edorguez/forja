use std::fs;
use std::process::Command;

/// Runs every `.lox` fixture through the real binary and compares stdout with
/// the matching `.out` file.
#[test]
fn golden_files_match_the_binary() {
    let directory = std::path::Path::new("tests/golden");
    let mut checked = 0;

    for entry in fs::read_dir(directory).expect("tests/golden should exist") {
        let path = entry.expect("readable entry").path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("lox") {
            continue;
        }

        let expected = fs::read_to_string(path.with_extension("out"))
            .unwrap_or_else(|_| panic!("missing expected output for {}", path.display()));
        let output = Command::new(env!("CARGO_BIN_EXE_lox"))
            .arg(&path)
            .output()
            .expect("binary should run");

        assert!(
            output.status.success(),
            "{} failed: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "output mismatch for {}",
            path.display()
        );

        checked += 1;
    }

    assert!(checked > 0, "no golden fixtures found");
}
