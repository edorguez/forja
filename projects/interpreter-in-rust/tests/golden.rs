use std::fs;
use std::process::Command;

fn check(name: &str) {
    let source = format!("tests/golden/{name}.lox");
    let expected = fs::read_to_string(format!("tests/golden/{name}.out"))
        .unwrap_or_else(|_| panic!("missing expected output for {name}"));

    let output = Command::new(env!("CARGO_BIN_EXE_lox"))
        .arg(&source)
        .output()
        .expect("binary should run");

    assert!(
        output.status.success(),
        "{source} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        expected,
        "output mismatch for {source}"
    );
}

/// Generate one test per golden fixture. The macro keeps the list explicit
/// while removing the repeated test scaffolding.
macro_rules! golden_tests {
    ($($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check(stringify!($name));
            }
        )*
    };
}

golden_tests!(
    arithmetic,
    strings,
    variables,
    scopes,
    control_flow,
    functions,
    closures,
    resolver,
    classes,
    methods,
    initializers,
    inheritance,
);
