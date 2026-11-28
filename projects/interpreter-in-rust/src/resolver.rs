use std::collections::HashMap;

use crate::ast::{Expr, FunctionDecl, Stmt};
use crate::error::LoxError;
use crate::token::Token;

#[derive(Clone, Copy, PartialEq)]
enum FunctionType {
    None,
    Function,
    Initializer,
}

#[derive(Clone, Copy, PartialEq)]
enum ClassType {
    None,
    Class,
    Subclass,
}

/// Computes lexical depths for every name-bearing expression. The interpreter
/// uses those depths instead of walking environments by name at runtime.
pub struct Resolver {
    scopes: Vec<HashMap<String, bool>>,
    locals: HashMap<usize, usize>,
    current_function: FunctionType,
    current_class: ClassType,
}

impl Resolver {
    pub fn new() -> Self {
        Self {
            scopes: Vec::new(),
            locals: HashMap::new(),
            current_function: FunctionType::None,
            current_class: ClassType::None,
        }
    }

    pub fn resolve(mut self, statements: &[Stmt]) -> Result<HashMap<usize, usize>, LoxError> {
        for statement in statements {
            self.resolve_stmt(statement)?;
        }
        Ok(self.locals)
    }

    fn resolve_stmt(&mut self, statement: &Stmt) -> Result<(), LoxError> {
        match statement {
            Stmt::Expression(expr) => self.resolve_expr(expr),
            Stmt::Print(expr) => self.resolve_expr(expr),
            Stmt::Var { name, initializer } => {
                self.declare(name)?;
                if let Some(initializer) = initializer {
                    self.resolve_expr(initializer)?;
                }
                self.define(name);
                Ok(())
            }
            Stmt::Block(statements) => {
                self.begin_scope();
                let result = statements
                    .iter()
                    .try_for_each(|statement| self.resolve_stmt(statement));
                self.end_scope();
                result
            }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.resolve_expr(condition)?;
                self.resolve_stmt(then_branch)?;
                if let Some(else_branch) = else_branch {
                    self.resolve_stmt(else_branch)?;
                }
                Ok(())
            }
            Stmt::While { condition, body } => {
                self.resolve_expr(condition)?;
                self.resolve_stmt(body)
            }
            Stmt::Function(declaration) => {
                self.declare(&declaration.name)?;
                self.define(&declaration.name);
                self.resolve_function(declaration, FunctionType::Function)
            }
            Stmt::Return { keyword, value } => {
                if self.current_function == FunctionType::None {
                    return Err(self.error(keyword, "can't return from top-level code"));
                }
                if let Some(value) = value {
                    if self.current_function == FunctionType::Initializer {
                        return Err(self.error(
                            keyword,
                            "can't return a value from an initializer",
                        ));
                    }
                    self.resolve_expr(value)?;
                }
                Ok(())
            }
            Stmt::Class {
                name,
                superclass,
                methods,
            } => {
                let enclosing = self.current_class;
                self.current_class = ClassType::Class;

                self.declare(name)?;
                self.define(name);

                if let Some(superclass) = superclass {
                    self.current_class = ClassType::Subclass;
                    self.resolve_expr(superclass)?;
                }

                if superclass.is_some() {
                    self.begin_scope();
                    self.scopes
                        .last_mut()
                        .expect("scope was just pushed")
                        .insert("super".to_string(), true);
                }

                self.begin_scope();
                self.scopes
                    .last_mut()
                    .expect("scope was just pushed")
                    .insert("this".to_string(), true);

                for method in methods {
                    let kind = if method.name.lexeme == "init" {
                        FunctionType::Initializer
                    } else {
                        FunctionType::Function
                    };
                    self.resolve_function(method, kind)?;
                }

                self.end_scope();
                if superclass.is_some() {
                    self.end_scope();
                }
                self.current_class = enclosing;
                Ok(())
            }
        }
    }

    fn resolve_function(
        &mut self,
        declaration: &FunctionDecl,
        kind: FunctionType,
    ) -> Result<(), LoxError> {
        let enclosing = self.current_function;
        self.current_function = kind;

        self.begin_scope();
        for param in &declaration.params {
            self.declare(param)?;
            self.define(param);
        }
        let result = declaration
            .body
            .iter()
            .try_for_each(|statement| self.resolve_stmt(statement));
        self.end_scope();

        self.current_function = enclosing;
        result
    }

    fn resolve_expr(&mut self, expr: &Expr) -> Result<(), LoxError> {
        match expr {
            Expr::Literal(_) => Ok(()),
            Expr::Grouping(inner) => self.resolve_expr(inner),
            Expr::Unary { right, .. } => self.resolve_expr(right),
            Expr::Binary { left, right, .. } | Expr::Logical { left, right, .. } => {
                self.resolve_expr(left)?;
                self.resolve_expr(right)
            }
            Expr::Variable { name, id } => {
                if let Some(scope) = self.scopes.last()
                    && scope.get(&name.lexeme) == Some(&false)
                {
                    return Err(self.error(
                        name,
                        "can't read local variable in its own initializer",
                    ));
                }
                self.resolve_local(name, *id);
                Ok(())
            }
            Expr::Assign { name, value, id } => {
                self.resolve_expr(value)?;
                self.resolve_local(name, *id);
                Ok(())
            }
            Expr::Call {
                callee, arguments, ..
            } => {
                self.resolve_expr(callee)?;
                for argument in arguments {
                    self.resolve_expr(argument)?;
                }
                Ok(())
            }
            Expr::Get { object, .. } => self.resolve_expr(object),
            Expr::Set { object, value, .. } => {
                self.resolve_expr(value)?;
                self.resolve_expr(object)
            }
            Expr::This { keyword, id } => {
                if self.current_class == ClassType::None {
                    return Err(self.error(keyword, "can't use 'this' outside of a class"));
                }
                self.resolve_local(keyword, *id);
                Ok(())
            }
            Expr::Super { keyword, id, .. } => {
                if self.current_class == ClassType::None {
                    return Err(self.error(keyword, "can't use 'super' outside of a class"));
                }
                if self.current_class != ClassType::Subclass {
                    return Err(self.error(
                        keyword,
                        "can't use 'super' in a class with no superclass",
                    ));
                }
                self.resolve_local(keyword, *id);
                Ok(())
            }
        }
    }

    fn resolve_local(&mut self, name: &Token, id: usize) {
        for (distance, scope) in self.scopes.iter().rev().enumerate() {
            if scope.contains_key(&name.lexeme) {
                self.locals.insert(id, distance);
                return;
            }
        }
    }

    fn begin_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn end_scope(&mut self) {
        self.scopes.pop();
    }

    fn declare(&mut self, name: &Token) -> Result<(), LoxError> {
        if let Some(scope) = self.scopes.last_mut() {
            if scope.contains_key(&name.lexeme) {
                return Err(self.error(name, "already a variable with this name in this scope"));
            }
            scope.insert(name.lexeme.clone(), false);
        }
        Ok(())
    }

    fn define(&mut self, name: &Token) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.lexeme.clone(), true);
        }
    }

    fn error(&self, token: &Token, message: &str) -> LoxError {
        LoxError::Resolve {
            line: token.line,
            message: message.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Parser;
    use crate::scanner;

    fn resolve(source: &str) -> Result<HashMap<usize, usize>, LoxError> {
        let tokens = scanner::scan_tokens(source).expect("source should scan");
        let statements = Parser::new(tokens).parse().expect("source should parse");
        Resolver::new().resolve(&statements)
    }

    #[test]
    fn resolves_a_valid_scope() {
        assert!(resolve("var a = 1; { var b = 2; print b; }").is_ok());
    }

    #[test]
    fn rejects_duplicate_local_declarations() {
        let error = resolve("{ var a = 1; var a = 2; }").unwrap_err();
        assert!(error.to_string().contains("already a variable"));
    }

    #[test]
    fn rejects_self_reference_in_an_initializer() {
        let error = resolve("{ var a = a; }").unwrap_err();
        assert!(error.to_string().contains("its own initializer"));
    }

    #[test]
    fn rejects_return_at_the_top_level() {
        let error = resolve("return 1;").unwrap_err();
        assert!(error.to_string().contains("top-level code"));
    }

    #[test]
    fn records_depths_for_locals() {
        let locals = resolve("{ var a = 1; print a; }").unwrap();
        assert_eq!(locals.len(), 1);
        assert_eq!(locals.values().next(), Some(&0));
    }
}
