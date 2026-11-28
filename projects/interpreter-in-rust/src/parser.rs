use std::rc::Rc;

use crate::ast::{Expr, FunctionDecl, Literal, Stmt};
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

    /// Checkpoint 10 parses a sequence of statements and declarations.
    pub fn parse(mut self) -> Result<Vec<Stmt>, LoxError> {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            statements.push(self.declaration()?);
        }
        Ok(statements)
    }

    fn declaration(&mut self) -> Result<Stmt, LoxError> {
        if self.matches(&[TokenKind::Class]) {
            return self.class_declaration();
        }
        if self.matches(&[TokenKind::Fun]) {
            return self.function("function");
        }
        if self.matches(&[TokenKind::Var]) {
            return self.var_declaration();
        }
        self.statement()
    }

    fn class_declaration(&mut self) -> Result<Stmt, LoxError> {
        let name = self.consume(TokenKind::Identifier, "expect class name")?;

        let superclass = if self.matches(&[TokenKind::Less]) {
            let superclass_name =
                self.consume(TokenKind::Identifier, "expect superclass name")?;
            Some(Expr::Variable {
                name: superclass_name,
                id: self.fresh_id(),
            })
        } else {
            None
        };

        self.consume(TokenKind::LeftBrace, "expect '{' before class body")?;

        let mut methods = Vec::new();
        while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
            match self.function("method")? {
                Stmt::Function(declaration) => methods.push(declaration),
                _ => unreachable!("function() always returns a function statement"),
            }
        }

        self.consume(TokenKind::RightBrace, "expect '}' after class body")?;
        Ok(Stmt::Class {
            name,
            superclass,
            methods,
        })
    }

    fn function(&mut self, kind: &str) -> Result<Stmt, LoxError> {
        let name = self.consume(TokenKind::Identifier, &format!("expect {kind} name"))?;
        self.consume(
            TokenKind::LeftParen,
            &format!("expect '(' after {kind} name"),
        )?;

        let mut params = Vec::new();
        if !self.check(TokenKind::RightParen) {
            loop {
                if params.len() >= 255 {
                    return Err(self.error(&self.peek(), "can't have more than 255 parameters"));
                }
                params.push(self.consume(TokenKind::Identifier, "expect parameter name")?);
                if !self.matches(&[TokenKind::Comma]) {
                    break;
                }
            }
        }

        self.consume(TokenKind::RightParen, "expect ')' after parameters")?;
        self.consume(
            TokenKind::LeftBrace,
            &format!("expect '{{' before {kind} body"),
        )?;
        let body = self.block_body()?;

        Ok(Stmt::Function(Rc::new(FunctionDecl { name, params, body })))
    }

    fn statement(&mut self) -> Result<Stmt, LoxError> {
        if self.matches(&[TokenKind::For]) {
            return self.for_statement();
        }
        if self.matches(&[TokenKind::If]) {
            return self.if_statement();
        }
        if self.matches(&[TokenKind::Return]) {
            return self.return_statement();
        }
        if self.matches(&[TokenKind::Print]) {
            return self.print_statement();
        }
        if self.matches(&[TokenKind::While]) {
            return self.while_statement();
        }
        if self.matches(&[TokenKind::LeftBrace]) {
            return self.block();
        }
        self.expression_statement()
    }

    fn if_statement(&mut self) -> Result<Stmt, LoxError> {
        self.consume(TokenKind::LeftParen, "expect '(' after 'if'")?;
        let condition = self.expression()?;
        self.consume(TokenKind::RightParen, "expect ')' after if condition")?;

        let then_branch = Box::new(self.statement()?);
        let else_branch = if self.matches(&[TokenKind::Else]) {
            Some(Box::new(self.statement()?))
        } else {
            None
        };

        Ok(Stmt::If {
            condition,
            then_branch,
            else_branch,
        })
    }

    fn while_statement(&mut self) -> Result<Stmt, LoxError> {
        self.consume(TokenKind::LeftParen, "expect '(' after 'while'")?;
        let condition = self.expression()?;
        self.consume(TokenKind::RightParen, "expect ')' after while condition")?;
        let body = Box::new(self.statement()?);
        Ok(Stmt::While { condition, body })
    }

    /// A `for` is sugar over a block + while. Desugaring here keeps the
    /// interpreter small: it never needs a `for` case.
    fn for_statement(&mut self) -> Result<Stmt, LoxError> {
        self.consume(TokenKind::LeftParen, "expect '(' after 'for'")?;

        let initializer = if self.matches(&[TokenKind::Semicolon]) {
            None
        } else if self.matches(&[TokenKind::Var]) {
            Some(self.var_declaration()?)
        } else {
            Some(self.expression_statement()?)
        };

        let condition = if !self.check(TokenKind::Semicolon) {
            Some(self.expression()?)
        } else {
            None
        };
        self.consume(
            TokenKind::Semicolon,
            "expect ';' after loop condition",
        )?;

        let increment = if !self.check(TokenKind::RightParen) {
            Some(self.expression()?)
        } else {
            None
        };
        self.consume(TokenKind::RightParen, "expect ')' after for clauses")?;

        let mut body = self.statement()?;
        if let Some(increment) = increment {
            body = Stmt::Block(vec![body, Stmt::Expression(increment)]);
        }

        let condition = condition.unwrap_or(Expr::Literal(Literal::Bool(true)));
        body = Stmt::While {
            condition,
            body: Box::new(body),
        };

        if let Some(initializer) = initializer {
            body = Stmt::Block(vec![initializer, body]);
        }

        Ok(body)
    }

    fn block(&mut self) -> Result<Stmt, LoxError> {
        Ok(Stmt::Block(self.block_body()?))
    }

    fn block_body(&mut self) -> Result<Vec<Stmt>, LoxError> {
        let mut statements = Vec::new();
        while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
            statements.push(self.declaration()?);
        }
        self.consume(TokenKind::RightBrace, "expect '}' after block")?;
        Ok(statements)
    }

    fn var_declaration(&mut self) -> Result<Stmt, LoxError> {
        let name = self.consume(TokenKind::Identifier, "expect variable name")?;
        let initializer = if self.matches(&[TokenKind::Equal]) {
            Some(self.expression()?)
        } else {
            None
        };
        self.consume(
            TokenKind::Semicolon,
            "expect ';' after variable declaration",
        )?;
        Ok(Stmt::Var { name, initializer })
    }

    fn print_statement(&mut self) -> Result<Stmt, LoxError> {
        let value = self.expression()?;
        self.consume(TokenKind::Semicolon, "expect ';' after value")?;
        Ok(Stmt::Print(value))
    }

    fn return_statement(&mut self) -> Result<Stmt, LoxError> {
        let keyword = self.previous();
        let value = if !self.check(TokenKind::Semicolon) {
            Some(self.expression()?)
        } else {
            None
        };
        self.consume(TokenKind::Semicolon, "expect ';' after return value")?;
        Ok(Stmt::Return { keyword, value })
    }

    fn expression_statement(&mut self) -> Result<Stmt, LoxError> {
        let expr = self.expression()?;
        self.consume(TokenKind::Semicolon, "expect ';' after expression")?;
        Ok(Stmt::Expression(expr))
    }

    fn expression(&mut self) -> Result<Expr, LoxError> {
        self.assignment()
    }

    fn assignment(&mut self) -> Result<Expr, LoxError> {
        let expr = self.or()?;

        if self.matches(&[TokenKind::Equal]) {
            let equals = self.previous();
            let value = self.assignment()?;

            if let Expr::Variable { name, id } = expr {
                return Ok(Expr::Assign {
                    name,
                    value: Box::new(value),
                    id,
                });
            }
            if let Expr::Get { object, name } = expr {
                return Ok(Expr::Set {
                    object,
                    name,
                    value: Box::new(value),
                });
            }

            return Err(self.error(&equals, "invalid assignment target"));
        }

        Ok(expr)
    }

    fn or(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.and()?;

        while self.matches(&[TokenKind::Or]) {
            let operator = self.previous();
            let right = self.and()?;
            expr = Expr::Logical {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn and(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.equality()?;

        while self.matches(&[TokenKind::And]) {
            let operator = self.previous();
            let right = self.equality()?;
            expr = Expr::Logical {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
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

        self.call()
    }

    fn call(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.primary()?;

        loop {
            if self.matches(&[TokenKind::LeftParen]) {
                expr = self.finish_call(expr)?;
            } else if self.matches(&[TokenKind::Dot]) {
                let name = self.consume(TokenKind::Identifier, "expect property name after '.'")?;
                expr = Expr::Get {
                    object: Box::new(expr),
                    name,
                };
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn finish_call(&mut self, callee: Expr) -> Result<Expr, LoxError> {
        let mut arguments = Vec::new();

        if !self.check(TokenKind::RightParen) {
            loop {
                arguments.push(self.expression()?);
                if !self.matches(&[TokenKind::Comma]) {
                    break;
                }
            }
        }

        let paren = self.consume(TokenKind::RightParen, "expect ')' after arguments")?;
        Ok(Expr::Call {
            callee: Box::new(callee),
            paren,
            arguments,
        })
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

        if self.matches(&[TokenKind::Super]) {
            let keyword = self.previous();
            self.consume(TokenKind::Dot, "expect '.' after 'super'")?;
            let method =
                self.consume(TokenKind::Identifier, "expect superclass method name")?;
            let id = self.fresh_id();
            return Ok(Expr::Super {
                keyword,
                method,
                id,
            });
        }

        if self.matches(&[TokenKind::This]) {
            let keyword = self.previous();
            let id = self.fresh_id();
            return Ok(Expr::This { keyword, id });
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

    fn parse_program(source: &str) -> Vec<Stmt> {
        let tokens = scanner::scan_tokens(source).expect("source should scan");
        Parser::new(tokens).parse().expect("source should parse")
    }

    #[test]
    fn parses_variables_prints_and_blocks() {
        let statements = parse_program("var a = 1; print a; { var b = 2; }");
        assert_eq!(statements.len(), 3);
        assert_eq!(statements[0].to_sexpr(), "(var a 1)");
        assert_eq!(statements[1].to_sexpr(), "(print a)");
        assert_eq!(statements[2].to_sexpr(), "(block (var b 2))");
    }

    #[test]
    fn variables_can_be_uninitialized() {
        let statements = parse_program("var a;");
        assert_eq!(statements[0].to_sexpr(), "(var a)");
    }

    #[test]
    fn requires_a_semicolon_after_a_statement() {
        let tokens = scanner::scan_tokens("print 1").unwrap();
        let error = Parser::new(tokens).parse().unwrap_err();
        assert!(error.to_string().contains("expect ';' after value"));
    }

    #[test]
    fn requires_a_closing_brace() {
        let tokens = scanner::scan_tokens("{ var a = 1;").unwrap();
        let error = Parser::new(tokens).parse().unwrap_err();
        assert!(error.to_string().contains("expect '}' after block"));
    }

    #[test]
    fn parses_assignment() {
        let statements = parse_program("var a = 1; a = a + 1;");
        assert_eq!(statements[1].to_sexpr(), "(= a (+ a 1))");
    }

    #[test]
    fn assignment_is_right_associative() {
        let statements = parse_program("a = b = 2;");
        assert_eq!(statements[0].to_sexpr(), "(= a (= b 2))");
    }

    #[test]
    fn assignment_binds_looser_than_arithmetic() {
        let statements = parse_program("a = 1 + 2 * 3;");
        assert_eq!(statements[0].to_sexpr(), "(= a (+ 1 (* 2 3)))");
    }

    #[test]
    fn rejects_an_invalid_assignment_target() {
        let tokens = scanner::scan_tokens("1 = 2;").unwrap();
        let error = Parser::new(tokens).parse().unwrap_err();
        assert!(error.to_string().contains("invalid assignment target"));
    }

    #[test]
    fn parses_if_else() {
        let statements = parse_program("if (true) print 1; else print 2;");
        assert_eq!(statements[0].to_sexpr(), "(if true (print 1) (print 2))");
    }

    #[test]
    fn parses_while() {
        let statements = parse_program("while (i < 3) print i;");
        assert_eq!(statements[0].to_sexpr(), "(while (< i 3) (print i))");
    }

    #[test]
    fn desugars_for_into_a_block_and_while() {
        let statements = parse_program("for (var i = 0; i < 3; i = i + 1) print i;");
        let sexpr = statements[0].to_sexpr();
        assert!(sexpr.starts_with("(block (var i 0) (while (< i 3)"));
        assert!(sexpr.contains("(= i (+ i 1))"));
    }

    #[test]
    fn logical_operators_bind_looser_than_equality() {
        let statements = parse_program("a = true or false;");
        assert_eq!(statements[0].to_sexpr(), "(= a (or true false))");
    }

    #[test]
    fn parses_function_declarations() {
        let statements = parse_program("fun add(a, b) { return a + b; }");
        assert_eq!(statements[0].to_sexpr(), "(fun add (a b) (return (+ a b)))");
    }

    #[test]
    fn parses_calls_with_arguments() {
        let statements = parse_program("print add(1, 2);");
        assert_eq!(statements[0].to_sexpr(), "(print (call add 1 2))");
    }

    #[test]
    fn parses_return_without_a_value() {
        let statements = parse_program("fun f() { return; }");
        assert_eq!(statements[0].to_sexpr(), "(fun f () (return))");
    }

    #[test]
    fn parses_class_declarations() {
        let statements = parse_program("class Foo {}");
        assert_eq!(statements[0].to_sexpr(), "(class Foo)");
    }

    #[test]
    fn parses_methods_inside_classes() {
        let statements = parse_program("class Foo { bar() { return 1; } }");
        assert_eq!(
            statements[0].to_sexpr(),
            "(class Foo (bar () (return 1)))"
        );
    }

    #[test]
    fn parses_property_access_and_assignment() {
        let statements = parse_program("f.bar = 1; print f.bar;");
        assert_eq!(statements[0].to_sexpr(), "(set f bar 1)");
        assert_eq!(statements[1].to_sexpr(), "(print (get f bar))");
    }

    #[test]
    fn parses_this() {
        let statements = parse_program("class Foo { method() { return this; } }");
        assert_eq!(
            statements[0].to_sexpr(),
            "(class Foo (method () (return this)))"
        );
    }

    #[test]
    fn parses_inheritance() {
        let statements = parse_program("class Dog < Animal {}");
        assert_eq!(statements[0].to_sexpr(), "(class Dog < Animal)");
    }

    #[test]
    fn parses_super_calls() {
        let statements =
            parse_program("class B < A { m() { return super.m(); } }");
        assert!(statements[0].to_sexpr().contains("(call (super m))"));
    }
}
