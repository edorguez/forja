pub mod ast;
pub mod error;
pub mod parser;
pub mod scanner;
pub mod token;

pub use error::LoxError;
pub use token::{Token, TokenKind};

use ast::Stmt;
use parser::Parser;

/// Run a Lox source string and return everything the program produced.
///
/// Checkpoint 8 prints the parsed AST as an S-expression; the evaluator takes
/// over once statements exist.
pub fn run(source: &str) -> Result<String, LoxError> {
    let tokens = scanner::scan_tokens(source)?;
    let statements = Parser::new(tokens).parse()?;

    let mut output = String::new();
    for statement in statements {
        match statement {
            Stmt::Expression(expr) => {
                output.push_str(&expr.to_sexpr());
                output.push('\n');
            }
            other => {
                output.push_str(&format!("{other:?}\n"));
            }
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_prints_an_ast() {
        let output = run("1 * 2").unwrap();
        assert_eq!(output.trim(), "(* 1 2)");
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
}
