use crate::ast::{Expr, Literal};
use crate::error::LoxError;
use crate::token::{Token, TokenKind};

/// Recursive-descent parser. Each grammar rule is one method; the method
/// layering encodes precedence directly in the call graph.
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    next_id: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            current: 0,
            next_id: 0,
        }
    }

    /// Parse a single expression and require the token stream to end.
    pub fn parse_expression(mut self) -> Result<Expr, LoxError> {
        let expr = self.expression()?;
        self.consume(TokenKind::Eof, "expect end of expression")?;
        Ok(expr)
    }

    /// Checkpoint 8 has no statement grammar yet; the whole source is one
    /// expression.
    pub fn parse(mut self) -> Result<Vec<crate::ast::Stmt>, LoxError> {
        let expr = self.expression()?;
        self.consume(TokenKind::Eof, "expect end of expression")?;
        Ok(vec![crate::ast::Stmt::Expression(expr)])
    }

    fn expression(&mut self) -> Result<Expr, LoxError> {
        self.equality()
    }

    fn equality(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.comparison()?;

        while self.matches(&[TokenKind::BangEqual, TokenKind::EqualEqual]) {
            let operator = self.previous();
            let right = self.comparison()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn comparison(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.term()?;

        while self.matches(&[
            TokenKind::Greater,
            TokenKind::GreaterEqual,
            TokenKind::Less,
            TokenKind::LessEqual,
        ]) {
            let operator = self.previous();
            let right = self.term()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn term(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.factor()?;

        while self.matches(&[TokenKind::Minus, TokenKind::Plus]) {
            let operator = self.previous();
            let right = self.factor()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn factor(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.unary()?;

        while self.matches(&[TokenKind::Star, TokenKind::Slash]) {
            let operator = self.previous();
            let right = self.unary()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn unary(&mut self) -> Result<Expr, LoxError> {
        if self.matches(&[TokenKind::Bang, TokenKind::Minus]) {
            let operator = self.previous();
            let right = self.unary()?;
            return Ok(Expr::Unary {
                operator,
                right: Box::new(right),
            });
        }

        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, LoxError> {
        if self.matches(&[TokenKind::False]) {
            return Ok(Expr::Literal(Literal::Bool(false)));
        }
        if self.matches(&[TokenKind::True]) {
            return Ok(Expr::Literal(Literal::Bool(true)));
        }
        if self.matches(&[TokenKind::Nil]) {
            return Ok(Expr::Literal(Literal::Nil));
        }

        if self.matches(&[TokenKind::Number]) {
            let token = self.previous();
            let value = token
                .lexeme
                .parse::<f64>()
                .map_err(|_| self.error(&token, "invalid number"))?;
            return Ok(Expr::Literal(Literal::Number(value)));
        }

        if self.matches(&[TokenKind::String]) {
            let token = self.previous();
            return Ok(Expr::Literal(Literal::String(decode_string(&token.lexeme))));
        }

        if self.matches(&[TokenKind::Identifier]) {
            let name = self.previous();
            let id = self.fresh_id();
            return Ok(Expr::Variable { name, id });
        }

        if self.matches(&[TokenKind::LeftParen]) {
            let expr = self.expression()?;
            self.consume(TokenKind::RightParen, "expect ')' after expression")?;
            return Ok(Expr::Grouping(Box::new(expr)));
        }

        Err(self.error(&self.peek(), "expect expression"))
    }

    fn matches(&mut self, kinds: &[TokenKind]) -> bool {
        if kinds.contains(&self.peek_kind()) {
            self.current += 1;
            true
        } else {
            false
        }
    }

    fn consume(&mut self, kind: TokenKind, message: &str) -> Result<Token, LoxError> {
        if self.check(kind) {
            return Ok(self.advance());
        }
        Err(self.error(&self.peek(), message))
    }

    fn check(&self, kind: TokenKind) -> bool {
        self.peek_kind() == kind
    }

    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.tokens[self.current - 1].clone()
    }

    fn peek(&self) -> Token {
        self.tokens[self.current].clone()
    }

    fn previous(&self) -> Token {
        self.tokens[self.current - 1].clone()
    }

    fn is_at_end(&self) -> bool {
        self.peek_kind() == TokenKind::Eof
    }

    fn peek_kind(&self) -> TokenKind {
        self.tokens[self.current].kind
    }

    fn fresh_id(&mut self) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn error(&self, token: &Token, message: &str) -> LoxError {
        LoxError::Parse {
            line: token.line,
            lexeme: token.lexeme.clone(),
            message: message.to_string(),
        }
    }
}

/// Turn a raw string token's lexeme into its value: strip the quotes and
/// resolve the escapes the scanner preserved.
fn decode_string(raw: &str) -> String {
    let inner = raw
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(raw);

    let mut value = String::new();
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            value.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => value.push('\n'),
            Some('r') => value.push('\r'),
            Some('t') => value.push('\t'),
            Some('\\') => value.push('\\'),
            Some('"') => value.push('"'),
            Some(other) => {
                value.push('\\');
                value.push(other);
            }
            None => value.push('\\'),
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner;

    fn parse(source: &str) -> Expr {
        let tokens = scanner::scan_tokens(source).expect("source should scan");
        Parser::new(tokens)
            .parse_expression()
            .expect("source should parse")
    }

    #[test]
    fn parses_factor_left_associatively() {
        assert_eq!(parse("1 * 2 / 3").to_sexpr(), "(/ (* 1 2) 3)");
    }

    #[test]
    fn gives_multiplication_precedence_over_addition() {
        assert_eq!(parse("1 + 2 * 3").to_sexpr(), "(+ 1 (* 2 3))");
        assert_eq!(parse("1 * 2 + 3").to_sexpr(), "(+ (* 1 2) 3)");
    }

    #[test]
    fn subtraction_is_left_associative() {
        assert_eq!(parse("1 - 2 - 3").to_sexpr(), "(- (- 1 2) 3)");
    }

    #[test]
    fn grouping_overrides_precedence() {
        assert_eq!(parse("(1 + 2) * 3").to_sexpr(), "(* (group (+ 1 2)) 3)");
    }

    #[test]
    fn comparisons_bind_tighter_than_equality() {
        assert_eq!(parse("1 < 2 == true").to_sexpr(), "(== (< 1 2) true)");
        assert_eq!(parse("1 + 2 == 3").to_sexpr(), "(== (+ 1 2) 3)");
    }

    #[test]
    fn parses_unary_before_factor() {
        assert_eq!(parse("-1 * 2").to_sexpr(), "(* (- 1) 2)");
        assert_eq!(parse("!!true").to_sexpr(), "(! (! true))");
    }

    #[test]
    fn parses_grouping() {
        assert_eq!(parse("(1 * 2)").to_sexpr(), "(group (* 1 2))");
    }

    #[test]
    fn parses_literals_and_decodes_strings() {
        assert_eq!(parse("nil").to_sexpr(), "nil");
        assert_eq!(parse("true").to_sexpr(), "true");
        assert_eq!(parse("42.5").to_sexpr(), "42.5");
        assert_eq!(parse("\"a\\nb\"").to_sexpr(), "\"a\nb\"");
    }

    #[test]
    fn reports_a_missing_parenthesis() {
        let tokens = scanner::scan_tokens("(1 * 2").unwrap();
        let error = Parser::new(tokens).parse_expression().unwrap_err();
        assert!(error.to_string().contains("expect ')'"));
    }

    #[test]
    fn reports_a_dangling_operator() {
        let tokens = scanner::scan_tokens("1 *").unwrap();
        let error = Parser::new(tokens).parse_expression().unwrap_err();
        assert!(error.to_string().contains("expect expression"));
    }
}
