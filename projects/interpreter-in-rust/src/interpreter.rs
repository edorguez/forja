use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::{Expr, Literal, Stmt};
use crate::environment::{EnvRef, Environment};
use crate::error::LoxError;
use crate::token::{Token, TokenKind};
use crate::value::{LoxClass, LoxFunction, LoxInstance, NativeFunction, Value, values_equal};

/// How a statement finished. `Return` unwinds until a function body catches it.
enum Flow {
    Normal,
    Return(Value),
}

/// Walks the AST and produces values.
pub struct Interpreter {
    globals: EnvRef,
    environment: EnvRef,
    locals: HashMap<usize, usize>,
    output: String,
}

impl Interpreter {
    pub fn new() -> Self {
        Self::with_locals(HashMap::new())
    }

    pub fn with_locals(locals: HashMap<usize, usize>) -> Self {
        let globals = Environment::new(None);
        globals.borrow_mut().define(
            "clock",
            Value::Native(Rc::new(NativeFunction {
                name: "clock",
                arity: 0,
                function: clock,
            })),
        );

        Self {
            environment: globals.clone(),
            globals,
            locals,
            output: String::new(),
        }
    }

    pub fn interpret(&mut self, statements: &[Stmt]) -> Result<(), LoxError> {
        for statement in statements {
            if let Flow::Return(_) = self.execute(statement)? {
                return Err(self.runtime_error_at(0, "cannot return from top level"));
            }
        }
        Ok(())
    }

    pub fn into_output(self) -> String {
        self.output
    }

