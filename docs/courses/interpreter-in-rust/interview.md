# Course interview — Build an Interpreter in Rust

- **Status:** confirmed
- **Slug:** `interpreter-in-rust`
- **Language / toolchain:** Rust 2024 edition, stable toolchain (cargo 1.94)
- **Project:** a Lox-like tree-walk interpreter, built from scratch
- **Binary:** `lox`
- **Level (+ why):** intermediate — the reader must already be comfortable with ownership, enums, traits and `Result`; no compiler or interpreter background is assumed. Advanced Rust idioms (smart pointers, macros, module layout) are taught in depth when the project needs them — the level calibrates the *starting point*, not the ceiling.
- **Audience:** Rust learners who know the syntax but have not built a non-trivial system, and want a portfolio-grade project
- **Prerequisites:** ownership and borrowing; enums and pattern matching; traits and `impl`; `Result`/`?`; Cargo basics; recursion
- **Non-goals (the built language):** bytecode VM or JIT; garbage collection (the interpreter uses `Rc<RefCell<_>>`); language-level import/module systems; language-level macros; pointer/reference syntax; threads/async in the interpreted language; a second target language
- **Non-goals (scope):** performance tuning; async runtimes; parser generators; regex scanning crates; `clap`; `rustyline`; `anyhow`

## Rust concepts used (implementation language)

The course teaches these Rust features *through* the interpreter, at the moment the project needs them — each gets a why, a worked example, and a gotcha:

- **Modules**: the crate is split into `scanner`, `token`, `ast`, `parser`, `interpreter`, `environment`, `error`, `main` — with visibility (`pub(crate)`) explained where it matters.
- **Smart pointers**: `Box` for recursive AST nodes; `Rc<RefCell<Environment>>` for lexical environments and closures; `Rc<RefCell<Instance>>` for class instances. The lessons explain aliasing, interior mutability, and why `RefCell` panics instead of borrowing statically.
- **Macros**: `#[derive(...)]` on tokens/AST; `thiserror`'s derive for error enums; one small declarative macro (`macro_rules!`) where it removes real boilerplate (e.g., test fixture assertions). No macro is introduced as a gimmick.
- **Threads**: **not required** by a single-threaded tree-walk interpreter. The course explains *why* (shared mutable environments are single-threaded by design) and leaves concurrency as an explicit non-goal rather than forcing it. A future bytecode/parallel course can pick it up.

## Final artifact (definition of done)

A `lox` binary that:

1. runs a source file: `cargo run -- examples/fib.lox` → prints `55`;
2. runs a class/inheritance demo: `cargo run -- examples/classes.lox` → prints `Woof`;
3. starts a REPL when given no file: `lox> ` prompt, evaluates expressions and statements line by line.

The language supports expressions, statements, variables, control flow, functions, closures, classes, methods, `this`, single inheritance and `super`.

## Demo commands + expected output

```sh
cargo run -- examples/fib.lox       # 55
cargo run -- examples/classes.lox   # Woof
cargo run                           # lox> (REPL)
cargo test                          # unit + golden CLI tests, all green
```

## Shape

- **Lesson count target:** 22 lessons, 25–45 minutes each (~16–18 guided hours)
- **Modules sketch (6):**
  1. **Getting started** (2) — project skeleton, tokens by hand, the REPL loop
  2. **Scanning** (4) — token types, the scanner, identifiers/keywords, literals and comments
  3. **Parsing** (5) — AST, recursive descent, precedence, statements, parse errors
  4. **Evaluating** (6) — values, environments (`Rc<RefCell<_>>`), variables, control flow, functions, closures
  5. **Classes** (4) — classes/instances, methods and `this`, inheritance and `super`, a final language feature
  6. **Proof** (1) — error reporting, golden tests and the final demo
- **Checkpoint cadence:** every lesson ends at a green checkpoint
- **Checkpoint prefix:** `interp-ch-` (repo-wide tags, unique per course)

## Verification

- **Test command:** `cargo test`
- **Strategy:** unit tests per stage plus golden CLI tests — `.lox` fixtures with expected output, executed through the real binary via `env!("CARGO_BIN_EXE_lox")` in integration tests.

## Dependencies

- **Allowed:** `thiserror` (error enums with line numbers). Std for everything else, including the REPL loop.
- **Forbidden:** parser generators, regex-based scanning crates, `clap`, `rustyline`, `anyhow`, async runtimes.

## Presentation

- **Language accent:** `#DE6E2E` (Rust orange)
- **Language icon:** `/icons/rust.svg` (already vendored)
- **Topics:** parsing, AST, tree-walk interpreter, closures, classes, Rust
- **Title:** Build an Interpreter in Rust
- **Tagline:** From source text to a working tree-walk interpreter — one tested lesson at a time.
- **Visuals required:** one Mermaid diagram per mechanism (pipeline, AST, environments, closures, class lookup), a course hero image, the devicon logo.

## Delegated decisions

- Title and tagline proposed above; binary named `lox`; existing preview lessons under `content/courses/interpreter-in-rust/` will be replaced by the real course.

## Open questions

None.
