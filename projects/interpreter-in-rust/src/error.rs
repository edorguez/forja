use thiserror::Error;

/// Every recoverable failure in the interpreter carries a message a reader can
/// act on. Later checkpoints add scan, parse, resolve, and runtime variants.
#[derive(Debug, Error)]
pub enum LoxError {
    #[error("io error: {0}")]
    Io(String),

    #[error("[line {line}] scan error: {message}")]
    Scan { line: usize, message: String },

    #[error("[line {line}] parse error at '{lexeme}': {message}")]
    Parse {
        line: usize,
        lexeme: String,
        message: String,
    },

    #[error("[line {line}] runtime error: {message}")]
    Runtime { line: usize, message: String },

    #[error("[line {line}] resolve error: {message}")]
    Resolve { line: usize, message: String },
}
