# Blueprint — Build an Interpreter in Rust

- **Status:** awaiting approval (Gate B)
- **Source:** `docs/courses/interpreter-in-rust/interview.md` (confirmed)
- **Slug:** `interpreter-in-rust`
- **Checkpoint prefix:** `interp-ch-`
- **Project:** `projects/interpreter-in-rust` (binary `lox`)
- **Test command:** `cargo test`
- **Estimate:** 22 lessons, ~14–16 guided hours

## Arc

A Lox-like language built in two halves that meet in the middle: the front end turns text into an AST, the back end walks the AST and produces values. The course ends with classes, inheritance, closures, a REPL, and a golden-test suite that proves the language actually runs.

Rust idioms arrive when the project needs them: modules for the crate layout, `Box` for the AST, `Rc<RefCell<_>>` for environments and instances, derives + `thiserror` + one `macro_rules!` for real boilerplate.

## Modules

1. **Getting started** — the pipeline and the project skeleton
2. **Scanning** — characters into tokens
3. **Parsing** — tokens into an AST
4. **Evaluating** — the tree-walk and the runtime
5. **Classes** — objects, inheritance, and `super`
6. **Proof** — errors, REPL, golden tests, final demo

## Lesson plan

| # | Lesson | Module | Concept | Checkpoint | Min | Test | Visual |
|---|---|---|---|---|---|---|---|
| 1 | A Language in a Weekend | getting-started | pipeline + CLI skeleton | interp-ch-01-skeleton | 30 | cargo test | end-to-end pipeline |
| 2 | The Shape of a Token | getting-started | token type + derives | interp-ch-02-tokens | 25 | cargo test | token anatomy |
| 3 | The Scanner Walks the Source | scanning | chars → tokens | interp-ch-03-scanner | 30 | cargo test | scanner state machine |
| 4 | Identifiers and Keywords | scanning | maximal munch + lookup | interp-ch-04-identifiers | 30 | cargo test | keyword lookup |
| 5 | Numbers, Strings, Comments | scanning | literals + line counting | interp-ch-05-literals | 35 | cargo test | literal families |
| 6 | A Token Stream You Can Trust | scanning | scanner errors + tests | interp-ch-06-scanner-tests | 30 | cargo test | error path |
| 7 | The AST Is a Tree of Intent | parsing | `Expr` + `Box` + printer | interp-ch-07-ast | 35 | cargo test | AST shape |
| 8 | Recursive Descent | parsing | primary/unary/factor | interp-ch-08-expressions | 40 | cargo test | descent trace |
| 9 | Precedence and Associativity | parsing | precedence ladder | interp-ch-09-precedence | 35 | cargo test | precedence ladder |
| 10 | Statements, Blocks, `var` | parsing | declarations vs statements | interp-ch-10-statements | 35 | cargo test | statement kinds |
| 11 | Assignment and Parse Errors | parsing | l-values + error spans | interp-ch-11-assignment | 35 | cargo test | assignment target |
| 12 | Values and the Tree-Walk | evaluating | `Value` + evaluate literals | interp-ch-12-evaluator | 35 | golden CLI | value kinds |
| 13 | Environments: Where Names Live | evaluating | scopes + `Rc<RefCell<_>>` | interp-ch-13-environments | 40 | golden CLI | environment chain |
| 14 | Control Flow | evaluating | if/while/for + truthiness | interp-ch-14-control-flow | 35 | golden CLI | branch/loop |
| 15 | Functions and Calls | evaluating | declarations + return + arity | interp-ch-15-functions | 40 | golden CLI | call stack |
| 16 | Closures: Functions That Remember | evaluating | captured environments | interp-ch-16-closures | 40 | golden CLI | closure capture |
| 17 | Resolving Names | evaluating | resolver pass + depths | interp-ch-17-resolver | 40 | golden CLI | scope resolution |
| 18 | Classes and Instances | classes | class values + properties | interp-ch-18-classes | 35 | golden CLI | class/instance |
| 19 | Methods and `this` | classes | method binding + `this` | interp-ch-19-methods | 35 | golden CLI | method lookup |
| 20 | Initializers | classes | `init` + constructor rules | interp-ch-20-initializers | 30 | golden CLI | constructor call |
| 21 | Inheritance and `super` | classes | single inheritance | interp-ch-21-inheritance | 45 | golden CLI | inheritance chain |
| 22 | Errors, REPL, and the Final Demo | proof | polish + examples | interp-ch-22-final | 40 | golden CLI | full pipeline |

Total scheduled time: ~12.5–14 hours of reading/building, plus exercises (~14–16 hours guided).

## Module details

### 1. Getting started (2 lessons)
- **1. A Language in a Weekend** — what an interpreter is, the four stages, why a tree-walk first. Scaffold the crate, split `main.rs` into modules, parse `std::env::args`, read a file, and start a stdin echo REPL. Ends with a working CLI and REPL shell.
- **2. The Shape of a Token** — `TokenKind`, `Token`, `#[derive(Debug, Clone, PartialEq)]`, and why the lexeme + line travel with the kind. Unit tests prove equality and line numbers.

### 2. Scanning (4)
- **3. The Scanner Walks the Source** — `Scanner` struct, `char_indices`, cursor/line, whitespace, single- and two-character tokens, EOF.
- **4. Identifiers and Keywords** — maximal munch, `keyword_or_identifier`, reserved words, the case for scanning keywords early.
- **5. Numbers, Strings, Comments** — number parsing, string escapes and unterminated strings, `//` and `/* */`, accurate line counting across `\r\n`.
- **6. A Token Stream You Can Trust** — a `ScanError` with line/column, golden token tests for a full program, and the first `thiserror` enum.

