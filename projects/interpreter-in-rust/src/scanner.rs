use crate::error::LoxError;
use crate::token::{Token, TokenKind};

/// Scan a source string into tokens. The convenience entry point used by the
/// pipeline and the tests.
pub fn scan_tokens(source: &str) -> Result<Vec<Token>, LoxError> {
    Scanner::new(source).scan_tokens()
}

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
            '/' => self.slash()?,
            '"' => self.string()?,

            '!' => self.two_char('=', TokenKind::BangEqual, TokenKind::Bang, "!=", "!"),
            '=' => self.two_char('=', TokenKind::EqualEqual, TokenKind::Equal, "==", "="),
            '<' => self.two_char('=', TokenKind::LessEqual, TokenKind::Less, "<=", "<"),
            '>' => self.two_char('=', TokenKind::GreaterEqual, TokenKind::Greater, ">=", ">"),

            ' ' | '\r' | '\t' => {}
            '\n' => self.line += 1,

            ch if ch.is_ascii_digit() => self.number(ch),
            ch if ch.is_ascii_alphabetic() || ch == '_' => self.identifier(ch),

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

    fn peek_char(&mut self) -> Option<char> {
        self.chars.peek().map(|(_, ch)| *ch)
    }

    /// Consume a number: digits, then an optional fractional part. A trailing
    /// dot is a member access, not part of the number.
    fn number(&mut self, first: char) {
        let mut lexeme = String::from(first);

        while let Some(ch) = self.peek_char() {
            if ch.is_ascii_digit() {
                lexeme.push(ch);
                self.chars.next();
            } else {
                break;
            }
        }

        if self.peek_char() == Some('.') {
            let mut lookahead = self.chars.clone();
            lookahead.next();
            if lookahead
                .peek()
                .map(|(_, ch)| ch.is_ascii_digit())
                .unwrap_or(false)
            {
                lexeme.push('.');
                self.chars.next();
                while let Some(ch) = self.peek_char() {
                    if ch.is_ascii_digit() {
                        lexeme.push(ch);
                        self.chars.next();
                    } else {
                        break;
                    }
                }
            }
        }

        self.push(TokenKind::Number, &lexeme);
    }

    /// Strings keep their raw source text (quotes and escapes included); the
    /// parser decodes them into values. Escaped quotes must not close the string.
    fn string(&mut self) -> Result<(), LoxError> {
        let mut lexeme = String::from('"');

        loop {
            match self.chars.next() {
                None => {
                    return Err(LoxError::Scan {
                        line: self.line,
                        message: "unterminated string".to_string(),
                    });
                }
                Some((_, '"')) => {
                    lexeme.push('"');
                    break;
                }
                Some((_, '\\')) => {
                    lexeme.push('\\');
                    match self.chars.next() {
                        Some((_, escaped)) => {
                            if escaped == '\n' {
                                self.line += 1;
                            }
                            lexeme.push(escaped);
                        }
                        None => {
                            return Err(LoxError::Scan {
                                line: self.line,
                                message: "unterminated string".to_string(),
                            });
                        }
                    }
                }
                Some((_, '\n')) => {
                    self.line += 1;
                    lexeme.push('\n');
                }
                Some((_, ch)) => lexeme.push(ch),
            }
        }

        self.push(TokenKind::String, &lexeme);
        Ok(())
    }

    /// `/` starts a line comment, a block comment, or is a division operator.
    fn slash(&mut self) -> Result<(), LoxError> {
        if self.matches('/') {
            while let Some(ch) = self.peek_char() {
                if ch == '\n' {
                    break;
                }
                self.chars.next();
            }
            return Ok(());
        }

        if self.matches('*') {
            loop {
                match self.chars.next() {
                    None => {
                        return Err(LoxError::Scan {
                            line: self.line,
                            message: "unterminated block comment".to_string(),
                        });
                    }
                    Some((_, '*')) => {
                        if self.matches('/') {
                            return Ok(());
                        }
                    }
                    Some((_, '\n')) => self.line += 1,
                    Some(_) => {}
                }
            }
        }

        self.push(TokenKind::Slash, "/");
        Ok(())
    }

    /// Maximal munch: consume every identifier character, then decide whether
    /// the finished word is reserved.
    fn identifier(&mut self, first: char) {
        let mut lexeme = String::from(first);

        loop {
            let next = self.chars.peek().map(|(_, ch)| *ch);
            match next {
                Some(ch) if ch.is_ascii_alphanumeric() || ch == '_' => {
                    lexeme.push(ch);
                    self.chars.next();
                }
                _ => break,
            }
        }

        let kind = TokenKind::keyword(&lexeme).unwrap_or(TokenKind::Identifier);
        self.push(kind, &lexeme);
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
    fn scans_identifiers() {
        assert_eq!(
            kinds("foo _bar baz2"),
            vec![
                TokenKind::Identifier,
                TokenKind::Identifier,
                TokenKind::Identifier,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn keywords_win_over_identifiers() {
        assert_eq!(
            kinds("class classy if iff"),
            vec![
                TokenKind::Class,
                TokenKind::Identifier,
                TokenKind::If,
                TokenKind::Identifier,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn keywords_keep_their_lexeme() {
        let tokens = scan("super");
        assert_eq!(tokens[0].kind, TokenKind::Super);
        assert_eq!(tokens[0].lexeme, "super");
    }

    #[test]
    fn rejects_unknown_characters() {
        let error = Scanner::new("@").scan_tokens().unwrap_err();
        assert!(error.to_string().contains("unexpected character '@'"));
    }

    #[test]
    fn scans_numbers() {
        let tokens = scan("123 45.67 1.");
        assert_eq!(tokens[0].kind, TokenKind::Number);
        assert_eq!(tokens[0].lexeme, "123");
        assert_eq!(tokens[1].lexeme, "45.67");
        assert_eq!(tokens[2].lexeme, "1");
        assert_eq!(tokens[3].kind, TokenKind::Dot);
    }

    #[test]
    fn keeps_strings_raw_and_handles_escaped_quotes() {
        let tokens = scan(r#""hello" "a\"b""#);
        assert_eq!(tokens[0].kind, TokenKind::String);
        assert_eq!(tokens[0].lexeme, r#""hello""#);
        assert_eq!(tokens[1].kind, TokenKind::String);
        assert_eq!(tokens[1].lexeme, r#""a\"b""#);
    }

    #[test]
    fn counts_lines_inside_strings() {
        let tokens = scan("\"a\nb\"");
        assert_eq!(tokens[0].kind, TokenKind::String);
        assert_eq!(tokens[1].kind, TokenKind::Eof);
        assert_eq!(tokens[1].line, 2);
    }

    #[test]
    fn rejects_unterminated_strings() {
        let error = Scanner::new("\"hello").scan_tokens().unwrap_err();
        assert!(error.to_string().contains("unterminated string"));
    }

    #[test]
    fn skips_line_and_block_comments() {
        let tokens = scan("// one\n/* two\nthree */ +");
        assert_eq!(tokens[0].kind, TokenKind::Plus);
        assert_eq!(tokens[0].line, 3);
    }

    #[test]
    fn rejects_unterminated_block_comments() {
        let error = Scanner::new("/* open").scan_tokens().unwrap_err();
        assert!(error.to_string().contains("unterminated block comment"));
    }

    #[test]
    fn scans_a_whole_program() {
        let program = r#"
// a whole little program
fun fib(n) {
  if (n < 2) return n;
  return fib(n - 1) + fib(n - 2);
}

var answer = fib(10);
print "answer: " + answer;
"#;
        let tokens = scan(program);
        let kinds: Vec<TokenKind> = tokens.iter().map(|token| token.kind).collect();

        for expected in [
            TokenKind::Fun,
            TokenKind::If,
            TokenKind::Return,
            TokenKind::Var,
            TokenKind::Print,
            TokenKind::String,
            TokenKind::Number,
            TokenKind::Less,
            TokenKind::Plus,
            TokenKind::LeftBrace,
            TokenKind::RightBrace,
        ] {
            assert!(kinds.contains(&expected), "missing {expected:?}");
        }

        assert!(tokens
            .iter()
            .any(|token| token.kind == TokenKind::String && token.lexeme == "\"answer: \""));
        assert_eq!(kinds.last(), Some(&TokenKind::Eof));
    }

    #[test]
    fn reports_the_line_of_an_unexpected_character() {
        let error = Scanner::new("+\n@").scan_tokens().unwrap_err();
        assert!(error.to_string().contains("[line 2]"));
    }

    #[test]
    fn the_convenience_function_scans() {
        assert_eq!(scan_tokens("+").unwrap()[0].kind, TokenKind::Plus);
    }
}
