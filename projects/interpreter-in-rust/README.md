# lox

Companion project for **Build an Interpreter in Rust** on Forja.

A Lox-like tree-walk interpreter, built one checkpoint at a time. Every chapter
ends at a git tag that compiles and passes its tests.

## Commands

```sh
cargo run -- examples/hello.lox   # run a script
cargo run                         # start the REPL
cargo test                        # unit + golden CLI tests
```

## Checkpoints

Tags look like `interp-ch-01-skeleton`. Check out any tag to see the code exactly
as a lesson ends.

## Structure

```
src/main.rs          CLI + REPL
src/lib.rs           pipeline entry point
src/error.rs         error types
```
