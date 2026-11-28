use std::fmt;

/// Every lexical category the language knows about.
///
/// Keywords live in the same enum as punctuation so the parser never has to
/// ask "is this an identifier that happens to spell `if`?".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind {
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,

    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    Identifier,
    String,
    Number,

    And,
    Class,
    Else,
    False,
    Fun,
    For,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,

    Eof,
}

impl TokenKind {
    /// Map a scanned lexeme to its keyword token, if it is reserved.
    pub fn keyword(text: &str) -> Option<Self> {
        Some(match text {
            "and" => Self::And,
            "class" => Self::Class,
            "else" => Self::Else,
            "false" => Self::False,
            "for" => Self::For,
            "fun" => Self::Fun,
            "if" => Self::If,
            "nil" => Self::Nil,
            "or" => Self::Or,
            "print" => Self::Print,
            "return" => Self::Return,
            "super" => Self::Super,
            "this" => Self::This,
            "true" => Self::True,
            "var" => Self::Var,
            "while" => Self::While,
            _ => return None,
        })
    }
}

/// A token is the smallest unit of meaning: kind, exact source text, line.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub line: usize,
}

impl Token {
    pub fn new(kind: TokenKind, lexeme: impl Into<String>, line: usize) -> Self {
        Self {
            kind,
            lexeme: lexeme.into(),
            line,
        }
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.lexeme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keywords_are_recognized() {
        assert_eq!(TokenKind::keyword("class"), Some(TokenKind::Class));
        assert_eq!(TokenKind::keyword("super"), Some(TokenKind::Super));
    }

    #[test]
    fn non_keywords_are_not_reserved() {
        assert_eq!(TokenKind::keyword("klass"), None);
        assert_eq!(TokenKind::keyword("iff"), None);
    }

    #[test]
    fn tokens_compare_by_kind_lexeme_and_line() {
        let token = Token::new(TokenKind::Identifier, "answer", 3);
        assert_eq!(token, Token::new(TokenKind::Identifier, "answer", 3));
        assert_ne!(token, Token::new(TokenKind::Identifier, "answer", 4));
    }

    #[test]
    fn display_prints_the_lexeme() {
        assert_eq!(Token::new(TokenKind::Plus, "+", 1).to_string(), "+");
    }
}
