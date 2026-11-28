use std::rc::Rc;

use crate::ast::{Expr, Literal, Stmt};
use crate::environment::{EnvRef, Environment};
use crate::error::LoxError;
use crate::token::{Token, TokenKind};
use crate::value::{Value, values_equal};

/// Walks the AST and produces values.
pub struct Interpreter {
    environment: EnvRef,
    output: String,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            environment: Environment::new(None),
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
                let previous = self.environment.clone();
                self.environment = Environment::new(Some(previous.clone()));
                let result = statements
                    .iter()
                    .try_for_each(|statement| self.execute(statement));
                self.environment = previous;
                result?;
            }
            Stmt::Var { name, initializer } => {
                let value = match initializer {
                    Some(expr) => self.evaluate(expr)?,
                    None => Value::Nil,
                };
                self.environment.borrow_mut().define(&name.lexeme, value);
            }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                if self.evaluate(condition)?.is_truthy() {
                    self.execute(then_branch)?;
                } else if let Some(else_branch) = else_branch {
                    self.execute(else_branch)?;
                }
            }
            Stmt::While { condition, body } => {
                while self.evaluate(condition)?.is_truthy() {
                    self.execute(body)?;
                }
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
            Expr::Variable { name, .. } => {
                let found = self.environment.borrow().get(&name.lexeme);
                match found {
                    Some(value) => Ok(value),
                    None => Err(self.runtime_error(
                        name,
                        format!("undefined variable '{}'", name.lexeme),
                    )),
                }
            }
            Expr::Assign { name, value, .. } => {
                let value = self.evaluate(value)?;
                if self
                    .environment
                    .borrow_mut()
                    .assign(&name.lexeme, value.clone())
                {
                    Ok(value)
                } else {
                    Err(self.runtime_error(
                        name,
                        format!("undefined variable '{}'", name.lexeme),
                    ))
                }
            }
            Expr::Logical {
                left,
                operator,
                right,
            } => {
                let left = self.evaluate(left)?;
                let short_circuits = match operator.kind {
                    TokenKind::Or => left.is_truthy(),
                    TokenKind::And => !left.is_truthy(),
                    _ => false,
                };
                if short_circuits {
                    Ok(left)
                } else {
                    self.evaluate(right)
                }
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

    #[test]
    fn defines_and_reads_variables() {
        assert_eq!(run("var a = 1; print a;").unwrap(), "1\n");
    }

    #[test]
    fn assigns_existing_variables() {
        assert_eq!(
            run("var a = 1; a = a + 1; print a;").unwrap(),
            "2\n"
        );
    }

    #[test]
    fn blocks_shadow_and_restore() {
        let source = r#"
var a = "global";
{
  var a = "block";
  print a;
}
print a;
"#;
        assert_eq!(run(source).unwrap(), "block\nglobal\n");
    }

    #[test]
    fn uninitialized_variables_are_nil() {
        assert_eq!(run("var a; print a;").unwrap(), "nil\n");
    }

    #[test]
    fn rejects_undefined_variables() {
        let error = run("print missing;").unwrap_err();
        assert!(error.to_string().contains("undefined variable 'missing'"));
    }

    #[test]
    fn rejects_assignment_to_undefined_variables() {
        let error = run("missing = 1;").unwrap_err();
        assert!(error.to_string().contains("undefined variable 'missing'"));
    }

    #[test]
    fn executes_if_else() {
        assert_eq!(
            run("if (true) print \"yes\"; else print \"no\";").unwrap(),
            "yes\n"
        );
        assert_eq!(
            run("if (false) print \"yes\"; else print \"no\";").unwrap(),
            "no\n"
        );
    }

    #[test]
    fn executes_while_loops() {
        let source = r#"
var i = 0;
while (i < 3) {
  print i;
  i = i + 1;
}
"#;
        assert_eq!(run(source).unwrap(), "0\n1\n2\n");
    }

    #[test]
    fn executes_for_loops() {
        let source = r#"
var sum = 0;
for (var i = 1; i <= 5; i = i + 1) {
  sum = sum + i;
}
print sum;
"#;
        assert_eq!(run(source).unwrap(), "15\n");
    }

    #[test]
    fn logical_operators_short_circuit() {
        assert_eq!(run("print true or missing;").unwrap(), "true\n");
        assert_eq!(run("print false and missing;").unwrap(), "false\n");
    }

    #[test]
    fn zero_is_truthy() {
        assert_eq!(run("if (0) print \"truthy\";").unwrap(), "truthy\n");
    }
}
