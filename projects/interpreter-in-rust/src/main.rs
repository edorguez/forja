use std::env;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use lox::{LoxError, run};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.as_slice() {
        [] => {
            repl();
            ExitCode::SUCCESS
        }
        [path] => match run_file(path) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("Usage: lox [script]");
            ExitCode::from(64)
        }
    }
}

fn run_file(path: &str) -> Result<(), LoxError> {
    let source = std::fs::read_to_string(path).map_err(|error| LoxError::Io(error.to_string()))?;
    let output = run(&source)?;
    print!("{output}");
    Ok(())
}

fn repl() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    println!("Forja Lox — type a line, press Ctrl-D to exit.");
    loop {
        print!("lox> ");
        let _ = stdout.flush();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => {
                println!();
                break;
            }
            Ok(_) => match run(&line) {
                Ok(output) => print!("{output}"),
                Err(error) => eprintln!("{error}"),
            },
            Err(error) => {
                eprintln!("input error: {error}");
                break;
            }
        }
    }
}
