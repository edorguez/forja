# Checkpoints — Build an Interpreter in Rust

| Tag | Test command | Result | Teaches | Public surface |
|---|---|---|---|---|
| interp-ch-01-skeleton | cargo test | 1 passed | CLI + REPL plumbing | `src/main.rs`, `src/lib.rs`, `run`, `LoxError` |
| interp-ch-02-tokens | cargo test | 5 passed | token vocabulary + derives | `src/token.rs`, `Token`, `TokenKind` |
| interp-ch-03-scanner | cargo test | 10 passed | characters → tokens | `src/scanner.rs`, `Scanner`, `scan_tokens` |
| interp-ch-04-identifiers | cargo test | 13 passed | maximal munch + keywords | `src/scanner.rs`, `TokenKind::keyword`, `identifier` |
| interp-ch-05-literals | cargo test | 19 passed | numbers, strings, comments | `src/scanner.rs`, `number`, `string`, `slash` |
| interp-ch-06-scanner-tests | cargo test | 22 passed | full-program scan + errors | `src/scanner.rs`, `scan_tokens` |
| interp-ch-07-ast | cargo test | 26 passed | AST + Box + printer | `src/ast.rs`, `Expr`, `Stmt`, `FunctionDecl` |
| interp-ch-08-expressions | cargo test | 33 passed | recursive descent: primary/unary/factor | `src/parser.rs`, `Parser`, `parse_expression` |
| interp-ch-09-precedence | cargo test | 37 passed | equality, comparison, term, factor | `src/parser.rs`, `equality`, `comparison`, `term` |
| interp-ch-10-statements | cargo test | 41 passed | var, print, blocks, expression statements | `src/parser.rs`, `declaration`, `statement`, `block` |
| interp-ch-11-assignment | cargo test | 45 passed | assignment + target validation | `src/parser.rs`, `assignment`, `Expr::Assign` |
| interp-ch-12-evaluator | cargo test | 52 unit + 1 golden | values + tree-walk evaluator | `src/value.rs`, `src/interpreter.rs`, `Value`, `Interpreter` |
| interp-ch-13-environments | cargo test | 58 unit + 4 golden | lexical environments + assignment | `src/environment.rs`, `Environment`, `EnvRef` |
| interp-ch-14-control-flow | cargo test | 67 unit + 5 golden | if/while/for + short-circuit logic | `src/parser.rs`, `if_statement`, `while_statement`, `for_statement` |
| interp-ch-15-functions | cargo test | 76 unit + 6 golden | functions, calls, return, native clock | `src/interpreter.rs`, `LoxFunction`, `Flow` |
| interp-ch-16-closures | cargo test | 79 unit + 7 golden | captured environments | `src/interpreter.rs`, `LoxFunction.closure` |
| interp-ch-17-resolver | cargo test | 85 unit + 8 golden | lexical depths + early binding | `src/resolver.rs`, `Resolver`, `locals` |
| interp-ch-18-classes | cargo test | 93 unit + 9 golden | class values, instances, fields | `src/interpreter.rs`, `LoxClass`, `LoxInstance` |
| interp-ch-19-methods | cargo test | 97 unit + 10 golden | methods, `this`, bound calls | `src/interpreter.rs`, `LoxFunction::bind`, `find_method` |
| interp-ch-20-initializers | cargo test | 101 unit + 11 golden | `init`, constructor arity, implicit return | `src/interpreter.rs`, `call_value`, `is_initializer` |
| interp-ch-21-inheritance | cargo test | 109 unit + 12 golden | single inheritance + `super` | `src/interpreter.rs`, `LoxClass::find_method`, `Expr::Super` |
| interp-ch-22-final | cargo test | 109 unit + 12 golden + 5 CLI | examples, error paths, macro test harness | `examples/`, `tests/golden.rs`, `tests/errors.rs` |