    fn execute(&mut self, statement: &Stmt) -> Result<Flow, LoxError> {
        match statement {
            Stmt::Expression(expr) => {
                self.evaluate(expr)?;
                Ok(Flow::Normal)
            }
            Stmt::Print(expr) => {
                let value = self.evaluate(expr)?;
                self.output.push_str(&format!("{value}\n"));
                Ok(Flow::Normal)
            }
            Stmt::Block(statements) => {
                let previous = self.environment.clone();
                self.environment = Environment::new(Some(previous.clone()));

                let mut flow = Flow::Normal;
                for statement in statements {
                    match self.execute(statement) {
                        Ok(Flow::Normal) => {}
                        Ok(returned @ Flow::Return(_)) => {
                            flow = returned;
                            break;
                        }
                        Err(error) => {
                            self.environment = previous;
                            return Err(error);
                        }
                    }
                }

                self.environment = previous;
                Ok(flow)
            }
            Stmt::Var { name, initializer } => {
                let value = match initializer {
                    Some(expr) => self.evaluate(expr)?,
                    None => Value::Nil,
                };
                self.environment.borrow_mut().define(&name.lexeme, value);
                Ok(Flow::Normal)
            }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                if self.evaluate(condition)?.is_truthy() {
                    self.execute(then_branch)
                } else if let Some(else_branch) = else_branch {
                    self.execute(else_branch)
                } else {
                    Ok(Flow::Normal)
                }
            }
            Stmt::While { condition, body } => {
                while self.evaluate(condition)?.is_truthy() {
                    if let Flow::Return(value) = self.execute(body)? {
                        return Ok(Flow::Return(value));
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Function(declaration) => {
                let function = LoxFunction {
                    declaration: declaration.clone(),
                    closure: self.environment.clone(),
                    is_initializer: false,
                };
                self.environment.borrow_mut().define(
                    &declaration.name.lexeme,
                    Value::Function(Rc::new(function)),
                );
                Ok(Flow::Normal)
            }
            Stmt::Return { value, .. } => {
                let value = match value {
                    Some(expr) => self.evaluate(expr)?,
                    None => Value::Nil,
                };
                Ok(Flow::Return(value))
            }
            Stmt::Class {
                name,
                superclass,
                methods,
            } => {
                let superclass = match superclass {
                    Some(expr) => match self.evaluate(expr)? {
                        Value::Class(class) => Some(class),
                        _ => {
                            return Err(self.runtime_error(name, "superclass must be a class"));
                        }
                    },
                    None => None,
                };

                let previous = self.environment.clone();
                if let Some(superclass) = &superclass {
                    let with_super = Environment::new(Some(previous.clone()));
                    with_super
                        .borrow_mut()
                        .define("super", Value::Class(superclass.clone()));
                    self.environment = with_super;
                }

                let mut method_map = HashMap::new();
                for method in methods {
                    let function = LoxFunction {
                        declaration: method.clone(),
                        closure: self.environment.clone(),
                        is_initializer: method.name.lexeme == "init",
                    };
                    method_map.insert(method.name.lexeme.clone(), Rc::new(function));
                }

                self.environment = previous.clone();

                let class = Rc::new(LoxClass {
                    name: name.lexeme.clone(),
                    superclass,
                    methods: method_map,
                });
                previous
                    .borrow_mut()
                    .define(&name.lexeme, Value::Class(class));
                Ok(Flow::Normal)
            }
        }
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
            Expr::Variable { name, id } => {
                let found = match self.locals.get(id).copied() {
                    Some(distance) => self.environment.borrow().get_at(distance, &name.lexeme),
                    None => self.globals.borrow().get(&name.lexeme),
                };
                match found {
                    Some(value) => Ok(value),
                    None => Err(self.runtime_error(
                        name,
                        format!("undefined variable '{}'", name.lexeme),
                    )),
                }
            }
            Expr::Assign { name, value, id } => {
                let value = self.evaluate(value)?;
                let assigned = match self.locals.get(id).copied() {
                    Some(distance) => {
                        self.environment
                            .borrow_mut()
                            .assign_at(distance, &name.lexeme, value.clone());
                        true
                    }
                    None => self.globals.borrow_mut().assign(&name.lexeme, value.clone()),
                };
                if assigned {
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
            Expr::Call {
                callee,
                paren,
                arguments,
            } => {
                let callee = self.evaluate(callee)?;
                let mut values = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    values.push(self.evaluate(argument)?);
                }
                self.call_value(callee, paren, values)
            }
            Expr::Get { object, name } => {
                let object = self.evaluate(object)?;
                match object {
                    Value::Instance(instance) => {
                        let field = instance.borrow().fields.get(&name.lexeme).cloned();
                        if let Some(value) = field {
                            return Ok(value);
                        }

                        let method = instance.borrow().class.find_method(&name.lexeme);
                        match method {
                            Some(method) => Ok(Value::Function(Rc::new(method.bind(&instance)))),
                            None => Err(self.runtime_error(
                                name,
                                format!("undefined property '{}'", name.lexeme),
                            )),
                        }
                    }
                    _ => Err(self.runtime_error(name, "only instances have properties")),
                }
            }
            Expr::Set {
                object,
                name,
                value,
            } => {
                let object = self.evaluate(object)?;
                let value = self.evaluate(value)?;
                match object {
                    Value::Instance(instance) => {
                        instance
                            .borrow_mut()
                            .fields
                            .insert(name.lexeme.clone(), value.clone());
                        Ok(value)
                    }
                    _ => Err(self.runtime_error(name, "only instances have fields")),
                }
            }
            Expr::This { keyword, id } => {
                let distance = self.locals.get(id).copied();
                match distance {
                    Some(distance) => {
                        match self.environment.borrow().get_at(distance, "this") {
                            Some(value) => Ok(value),
                            None => Err(self.runtime_error(
                                keyword,
                                "cannot use 'this' outside a method",
                            )),
                        }
                    }
                    None => Err(self.runtime_error(keyword, "cannot use 'this' outside a method")),
                }
            }
            Expr::Super {
                keyword,
                method,
                id,
            } => {
                let distance = self.locals.get(id).copied();
                let (superclass, instance) = match distance {
                    Some(distance) => (
                        self.environment.borrow().get_at(distance, "super"),
                        self.environment.borrow().get_at(distance - 1, "this"),
                    ),
                    None => (None, None),
                };

                match (superclass, instance) {
                    (Some(Value::Class(superclass)), Some(Value::Instance(instance))) => {
                        match superclass.find_method(&method.lexeme) {
                            Some(found) => Ok(Value::Function(Rc::new(found.bind(&instance)))),
                            None => Err(self.runtime_error(
                                method,
                                format!("undefined property '{}'", method.lexeme),
                            )),
                        }
                    }
                    _ => Err(self.runtime_error(keyword, "cannot use 'super' outside a class")),
                }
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

    fn call_value(
        &mut self,
        callee: Value,
        paren: &Token,
        arguments: Vec<Value>,
    ) -> Result<Value, LoxError> {
        match callee {
            Value::Function(function) => self.call_function(&function, paren, arguments),
            Value::Native(native) => {
                if arguments.len() != native.arity {
                    return Err(self.arity_error(paren, native.arity, arguments.len()));
                }
                (native.function)(&arguments).map_err(|message| self.runtime_error(paren, message))
            }
            Value::Class(class) => {
                let instance = Rc::new(RefCell::new(LoxInstance {
                    class: class.clone(),
                    fields: HashMap::new(),
                }));

                if let Some(initializer) = class.find_method("init") {
                    let initializer = Rc::new(initializer.bind(&instance));
                    self.call_function(&initializer, paren, arguments)?;
                } else if !arguments.is_empty() {
                    return Err(self.arity_error(paren, 0, arguments.len()));
                }

                Ok(Value::Instance(instance))
            }
            _ => Err(self.runtime_error(paren, "can only call functions and classes")),
        }
    }

    fn call_function(
        &mut self,
        function: &Rc<LoxFunction>,
        paren: &Token,
        arguments: Vec<Value>,
    ) -> Result<Value, LoxError> {
        let arity = function.declaration.params.len();
        if arguments.len() != arity {
            return Err(self.arity_error(paren, arity, arguments.len()));
        }

        let environment = Environment::new(Some(function.closure.clone()));
        for (param, argument) in function.declaration.params.iter().zip(arguments) {
            environment.borrow_mut().define(&param.lexeme, argument);
        }

        let previous = self.environment.clone();
        self.environment = environment;

        let initializer_instance = if function.is_initializer {
            function.closure.borrow().get("this")
        } else {
            None
        };

        let mut result = Ok(Value::Nil);
        for statement in &function.declaration.body {
            match self.execute(statement) {
                Ok(Flow::Normal) => {}
                Ok(Flow::Return(value)) => {
                    result = Ok(value);
                    break;
                }
                Err(error) => {
                    result = Err(error);
                    break;
                }
            }
        }

        self.environment = previous;

        match result {
            Ok(_) if function.is_initializer => Ok(initializer_instance.unwrap_or(Value::Nil)),
            other => other,
        }
    }

    fn arity_error(&self, token: &Token, expected: usize, got: usize) -> LoxError {
        self.runtime_error(token, format!("expected {expected} arguments but got {got}"))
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

fn clock(_: &[Value]) -> Result<Value, String> {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0);
    Ok(Value::Number(seconds))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Parser;
    use crate::scanner;

    fn run(source: &str) -> Result<String, LoxError> {
        let tokens = scanner::scan_tokens(source).expect("source should scan");
        let statements = Parser::new(tokens).parse().expect("source should parse");
        let locals = crate::resolver::Resolver::new().resolve(&statements)?;
        let mut interpreter = Interpreter::with_locals(locals);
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
        assert_eq!(
            run("print \"hello\" + \", world\";").unwrap(),
            "hello, world\n"
        );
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
        assert_eq!(run("var a = 1; a = a + 1; print a;").unwrap(), "2\n");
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

    #[test]
    fn calls_functions() {
        assert_eq!(
            run("fun add(a, b) { return a + b; } print add(1, 2);").unwrap(),
            "3\n"
        );
    }

    #[test]
    fn recursion_works() {
        let source = r#"
fun fib(n) {
  if (n < 2) return n;
  return fib(n - 1) + fib(n - 2);
}
print fib(10);
"#;
        assert_eq!(run(source).unwrap(), "55\n");
    }

    #[test]
    fn return_without_a_value_is_nil() {
        assert_eq!(run("fun f() { return; } print f();").unwrap(), "nil\n");
    }

    #[test]
    fn native_clock_returns_a_number() {
        assert_eq!(run("print clock() > 0;").unwrap(), "true\n");
    }

    #[test]
    fn reports_arity_errors() {
        let error = run("fun f(a) {} f(1, 2);").unwrap_err();
        assert!(error.to_string().contains("expected 1 arguments but got 2"));
    }

    #[test]
    fn functions_are_values() {
        assert_eq!(
            run("fun f() { return 1; } var g = f; print g();").unwrap(),
            "1\n"
        );
    }

    #[test]
    fn closures_capture_their_environment() {
        let source = r#"
fun makeCounter() {
  var count = 0;
  fun increment() {
    count = count + 1;
    return count;
  }
  return increment;
}
var counter = makeCounter();
print counter();
print counter();
"#;
        assert_eq!(run(source).unwrap(), "1\n2\n");
    }

    #[test]
    fn each_closure_has_its_own_state() {
        let source = r#"
fun makeCounter() {
  var count = 0;
  fun increment() {
    count = count + 1;
    return count;
  }
  return increment;
}
var first = makeCounter();
var second = makeCounter();
print first();
print first();
print second();
"#;
        assert_eq!(run(source).unwrap(), "1\n2\n1\n");
    }

    #[test]
    fn closures_read_outer_locals() {
        let source = r#"
fun outer() {
  var x = "captured";
  fun inner() { return x; }
  return inner;
}
print outer()();
"#;
        assert_eq!(run(source).unwrap(), "captured\n");
    }

    #[test]
    fn resolves_variables_lexically() {
        let source = r#"
var a = "global";
{
  fun showA() { print a; }
  showA();
  var a = "block";
  showA();
}
"#;
        assert_eq!(run(source).unwrap(), "global\nglobal\n");
    }

    #[test]
    fn creates_instances_and_reads_fields() {
        assert_eq!(
            run("class Foo {} var f = Foo(); f.bar = 1; print f.bar;").unwrap(),
            "1\n"
        );
    }

    #[test]
    fn prints_classes_and_instances() {
        assert_eq!(
            run("class Foo {} print Foo; print Foo();").unwrap(),
            "Foo\nFoo instance\n"
        );
    }

    #[test]
    fn reports_unknown_properties() {
        let error = run("class Foo {} print Foo().missing;").unwrap_err();
        assert!(error.to_string().contains("undefined property 'missing'"));
    }

    #[test]
    fn rejects_fields_on_non_instances() {
        let error = run("var a = 1; a.b = 2;").unwrap_err();
        assert!(error.to_string().contains("only instances have fields"));
    }

    #[test]
    fn classes_without_initializers_take_no_arguments() {
        let error = run("class Foo {} Foo(1);").unwrap_err();
        assert!(error.to_string().contains("expected 0 arguments but got 1"));
    }

    #[test]
    fn calls_methods() {
        assert_eq!(
            run("class Foo { bar() { return 2; } } print Foo().bar();").unwrap(),
            "2\n"
        );
    }

    #[test]
    fn this_refers_to_the_instance() {
        assert_eq!(
            run("class Foo { who() { return this; } } print Foo().who();").unwrap(),
            "Foo instance\n"
        );
    }

    #[test]
    fn methods_read_fields_through_this() {
        let source = r#"
class Foo {
  set() { this.x = 1; }
  get() { return this.x; }
}
var f = Foo();
f.set();
print f.get();
"#;
        assert_eq!(run(source).unwrap(), "1\n");
    }

    #[test]
    fn initializers_set_fields() {
        let source = r#"
class Point {
  init(x, y) {
    this.x = x;
    this.y = y;
  }
  sum() { return this.x + this.y; }
}
var p = Point(2, 3);
print p.sum();
print p.x;
"#;
        assert_eq!(run(source).unwrap(), "5\n2\n");
    }

    #[test]
    fn initializers_return_the_instance() {
        assert_eq!(
            run("class Foo { init() { this.x = 1; } } print Foo();").unwrap(),
            "Foo instance\n"
        );
    }

    #[test]
    fn initializers_require_arity() {
        let error = run("class Point { init(x) {} } Point();").unwrap_err();
        assert!(error.to_string().contains("expected 1 arguments but got 0"));
    }

    #[test]
    fn initializers_cannot_return_a_value() {
        let error = run("class Foo { init() { return 1; } }").unwrap_err();
        assert!(error.to_string().contains("can't return a value"));
    }

    #[test]
    fn inherits_methods() {
        let source = r#"
class Animal { speak() { return "..."; } }
class Dog < Animal {}
print Dog().speak();
"#;
        assert_eq!(run(source).unwrap(), "...\n");
    }

    #[test]
    fn overrides_methods() {
        let source = r#"
class Animal { speak() { return "..."; } }
class Dog < Animal { speak() { return "Woof"; } }
print Dog().speak();
"#;
        assert_eq!(run(source).unwrap(), "Woof\n");
    }

    #[test]
    fn super_calls_the_parent_method() {
        let source = r#"
class A { method() { return "A"; } }
class B < A {
  method() { return super.method() + "B"; }
}
print B().method();
"#;
        assert_eq!(run(source).unwrap(), "AB\n");
    }

    #[test]
    fn subclasses_inherit_initializers() {
        let source = r#"
class A { init(x) { this.x = x; } }
class B < A {}
print B(3).x;
"#;
        assert_eq!(run(source).unwrap(), "3\n");
    }

    #[test]
    fn rejects_a_non_class_superclass() {
        let error = run("var a = 1; class B < a {}").unwrap_err();
        assert!(error.to_string().contains("superclass must be a class"));
    }

    #[test]
    fn super_outside_a_subclass_is_a_resolve_error() {
        let error = run("class A { m() { return super.m(); } }").unwrap_err();
        assert!(error.to_string().contains("no superclass"));
    }
}
