use std::rc::Rc;

use crate::ast::{Expr, Literal, Stmt};
use crate::error::LoxError;
use crate::token::{Token, TokenKind};
use crate::value::{Value, values_equal};

/// Walks the AST and produces values. Checkpoint 12 covers expressions,
/// literals and `print`; environments arrive in the next checkpoint.
pub struct Interpreter {
    output: String,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            output: String::new(),
        }
    }

    pub fn interpret(&mut self, statements: &[Stmt]) -> Result<(), LoxError> {
        for statement in statements {
            self.execute(statement)?;
        }
        Ok(())
    }

    pub fn into_output(self) -> String {
        self.output
    }

    fn execute(&mut self, statement: &Stmt) -> Result<(), LoxError> {
        match statement {
            Stmt::Expression(expr) => {
                self.evaluate(expr)?;
            }
            Stmt::Print(expr) => {
                let value = self.evaluate(expr)?;
                self.output.push_str(&format!("{value}\n"));
            }
            Stmt::Block(statements) => {
                for statement in statements {
                    self.execute(statement)?;
                }
            }
            Stmt::Var { name, .. } => {
                return Err(self.runtime_error(name, "variables arrive with environments"));
            }
            Stmt::If { .. } | Stmt::While { .. } => {
                return Err(self.runtime_error_at(0, "control flow is not available yet"));
            }
            Stmt::Function(_) | Stmt::Return { .. } | Stmt::Class { .. } => {
                return Err(self.runtime_error_at(0, "this statement is not available yet"));
            }
        }
        Ok(())
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<Value, LoxError> {
        match expr {
            Expr::Literal(literal) => Ok(match literal {
                Literal::Nil => Value::Nil,
                Literal::Bool(value) => Value::Bool(*value),
                Literal::Number(value) => Value::Number(*value),
                Literal::String(value) => Value::String(Rc::from(value.as_str())),
            }),
            Expr::Grouping(inner) => self.evaluate(inner),
            Expr::Unary { operator, right } => {
                let right = self.evaluate(right)?;
                match operator.kind {
                    TokenKind::Bang => Ok(Value::Bool(!right.is_truthy())),
                    TokenKind::Minus => match right {
                        Value::Number(number) => Ok(Value::Number(-number)),
                        _ => Err(self.runtime_error(operator, "operand must be a number")),
                    },
                    _ => Err(self.runtime_error(operator, "unsupported unary operator")),
                }
            }
            Expr::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.evaluate(left)?;
                let right = self.evaluate(right)?;
                self.evaluate_binary(left, operator, right)
            }
            Expr::Variable { name, .. } => Err(self.runtime_error(
                name,
                format!("undefined variable '{}'", name.lexeme),
            )),
            Expr::Assign { name, .. } => Err(self.runtime_error(
                name,
                format!("undefined variable '{}'", name.lexeme),
            )),
            Expr::Logical { operator, .. } => {
                Err(self.runtime_error(operator, "logical operators arrive with control flow"))
            }
            Expr::Call { paren, .. } => {
                Err(self.runtime_error(paren, "can only call functions and classes"))
            }
            Expr::Get { name, .. } => {
                Err(self.runtime_error(name, "only instances have properties"))
            }
            Expr::Set { name, .. } => Err(self.runtime_error(name, "only instances have fields")),
            Expr::This { keyword, .. } => {
                Err(self.runtime_error(keyword, "cannot use 'this' outside a method"))
            }
            Expr::Super { keyword, .. } => {
                Err(self.runtime_error(keyword, "cannot use 'super' outside a class"))
            }
        }
    }

    fn evaluate_binary(
        &self,
        left: Value,
        operator: &Token,
        right: Value,
    ) -> Result<Value, LoxError> {
        match operator.kind {
            TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Slash
            | TokenKind::Greater
            | TokenKind::GreaterEqual
            | TokenKind::Less
            | TokenKind::LessEqual => {
                let (a, b) = match (left, right) {
                    (Value::Number(a), Value::Number(b)) => (a, b),
                    _ => return Err(self.runtime_error(operator, "operands must be numbers")),
                };
                Ok(match operator.kind {
                    TokenKind::Minus => Value::Number(a - b),
                    TokenKind::Star => Value::Number(a * b),
                    TokenKind::Slash => Value::Number(a / b),
                    TokenKind::Greater => Value::Bool(a > b),
                    TokenKind::GreaterEqual => Value::Bool(a >= b),
                    TokenKind::Less => Value::Bool(a < b),
                    TokenKind::LessEqual => Value::Bool(a <= b),
                    _ => unreachable!(),
                })
            }
            TokenKind::Plus => match (left, right) {
                (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
                (Value::String(a), Value::String(b)) => {
                    Ok(Value::String(Rc::from(format!("{a}{b}"))))
                }
                _ => Err(self.runtime_error(
                    operator,
                    "operands must be two numbers or two strings",
                )),
            },
            TokenKind::EqualEqual => Ok(Value::Bool(values_equal(&left, &right))),
            TokenKind::BangEqual => Ok(Value::Bool(!values_equal(&left, &right))),
            _ => Err(self.runtime_error(operator, "unsupported binary operator")),
        }
    }

    fn runtime_error(&self, token: &Token, message: impl Into<String>) -> LoxError {
        self.runtime_error_at(token.line, message)
    }

    fn runtime_error_at(&self, line: usize, message: impl Into<String>) -> LoxError {
        LoxError::Runtime {
            line,
            message: message.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Parser;
    use crate::scanner;

    fn run(source: &str) -> Result<String, LoxError> {
        let tokens = scanner::scan_tokens(source).expect("source should scan");
        let statements = Parser::new(tokens).parse().expect("source should parse");
        let mut interpreter = Interpreter::new();
        interpreter.interpret(&statements)?;
        Ok(interpreter.into_output())
    }

    #[test]
    fn evaluates_arithmetic_with_precedence() {
        assert_eq!(run("print 1 + 2 * 3;").unwrap(), "7\n");
        assert_eq!(run("print (1 + 2) * 3;").unwrap(), "9\n");
    }

    #[test]
    fn evaluates_strings_and_concatenation() {
        assert_eq!(run("print \"hello\" + \", world\";").unwrap(), "hello, world\n");
    }

    #[test]
    fn evaluates_comparisons_and_equality() {
        assert_eq!(run("print 1 < 2;").unwrap(), "true\n");
        assert_eq!(run("print \"a\" == \"a\";").unwrap(), "true\n");
        assert_eq!(run("print \"a\" != \"b\";").unwrap(), "true\n");
    }

    #[test]
    fn evaluates_unary_operators() {
        assert_eq!(run("print !false;").unwrap(), "true\n");
        assert_eq!(run("print -3;").unwrap(), "-3\n");
    }

    #[test]
    fn rejects_mixed_addition() {
        let error = run("print \"a\" + 1;").unwrap_err();
        assert!(error.to_string().contains("two numbers or two strings"));
    }

    #[test]
    fn rejects_unary_minus_on_a_string() {
        let error = run("print -\"a\";").unwrap_err();
        assert!(error.to_string().contains("operand must be a number"));
    }
}
