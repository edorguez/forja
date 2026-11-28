pub mod ast;
pub mod environment;
pub mod error;
pub mod interpreter;
pub mod parser;
pub mod resolver;
pub mod scanner;
pub mod token;
pub mod value;

pub use error::LoxError;
pub use token::{Token, TokenKind};

use interpreter::Interpreter;
use parser::Parser;
use resolver::Resolver;

/// Run a Lox source string and return everything the program printed.
pub fn run(source: &str) -> Result<String, LoxError> {
    let tokens = scanner::scan_tokens(source)?;
    let statements = Parser::new(tokens).parse()?;
    let locals = Resolver::new().resolve(&statements)?;
    let mut interpreter = Interpreter::with_locals(locals);
    interpreter.interpret(&statements)?;
    Ok(interpreter.into_output())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_prints_values() {
        assert_eq!(run("print 1 + 2;").unwrap(), "3\n");
    }

    #[test]
    fn run_surfaces_scan_errors() {
        let error = run("@").unwrap_err();
        assert!(error.to_string().contains("scan error"));
    }

    #[test]
    fn run_surfaces_parse_errors() {
        let error = run("1 *").unwrap_err();
        assert!(error.to_string().contains("parse error"));
    }

    #[test]
    fn run_surfaces_runtime_errors() {
        let error = run("print \"a\" + 1;").unwrap_err();
        assert!(error.to_string().contains("runtime error"));
    }
}
