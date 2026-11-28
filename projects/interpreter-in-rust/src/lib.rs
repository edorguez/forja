pub mod ast;
pub mod error;
pub mod scanner;
pub mod token;

pub use error::LoxError;
pub use token::{Token, TokenKind};

/// Run a Lox source string and return everything the program produced.
///
/// Checkpoint 6 prints the token stream with source lines; the parser takes
/// over from here.
pub fn run(source: &str) -> Result<String, LoxError> {
    let tokens = scanner::scan_tokens(source)?;
    let mut output = String::new();
    for token in tokens {
        output.push_str(&format!(
            "{:>2}  {:<14} '{}'\n",
            token.line,
            format!("{:?}", token.kind),
            token.lexeme
        ));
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
