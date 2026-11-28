pub mod error;

pub use error::LoxError;

/// Run a Lox source string and return everything the program printed.
///
/// Checkpoint 1 wires the pipeline's plumbing only: the source is echoed back
/// so the CLI and REPL are already usable. The scanner takes over next.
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
