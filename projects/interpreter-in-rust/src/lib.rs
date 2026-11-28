pub mod error;
pub mod token;

pub use error::LoxError;
pub use token::{Token, TokenKind};

/// Run a Lox source string and return everything the program printed.
///
/// Checkpoint 2 defines the language's token vocabulary. The scanner turns
/// source text into these tokens in the next checkpoint.
pub fn run(source: &str) -> Result<String, LoxError> {
    Ok(source.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_returns_the_source() {
        assert_eq!(run("print 1;").unwrap(), "print 1;");
    }
}
