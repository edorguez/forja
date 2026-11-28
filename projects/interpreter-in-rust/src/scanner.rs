use crate::error::LoxError;
use crate::token::{Token, TokenKind};

/// Walks the source exactly once, producing a token stream.
pub struct Scanner<'a> {
    chars: std::iter::Peekable<std::str::CharIndices<'a>>,
    line: usize,
    tokens: Vec<Token>,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            chars: source.char_indices().peekable(),
            line: 1,
            tokens: Vec::new(),
        }
    }

    /// The only public entry point: consume the source and return its tokens.
    pub fn scan_tokens(mut self) -> Result<Vec<Token>, LoxError> {
        while let Some((_, ch)) = self.chars.next() {
            self.scan_token(ch)?;
        }
        self.tokens.push(Token::new(TokenKind::Eof, "", self.line));
        Ok(self.tokens)
    }

    fn scan_token(&mut self, ch: char) -> Result<(), LoxError> {
        match ch {
            '(' => self.push(TokenKind::LeftParen, "("),
            ')' => self.push(TokenKind::RightParen, ")"),
            '{' => self.push(TokenKind::LeftBrace, "{"),
            '}' => self.push(TokenKind::RightBrace, "}"),
            ',' => self.push(TokenKind::Comma, ","),
            '.' => self.push(TokenKind::Dot, "."),
            '-' => self.push(TokenKind::Minus, "-"),
            '+' => self.push(TokenKind::Plus, "+"),
            ';' => self.push(TokenKind::Semicolon, ";"),
            '*' => self.push(TokenKind::Star, "*"),
            '/' => self.push(TokenKind::Slash, "/"),

            '!' => self.two_char('=', TokenKind::BangEqual, TokenKind::Bang, "!=", "!"),
            '=' => self.two_char('=', TokenKind::EqualEqual, TokenKind::Equal, "==", "="),
            '<' => self.two_char('=', TokenKind::LessEqual, TokenKind::Less, "<=", "<"),
            '>' => self.two_char('=', TokenKind::GreaterEqual, TokenKind::Greater, ">=", ">"),

            ' ' | '\r' | '\t' => {}
            '\n' => self.line += 1,

            other => {
                return Err(LoxError::Scan {
                    line: self.line,
                    message: format!("unexpected character '{other}'"),
                });
            }
        }
        Ok(())
    }

    fn two_char(
        &mut self,
        expected: char,
        two: TokenKind,
        one: TokenKind,
        two_lexeme: &'static str,
        one_lexeme: &'static str,
    ) {
        let (kind, lexeme) = if self.matches(expected) {
            (two, two_lexeme)
        } else {
            (one, one_lexeme)
        };
        self.push(kind, lexeme);
    }

    fn matches(&mut self, expected: char) -> bool {
        if self.chars.peek().map(|(_, ch)| *ch) == Some(expected) {
            self.chars.next();
            true
        } else {
            false
        }
    }

    fn push(&mut self, kind: TokenKind, lexeme: &str) {
        self.tokens.push(Token::new(kind, lexeme, self.line));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(source: &str) -> Vec<Token> {
        Scanner::new(source).scan_tokens().expect("source should scan")
    }

    fn kinds(source: &str) -> Vec<TokenKind> {
        scan(source).into_iter().map(|token| token.kind).collect()
    }

    #[test]
    fn scans_single_character_tokens() {
        assert_eq!(
            kinds("(){}.,-+;*/"),
            vec![
                TokenKind::LeftParen,
                TokenKind::RightParen,
                TokenKind::LeftBrace,
                TokenKind::RightBrace,
                TokenKind::Dot,
                TokenKind::Comma,
                TokenKind::Minus,
                TokenKind::Plus,
                TokenKind::Semicolon,
                TokenKind::Star,
                TokenKind::Slash,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn scans_two_character_operators() {
        assert_eq!(
            kinds("!= == <= >="),
            vec![
                TokenKind::BangEqual,
                TokenKind::EqualEqual,
                TokenKind::LessEqual,
                TokenKind::GreaterEqual,
                TokenKind::Eof,
            ]
        );
        assert_eq!(
            kinds("! = < >"),
            vec![
                TokenKind::Bang,
                TokenKind::Equal,
                TokenKind::Less,
                TokenKind::Greater,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn tracks_lines() {
        let tokens = scan("+\n-\n\n*");
        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[1].line, 2);
        assert_eq!(tokens[2].line, 4);
        assert_eq!(tokens[3].kind, TokenKind::Eof);
        assert_eq!(tokens[3].line, 4);
    }

    #[test]
    fn rejects_unknown_characters() {
        let error = Scanner::new("@").scan_tokens().unwrap_err();
        assert!(error.to_string().contains("unexpected character '@'"));
    }
}
