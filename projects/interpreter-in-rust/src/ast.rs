use std::rc::Rc;

use crate::token::Token;

/// Stable identity for name-bearing expressions. The resolver stores lexical
/// depths by id; the interpreter looks them up without re-walking the tree.
pub type ExprId = usize;

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Nil,
    Bool(bool),
    Number(f64),
    String(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Literal(Literal),
    Grouping(Box<Expr>),
    Unary {
        operator: Token,
        right: Box<Expr>,
    },
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },
    Variable {
        name: Token,
        id: ExprId,
    },
    Assign {
        name: Token,
        value: Box<Expr>,
        id: ExprId,
    },
    Logical {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        paren: Token,
        arguments: Vec<Expr>,
    },
    Get {
        object: Box<Expr>,
        name: Token,
    },
    Set {
        object: Box<Expr>,
        name: Token,
        value: Box<Expr>,
    },
    This {
        keyword: Token,
        id: ExprId,
    },
    Super {
        keyword: Token,
        method: Token,
        id: ExprId,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionDecl {
    pub name: Token,
    pub params: Vec<Token>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Expression(Expr),
    Print(Expr),
    Var {
        name: Token,
        initializer: Option<Expr>,
    },
    Block(Vec<Stmt>),
    If {
        condition: Expr,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
    While {
        condition: Expr,
        body: Box<Stmt>,
    },
    Function(Rc<FunctionDecl>),
    Return {
        keyword: Token,
        value: Option<Expr>,
    },
    Class {
        name: Token,
        superclass: Option<Expr>,
        methods: Vec<Rc<FunctionDecl>>,
    },
}

impl Expr {
    /// A compact S-expression form. It makes precedence and associativity
    /// visible in tests and in the CLI before the evaluator exists.
    pub fn to_sexpr(&self) -> String {
        match self {
            Expr::Literal(literal) => match literal {
                Literal::Nil => "nil".to_string(),
                Literal::Bool(value) => value.to_string(),
                Literal::Number(value) => format!("{value}"),
                Literal::String(value) => format!("\"{value}\""),
            },
            Expr::Grouping(inner) => format!("(group {})", inner.to_sexpr()),
            Expr::Unary { operator, right } => {
                format!("({} {})", operator.lexeme, right.to_sexpr())
            }
            Expr::Binary {
                left,
                operator,
                right,
            } => format!(
                "({} {} {})",
                operator.lexeme,
                left.to_sexpr(),
                right.to_sexpr()
            ),
            Expr::Variable { name, .. } => name.lexeme.clone(),
            Expr::Assign { name, value, .. } => {
                format!("(= {} {})", name.lexeme, value.to_sexpr())
            }
            Expr::Logical {
                left,
                operator,
                right,
            } => format!(
                "({} {} {})",
                operator.lexeme,
                left.to_sexpr(),
                right.to_sexpr()
            ),
            Expr::Call {
                callee, arguments, ..
            } => {
                let mut parts = vec!["call".to_string(), callee.to_sexpr()];
                parts.extend(arguments.iter().map(Expr::to_sexpr));
                format!("({})", parts.join(" "))
            }
            Expr::Get { object, name } => {
                format!("(get {} {})", object.to_sexpr(), name.lexeme)
            }
            Expr::Set {
                object,
                name,
                value,
            } => format!(
                "(set {} {} {})",
                object.to_sexpr(),
                name.lexeme,
                value.to_sexpr()
            ),
            Expr::This { .. } => "this".to_string(),
            Expr::Super { method, .. } => format!("(super {})", method.lexeme),
        }
    }
}

impl Stmt {
    /// A readable S-expression form for tests and the CLI.
    pub fn to_sexpr(&self) -> String {
        match self {
            Stmt::Expression(expr) => expr.to_sexpr(),
            Stmt::Print(expr) => format!("(print {})", expr.to_sexpr()),
            Stmt::Var { name, initializer } => match initializer {
                Some(expr) => format!("(var {} {})", name.lexeme, expr.to_sexpr()),
                None => format!("(var {})", name.lexeme),
            },
            Stmt::Block(statements) => {
                let body = statements
                    .iter()
                    .map(Stmt::to_sexpr)
                    .collect::<Vec<_>>()
                    .join(" ");
                if body.is_empty() {
                    "(block)".to_string()
                } else {
                    format!("(block {body})")
                }
            }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let mut out = format!(
                    "(if {} {}",
                    condition.to_sexpr(),
                    then_branch.to_sexpr()
                );
                if let Some(else_branch) = else_branch {
                    out.push(' ');
                    out.push_str(&else_branch.to_sexpr());
                }
                out.push(')');
                out
            }
            Stmt::While { condition, body } => {
                format!("(while {} {})", condition.to_sexpr(), body.to_sexpr())
            }
            Stmt::Function(decl) => {
                let params = decl
                    .params
                    .iter()
                    .map(|param| param.lexeme.clone())
                    .collect::<Vec<_>>()
                    .join(" ");
                let body = decl
                    .body
                    .iter()
                    .map(Stmt::to_sexpr)
                    .collect::<Vec<_>>()
                    .join(" ");
                format!("(fun {} ({}) {})", decl.name.lexeme, params, body)
            }
            Stmt::Return { value, .. } => match value {
                Some(expr) => format!("(return {})", expr.to_sexpr()),
                None => "(return)".to_string(),
            },
            Stmt::Class {
                name,
                superclass,
                methods,
            } => {
                let mut out = String::from("(class ");
                out.push_str(&name.lexeme);
                if let Some(superclass) = superclass {
                    out.push_str(&format!(" < {}", superclass.to_sexpr()));
                }
                for method in methods {
                    let params = method
                        .params
                        .iter()
                        .map(|param| param.lexeme.clone())
                        .collect::<Vec<_>>()
                        .join(" ");
                    let body = method
                        .body
                        .iter()
                        .map(Stmt::to_sexpr)
                        .collect::<Vec<_>>()
                        .join(" ");
                    out.push_str(&format!(" ({} ({}) {})", method.name.lexeme, params, body));
                }
                out.push(')');
                out
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::TokenKind;

    fn token(kind: TokenKind, lexeme: &str) -> Token {
        Token::new(kind, lexeme, 1)
    }

    #[test]
    fn prints_literals() {
        assert_eq!(Expr::Literal(Literal::Nil).to_sexpr(), "nil");
        assert_eq!(Expr::Literal(Literal::Bool(true)).to_sexpr(), "true");
        assert_eq!(Expr::Literal(Literal::Number(42.0)).to_sexpr(), "42");
        assert_eq!(
            Expr::Literal(Literal::String("hi".into())).to_sexpr(),
            "\"hi\""
        );
    }

    #[test]
    fn prints_binary_trees_with_parentheses() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Literal(Literal::Number(1.0))),
            operator: token(TokenKind::Plus, "+"),
            right: Box::new(Expr::Binary {
                left: Box::new(Expr::Literal(Literal::Number(2.0))),
                operator: token(TokenKind::Star, "*"),
                right: Box::new(Expr::Literal(Literal::Number(3.0))),
            }),
        };
        assert_eq!(expr.to_sexpr(), "(+ 1 (* 2 3))");
    }

    #[test]
    fn prints_grouping_unary_and_logical() {
        let group = Expr::Grouping(Box::new(Expr::Unary {
            operator: token(TokenKind::Minus, "-"),
            right: Box::new(Expr::Literal(Literal::Number(4.0))),
        }));
        assert_eq!(group.to_sexpr(), "(group (- 4))");

        let logical = Expr::Logical {
            left: Box::new(Expr::Literal(Literal::Bool(true))),
            operator: token(TokenKind::Or, "or"),
            right: Box::new(Expr::Literal(Literal::Bool(false))),
        };
        assert_eq!(logical.to_sexpr(), "(or true false)");
    }

    #[test]
    fn prints_calls_and_properties() {
        let call = Expr::Call {
            callee: Box::new(Expr::Variable {
                name: token(TokenKind::Identifier, "fib"),
                id: 1,
            }),
            paren: token(TokenKind::RightParen, ")"),
            arguments: vec![Expr::Literal(Literal::Number(10.0))],
        };
        assert_eq!(call.to_sexpr(), "(call fib 10)");

        let get = Expr::Get {
            object: Box::new(Expr::Variable {
                name: token(TokenKind::Identifier, "dog"),
                id: 2,
            }),
            name: token(TokenKind::Identifier, "name"),
        };
        assert_eq!(get.to_sexpr(), "(get dog name)");
    }
}