### 3. Parsing (5)
- **7. The AST Is a Tree of Intent** — `Expr` with `Box`, literal/grouping/unary/binary/variable/assign/call/logical nodes; an S-expression printer makes the tree testable.
- **8. Recursive Descent** — parser struct, token cursor, `primary`/`unary`/`factor`, synchronization deferred; tests parse arithmetic into the printer.
- **9. Precedence and Associativity** — term/comparison/equality, left associativity, grouping, and the precedence ladder as executable documentation.
- **10. Statements, Blocks, `var`** — `Stmt` (expression, print, var, block, if, while, function, return, class), declaration vs statement, block scopes.
- **11. Assignment and Parse Errors** — assignment as an expression, validating assignment targets, `for` desugaring, and `ParseError` with token + line.

### 4. Evaluating (6)
- **12. Values and the Tree-Walk** — `Value` (Nil/Bool/Number/String/Function/Class/Instance), evaluation of expressions, runtime type errors, `print`.
- **13. Environments: Where Names Live** — `Environment` with `Rc<RefCell<HashMap>>`, define/get/assign, block scopes, and the aliasing rules that make closures possible.
- **14. Control Flow** — truthiness, `if`/`while`, `for` desugaring behaviour, logical `and`/`or` short-circuiting, `while` loops and a FizzBuzz golden test.
- **15. Functions and Calls** — `LoxFunction`, `call`, native `clock`, return, arity errors, recursion (fib).
- **16. Closures: Functions That Remember** — captured environments, the counter example, why `Rc<RefCell<_>>` and not `&mut`, and the panic mode of `RefCell`.
- **17. Resolving Names** — a resolver pass that computes lexical depths, catches self-reference and duplicate declarations, and prepares `this`/`super`.

### 5. Classes (4)
- **18. Classes and Instances** — class declarations, instance values, property get/set, `Rc<RefCell<Instance>>`.
- **19. Methods and `this`** — method binding, `this` resolution, calling methods, and the bound-method lifetime problem.
- **20. Initializers** — `init`, `this` returns the instance, constructor arity, and the "return in init" rule.
- **21. Inheritance and `super`** — `<` declarations, method lookup up the chain, `super` resolution, and a final inheritance demo.

### 6. Proof (1)
- **22. Errors, REPL, and the Final Demo** — stable error messages for scan/parse/runtime, a REPL that survives errors, `examples/fib.lox` and `examples/classes.lox`, the golden test suite, and the final demo.

## Checkpoint plan

Every lesson ends at one tag, created by `course-codebuilder` **after** the checkpoint compiles and `cargo test` passes:

```
interp-ch-01-skeleton … interp-ch-22-final
```

The checkpoint manifest (`checkpoints.md`) records: tag, commit, test command, result, concept, and the public surface lessons may reference (files, types, functions).

## Test strategy

- **Unit tests** inside each module for scanner/parser/resolver behaviour (lessons 2–11, 17).
- **Golden CLI tests** from lesson 12 onward: `tests/golden/<name>.lox` + `<name>.out`, executed through the real binary via `env!("CARGO_BIN_EXE_lox")` in an integration test. No extra crates.
- **Final suite** covers arithmetic, variables, control flow, functions, closures, classes, inheritance, and error messages.

## Rust concepts surfaced

| Concept | Where it appears | Why the project needs it |
|---|---|---|
| Modules + visibility | lessons 1, 7, 13 | keeping scanner/parser/runtime separate |
| `Box` | lesson 7 | recursive AST nodes |
| `Rc<RefCell<_>>` | lessons 13, 16, 18–21 | shared mutable environments, closures, instances |
| Derives | lessons 2, 7, 18 | token/AST equality, debug printing, cloning |
| `thiserror` | lesson 6 onward | error enums with line numbers |
| `macro_rules!` | lesson 22 (test harness) | removing repeated golden-test boilerplate |
| Threads | not used | single-threaded by design; explained, not forced |

## Visual plan

- One Mermaid diagram per mechanism: pipeline (1), token anatomy (2), scanner state machine (3), literal families (5), AST (7), descent trace (8), precedence ladder (9), environment chain (13), closure capture (16), class/inheritance (18, 21), final pipeline (22).
- Course hero image: forge/anvil + Rust orange, relevant to building an interpreter.
- Devicon Rust logo: already vendored at `public/icons/rust.svg`.

## Risks and mitigations

- **`Rc<RefCell<_>>` confusion** → taught twice: environments (13) and closures (16), with a gotcha on `RefCell` panics.
- **Parser complexity** → the S-expression printer makes every parse step observable and testable before evaluation exists.
- **Lesson/code drift** → `verify-snippets` compares every titled snippet against the checkpoint tag; CI re-runs `cargo test`.
- **Class scope creep** → inheritance is the final language feature; no language-level macros/modules/threads.

## Approval

Gate B requires explicit approval of: the 22-lesson table, the checkpoint list, the test strategy, and the Rust-concepts plan. On approval, `course-codebuilder` starts at lesson 1 and no lesson prose is written until its checkpoint is green.

## Migration note

The current `content/courses/interpreter-in-rust/lessons/` holds two hand-written **preview** lessons from Phase 2. They are placeholders: before generating lesson 1, `course-codebuilder`/`lesson-writer` must remove them so the real course starts clean. Their checkpoint names (`ch-…`) do not match this blueprint's `interp-ch-…` prefix.

