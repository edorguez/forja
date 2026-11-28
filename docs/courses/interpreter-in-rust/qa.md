# QA — Build an Interpreter in Rust

- **Date:** 2026-11-28
- **Checkpoint:** `interp-ch-22-final`
- **Verdict:** **Pass** — ready to publish.

## Results

| Check | Result | Notes |
|---|---|---|
| Schema | pass | `course.json` + 22 lesson frontmatters validate |
| Content bundle | pass | module resolution, contiguous order, 22 lessons |
| Checkpoints | pass | 22/22 tags present; HEAD `cargo test` green |
| Snippets | pass | 175 titled blocks verified verbatim against their checkpoint tags |
| Anatomy | pass | 22/22 lessons; every lesson has intro, why, callouts, challenge, summary, no body h1 |
| Rust tests | pass | 109 unit + 12 golden CLI + 5 CLI/error tests |
| Site build | pass | lint, 15 site tests, production build |
| Detector | pass | 0 anti-patterns across 22 lessons, course page, catalog, home |
| Intro / conclusion | pass | course bookends render, including a Next steps section |
| Prerender | pass | 26 static routes + 404; hydrated with no warnings |
| SEO | pass | per-route title, description, canonical, OG/Twitter; sitemap + robots |
| Share cards | pass | 22 lesson cards + course/intro/conclusion OG images |
| Hero artwork | pass | local vector-rendered PNG, base-aware on GitHub Pages |
| Deployment | pass | GitHub Pages workflow green at https://edorguez.github.io/forja/ |
| Dark mode | pass | desktop + mobile screenshots reviewed |
| REPL/error paths | pass | subprocess tests for scan/parse/resolve/runtime + REPL survival |
| Examples | pass | `fib.lox` → 55; `classes.lox` → Woof |

## Fixes made during QA

- prose measure reduced so rendered lines stay under ~80 characters
- inline code contrast fixed inside the dark summary card
- Mermaid edge labels given padding (global diagram fix)
- lesson 22 error enum snippet aligned with the checkpoint
- course description width corrected
- all lesson titles containing colons quoted for YAML
- public course assets (`hero.png`, language icons) prefixed with the deployment base
- native oxlint/rolldown bindings installed per platform by a `postinstall` script

## Blockers

None.

## How to reproduce

From `projects/interpreter-in-rust`:

```sh
cargo test
cargo run -- examples/fib.lox
cargo run -- examples/classes.lox
```

From the site root:

```sh
npm run validate:content
npm run check
npm run dev
```
