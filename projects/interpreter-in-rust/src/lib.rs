pub mod error;
pub mod scanner;
pub mod token;

pub use error::LoxError;
pub use token::{Token, TokenKind};

use scanner::Scanner;

/// Run a Lox source string and return everything the program produced.
///
/// Checkpoint 5 prints the token stream so the scanner is observable from the
/// CLI before the parser exists.
pub fn run(source: &str) -> Result<String, LoxError> {
    let tokens = Scanner::new(source).scan_tokens()?;
    let mut output = String::new();
    for token in tokens {
        output.push_str(&format!("{:?} '{}'\n", token.kind, token.lexeme));
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_tokenizes_source() {
        let output = run("+").unwrap();
        assert!(output.contains("Plus"));
        assert!(output.contains("'+'"));
    }

    #[test]
    fn run_surfaces_scan_errors() {
        let error = run("@").unwrap_err();
        assert!(error.to_string().contains("scan error"));
    }
}
