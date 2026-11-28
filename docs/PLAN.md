# Forja — Project Plan

> Personal learning site + reusable AI course engine.
> This document is the source of truth for the build phase. Copy it into the Forja repo as `docs/PLAN.md` during Phase 0.

## 1. Vision

**Forja** (working domain: **forja.app**; forja.dev is taken and resolves to Cloudflare DNS. Fallbacks: forja.codes, forja.tools) is a free, English-language learning site hosting project-based courses that close the *intermediate gap*: developers who know syntax but are stuck in tutorial hell. Courses teach you to **build real things** — an interpreter, a compiler, a GBA emulator, a database, a browser, an OS — one lesson at a time, where **every lesson ends with something functional**.

Courses are not hand-written one-offs. A reusable, harness-agnostic skill suite — **build-x** — generates any course to the same rigorous standard from `{language, project, level}`, verified by compiling and testing the finished project at every chapter checkpoint.

**Two products, one contract: the versioned course schema.** build-x produces it, Forja renders it. A new course = run the engine, drop content in, zero site code changes.

## 2. Decision Log (all confirmed with the owner)

| # | Decision | Choice |
|---|---|---|
| 1 | Website/product name | **Forja** (personal-brand adjacent but independent from edoutput.dev portfolio; portfolio gets a footer link only) |
| 2 | Skills-suite name | **build-x** |
| 3 | Flagship course | **Build an Interpreter in Rust** (course #2: Compiler in Rust; #3 candidate: Database in Go). Engine must stay fully generic. |
| 4 | Site v1 interactivity | Reading experience + progress tracking (localStorage, no accounts, no backend) |
| 5 | Framework | **Vite + React + TypeScript SPA**; **SCSS Modules + plain CSS only (no Tailwind)** |
| 6 | Content architecture | MDX + assets inside the website repo; skill writes content into the repo; git = CMS |
| 7 | Companion code | Inline code in lessons + the **complete finished project lives in the website repo** (`projects/<slug>/`), with per-chapter checkpoints (git tags) |
| 8 | Code validation | **Build + test every chapter checkpoint** before lessons may reference it |
| 9 | Content language | English |
| 10 | Lesson anatomy | Read-along + mini-challenges (no graded quizzes in v1) |
| 11 | Skills location | **Separate repo** (build-x), installed into OpenCode; works in Claude Code/Cursor/etc. |
| 12 | Skill flow | **Interview first** (grill-style), blueprint approval gate, then generation |
| 13 | Hosting | **Cloudflare Pages** + GitHub Actions CI |
| 14 | Visual direction | **Neo-brutalism-lite**: bold borders/hard shadows/punchy flat color on chrome; calm readable typography in lesson prose |
| 15 | Base palette | **Ink + acid lime** (ink ~#101014, cool off-white paper, lime ~#C8F04B) + per-course language accent (Rust orange, Go cyan…). **All colors live in one design-token layer — one-file theme changes, components never hardcode colors.** |
| 16 | Visual mechanisms | Mermaid/D2 text diagrams, custom SVG/animations, course-relevant AI images, rich code blocks (Shiki: line highlights, annotations, diffs), **devicon language logos (vendored locally)** |
| 17 | Design tooling | **impeccable** installed in Forja (skills + slop-detector hook); mattpocock `writing-for-agents` discipline for authoring build-x skills |
| 18 | Roadmap order | Schema → website shell (hand-written sample lesson) → engine → flagship course → deploy |

## 3. Analysis

- **The gap:** books (Crafting Interpreters) are deep but single-project; CodeCrafters is this exact niche but paid/terminal-only; blog posts are scattered. A free, visually striking, structured, multi-language catalog has room.
- **Unfair advantage:** the owner *is* the target user (Go dev, fresh Rust learner), and generated content is **verified** (compiled + tested), not hallucinated — where most AI-course attempts fail.
- **Main risks & mitigations:**
  - Broken/hallucinated course code → code-first pipeline: build & test the whole project before writing lessons; lessons explain proven code; QA diffs lesson snippets vs repo checkpoints.
  - Lesson↔code drift → `course-qa` snippet-diff check + CI on every chapter tag.
  - Skill sprawl → small composable skills, `writing-for-agents` discipline (progressive disclosure, completion criteria, leading words).
  - SPA SEO weakness → architecture keeps prerendering door open (render lesson routes to static HTML at build time later, without leaving Vite+React).
  - Reading fatigue from neo-brutalism → brutalism on chrome only; lesson prose gets calm typography.

## 4. Repositories

### 4.1 `forja` — website + content

```
forja/
├─ docs/PLAN.md                 ← this document
├─ src/
│  ├─ app/                      routes, providers
│  ├─ pages/                    Catalog · Course overview · Lesson reader · (About later)
│  ├─ components/
│  │  ├─ mdx/                   CodeBlock, Callout (hint/gotcha/definition/why),
│  │  │                         Diagram (Mermaid/D2), Challenge, Summary, Objectives,
│  │  │                         CheckpointRef (git tag link)
│  │  ├─ layout/                Nav, Sidebar (module/lesson tree + progress ✓), Footer
│  │  └─ ui/                    Button, Card, Badge, ProgressBar, ThemeToggle…
│  ├─ styles/
│  │  ├─ tokens.scss            ← SINGLE SOURCE: CSS custom properties
│  │  │                            (color, type scale, spacing, radii, shadows, motion)
│  │  ├─ themes/                base (ink+lime), per-course overrides (rust.scss, go.scss…)
│  │  └─ global.scss
│  ├─ lib/
│  │  ├─ content.ts             import.meta.glob loading of MDX + course.json, zod validation
│  │  └─ progress.ts            localStorage store: per-lesson ✓, course %, resume point
│  └─ main.tsx / router
├─ content/
│  └─ courses/<course-slug>/
│     ├─ course.json            schema-conformant metadata (see §5)
│     ├─ lessons/*.mdx          frontmatter + lesson body
│     ├─ assets/                diagrams, AI images
│     └─ sample-lesson.mdx      (Phase 2 hand-written reference lesson)
├─ projects/<course-slug>/      complete finished project, buildable + tested;
│                               chapter checkpoints as git tags: ch-01-… etc.
├─ public/icons/                vendored devicons per language
├─ schema/course.schema.json    versioned course schema (the contract)
└─ .github/workflows/ci.yml     build site, test all chapter checkpoints, link check
```

Stack: Vite + React 19 + TypeScript (strict), react-router, `@mdx-js/rollup` (or vite-plugin-mdx), Shiki, Mermaid/D2 renderer, zod (frontmatter + course.json validation), SCSS Modules, Vitest + Testing Library. ESLint + Prettier. Node/Bun latest LTS.

### 4.2 `build-x` — skills suite (harness-agnostic SKILL.md format, OpenCode-first)

```
build-x/
├─ skills/
│  ├─ build-x/                  USER-INVOKED orchestrator: entry point.
│  │                            Runs the interview, then dispatches the pipeline.
│  ├─ course-interview/         grill-style interview: language, project, level,
│  │                            prereqs, audience, lesson count, final artifact,
│  │                            checkpoints. Output: interview record.
│  ├─ course-blueprint/         emits course.json + module/lesson outline +
│  │                            checkpoint plan + theme accent. APPROVAL GATE.
│  ├─ course-codebuilder/       scaffolds projects/<slug>/ and implements the
│  │                            finished project FIRST; cargo/go build+test at
│  │                            EVERY chapter checkpoint; tags each checkpoint.
│  │                            Hard rule: lessons may only reference code that
│  │                            exists, compiles, and passes tests.
│  ├─ lesson-writer/            one lesson per run, strict anatomy (§6),
│  │                            references only verified checkpoint code,
│  │                            line-by-line explanations, why-blocks, hints,
│  │                            gotchas, mini-challenge, summary.
│  ├─ diagram-maker/            Mermaid/D2 + custom SVG; render-validated.
│  ├─ course-illustrator/       course-relevant AI images (hero, concepts);
│  │                            vendors the right devicon for the language.
│  └─ course-qa/                schema validation, dead links, lesson-snippet
│                               ↔ checkpoint diff, site builds & renders,
│                               checklist: every lesson ends functional.
├─ references/
│  ├─ SCHEMA.md                 the course schema contract (mirrors schema/course.schema.json)
│  ├─ LESSON-STYLE.md           voice, level calibration ("intermediate term"),
│  │                            explanation depth rules, anatomy template
│  └─ SITE-TARGET.md            where/how output plugs into the forja repo
└─ README.md                    install instructions for OpenCode (+ Claude Code, Cursor)
```

Authoring discipline: mattpocock `writing-for-agents` + `SKILL-MECHANICS` — context pointers, progressive disclosure (steps in SKILL.md, reference behind pointers), sharp completion criteria, leading words (_checkpoint_, _anatomy_, _forge_). Invocation mechanics (binding): the `build-x` orchestrator is **user-invoked** (`disable-model-invocation: true`, human-facing one-line description, zero context load); the six pipeline skills are **model-invoked** (descriptions carry distinct trigger branches, one leading word each) so the orchestrator can fire them; shared reference lives in plain files under `references/` (outside the skill system) so every skill can point at one single source of truth.

## 5. Course schema (the contract, v1)

**Design rule: lessons are the source of truth.** `course.json` holds course + module metadata only; each lesson's MDX frontmatter declares its `module` and `order` — no duplicated lesson list to drift.

`course.json` (canonical: `schema/course.schema.json`; runtime: `src/lib/schema.ts`):

```jsonc
{
  "schemaVersion": 1,
  "slug": "interpreter-in-rust",
  "title": "Build an Interpreter in Rust",
  "tagline": "…",
  "language": { "id": "rust", "label": "Rust", "icon": "/icons/rust.svg", "accent": "#DE6E2E" },
  "level": "intermediate",              // beginner | intermediate | advanced
  "prerequisites": ["Ownership", "Traits", "…"],
  "outcomes": ["A working tree-walk interpreter for Lox", "…"],
  "topics": ["parsing", "AST", "closures"],
  "project": { "repo": "projects/interpreter-in-rust", "checkpointPrefix": "ch-", "testCommand": "cargo test" },
  "theme": { "accent": "#DE6E2E" },     // layered over site base tokens
  "modules": [
    { "slug": "scanning", "title": "Scanning", "summary": "Turn source text into tokens." }
  ]
}
```

Lesson MDX frontmatter (canonical: `schema/lesson.schema.json`): `title, module, order, estMinutes, checkpoint, objectives[]` — `order` unique and contiguous across the course; `checkpoint` must be a tagged, green checkpoint of `project.repo`.
MDX component vocabulary: `<Objectives/> <Why/> <CodeBlock file highlight annotate diff/> <Diagram type="mermaid|d2|svg"/> <Callout type="hint|gotcha|definition|worth-knowing"/> <Challenge/> <Checkpoint/> <Summary/>`.

## 6. Lesson anatomy (enforced standard)

1. **Intro** — short, sets context, links to what the previous lesson produced.
2. **Objectives** — what you'll have built/understood by the end.
3. **Why this approach** — the design rationale before the code.
4. **Explained code** — incremental; every block explained, key lines annotated line-by-line; diffs from previous checkpoint where relevant.
5. **Diagrams** — pipelines, ASTs, memory layouts, state machines.
6. **Hints** — collapsible, for the mini-challenge and common stuck points.
7. **Gotchas / "worth knowing"** — language-specific traps, uncommon idioms.
8. **Mini-challenge** — "modify X, predict what happens, then run it" (no grading).
9. **Summary** — what you learned; pointer to the working checkpoint (git tag); teaser of next lesson.
10. **Invariant: the checkpoint compiles and passes tests. Nothing incomplete ends a lesson.**

## 7. Design system (neo-brutalism-lite, token-first)

- **Chrome** (cards, buttons, badges, nav, progress chips): 2px ink borders, hard offset shadows (no blur), flat punchy fills, micro-interactions (press-down shadow collapse, hover translate), occasional CSS keyframe animations.
- **Lesson prose**: calm, generous line-height (~1.7), comfortable measure (~68ch), clear heading hierarchy, big bold display headings for lesson titles.
- **Tokens**: everything in `src/styles/tokens.scss` as CSS custom properties; themes are token overrides (base theme + per-course accent). Changing the whole palette = editing one file. Dark mode = token set swap. No component hardcodes a color/shadow/radius.
- **Base palette**: ink `#101014`, cool off-white paper, acid lime `~#C8F04B` accent; course accents: Rust `#DE6E2E`, Go `#00ADD8` (extensible).
- **Tooling**: impeccable installed in forja (`npx impeccable install`), DESIGN.md + PRODUCT.md generated, slop-detector hook active on UI edits. Avoid AI-slop tells (beige, gradient purple, italic serif, nested cards…).
- Typography proposal: display face with character (e.g., Space Grotesk / Archivo) + readable body (e.g., Inter / Public Sans) + mono (JetBrains Mono). Final pick in Phase 2.

## 8. Flagship course: Build an Interpreter in Rust

- Working title: *Forging an Interpreter in Rust*.
- Scope (to be confirmed by the build-x interview at generation time, defaults below): Lox-like language; Part 1 tree-walk interpreter (scanner → parser → AST → evaluator → env/closures → classes); optional Part 2 bytecode VM as a later course/extension.
- ~6–8 modules, ~20–28 lessons, each ending at a tested checkpoint of `projects/interpreter-in-rust` (cargo workspace, `ch-NN` tags).
- Primary references: Crafting Interpreters (structure/pedagogy, not copied text), rustlings-style gotcha sensibility, CodeCrafters lesson pacing.

## 9. Roadmap

- **Phase 0 — Identity & setup**
  - Register domain: **forja.app** (checked available 2026-11-27; fallbacks forja.codes, forja.tools; forja.dev taken).
  - Create repos `forja` and `build-x` (GitHub), copy this plan to `forja/docs/PLAN.md`.
  - Install tooling: impeccable in forja; build-x skeleton in OpenCode skills dir.
- **Phase 1 — The contract**
  - Author `schema/course.schema.json` v1 + zod schema + `SCHEMA.md` + `LESSON-STYLE.md`.
- **Phase 2 — Website shell**
  - Vite+React+TS scaffold (strict), design tokens + themes, layout (nav/sidebar/footer), catalog page, course overview page, lesson reader with all MDX components, Shiki code blocks, Mermaid rendering, progress store (localStorage), dark/light toggle, responsive + a11y pass.
  - **Hand-write one sample lesson** exercising every component — this validates the schema against rendering reality.
  - impeccable polish + slop-detector clean; Vitest for progress/content libs.
- **Phase 3 — build-x engine v1**
  - Author the 7 skills + references using writing-for-agents discipline; dry-run against the sample lesson format; iterate until the suite can reproduce the sample's quality bar.
- **Phase 4 — Flagship course generation**
  - Run build-x end-to-end on the Interpreter course: interview → blueprint (approve) → codebuilder (all checkpoints green) → lessons one by one → diagrams/illustrations → QA.
  - Retro: fix skill weak spots; tighten completion criteria.
- **Phase 5 — Ship**
  - Cloudflare Pages deploy + GitHub Actions CI (site build, all checkpoint tests, link check).
  - Publish; share. Then course #2 (Compiler in Rust) as the engine's second proof.

## 10. Key success criteria

- Running build-x with a new `{language, project, level}` produces a course that renders in Forja **with zero site code changes**.
- Every lesson's checkpoint compiles and passes tests in CI.
- Every lesson ends functional and follows the anatomy exactly.
- The palette/theme is changeable by editing one tokens file.
- Lighthouse: performance/a11y green despite SPA (lazy routes, optimized assets); prerender path documented for later SEO.

## 11. Binding References — rules, patterns & practices

These five resources are **binding constraints** for every phase, not loose inspiration. Each maps to concrete rules and the artifact that enforces them.

### 11.1 aprenderust.dev — course page model + style benchmark
- **Course structure pattern:** modules/sections → numbered lessons with per-lesson counts and progress (`0/4`) visible in the sidebar; checkpoint/exam gates between modules; "how it works" 3-step explainer (read → practice → pass) on the landing page.
- **Page style pattern:** polished and playful — stats row (lessons/exercises count), decorative code window in hero, numbered sections, FAQ, prominent single CTA ("start first lesson"), tools area in sidebar (glossary; playground later), report-a-problem link.
- **Progress everywhere:** per-lesson ✓, module collapse state, course %, resume point — Forja's `lib/progress.ts` must surface all four like aprenderust does.
- Forja adopts these patterns in its own neo-brutalism-lite identity (reference, not copy).

### 11.2 gophercises.com — project-per-exercise model + positioning
- **Catalog card pattern:** every course/exercise gets a card with preview image, **topic tags**, **length/effort**, and links to details + source code. Forja's `course.json` carries `topics[]` and `estMinutes` totals for exactly this.
- **Copywriting angle:** the "you ran out of tutorials — what should I build next?" framing is Forja's catalog-page thesis verbatim in spirit (intermediate gap, project confidence).
- **Transparency pattern:** details & full source public — Forja goes further: the finished project lives in-repo with per-chapter checkpoint tags.

### 11.3 mattpocock/skills — `write-a-skill` + `writing-great-skills` (now `writing-for-agents` + `SKILL-MECHANICS.md`)
Binding authoring rules for every build-x skill and every doc an agent consumes:
- **Information hierarchy:** in-file steps → in-file reference → disclosed reference behind context pointers. Branching is the disclosure test: inline what every run needs, disclose what only some runs reach.
- **Completion criteria:** every step ends on a condition that is *checkable and exhaustive* ("every checkpoint compiles and passes tests", "every lesson follows the anatomy") — never fuzzy bounds.
- **Context pointers:** leading word first, one trigger per branch, no identity the body already carries.
- **Leading words:** anchor behavior in single tokens (_checkpoint_, _anatomy_, _blueprint_, _forge_); prefer pretrained words; repeat as tokens, never as restated sentences.
- **Pruning:** single source of truth per meaning; no duplication; hunt no-ops (does this line change behavior vs the default?); positive phrasing over prohibitions.
- **Invocation mechanics:** user-invoked orchestrator (`disable-model-invocation: true`) fires model-invoked pipeline skills; never user-invoked → user-invoked; shared reference as plain files outside the skill system.
- **Grilling pattern:** the `course-interview` skill implements relentless interview-until-every-branch-resolved, exactly like `grill-me`/`grilling`.

### 11.4 learnharness (amosblomqvist) — teaching approach
Pedagogical rules baked into `LESSON-STYLE.md` (v1, static form) and the future AI-tutor mode (v2+):
- **Measure → plan → teach → practice:** course blueprint states prerequisites explicitly (measure); modules form a dependency chain (plan); lessons teach one reasoning step at a time; mini-challenges are the practice.
- **Predict-then-explain:** mini-challenges must ask the learner to *predict* an outcome before running it, not just copy code.
- **Repair confusions before building on them:** gotcha/"worth-knowing" callouts exist precisely for this; lesson-writer must place them *before* the code that would trip the reader.
- **Goal should feel obviously true, not merely familiar:** summary blocks restate *why* the chapter's design works, not just what was typed.
- **Persistent knowledge:** per-course glossary auto-collected from `definition` callouts (v1.x), knowledge-graph-style adaptive tutor informed by learnharness's architecture (future mode).

### 11.5 impeccable.style — UI/UX rules for Forja
- **Installed in the forja repo from Phase 0:** `npx impeccable install` + hooks enabled; `DESIGN.md` (visual system: tokens, neo-brutalism-lite rules, typography) and `PRODUCT.md` (users: intermediate devs escaping tutorial hell; goals) authored in Phase 2 and kept current.
- **Slop-detector hook active on every UI edit** — zero findings required before a phase ships; automated check in CI (`impeccable` CLI exit codes) from Phase 5.
- **Command flow:** `/impeccable critique` after each major page, `/impeccable polish` before deploy, `/impeccable typeset` for lesson prose readability (critical: long-form reading comfort), `/impeccable document` whenever the design system changes.
- **Design-for-the-job:** catalog page = *persuade*, lesson reader = *read* (typography-first), course overview = *operate* (navigation/progress). Impeccable's task-aware design applied per page type.

### 11.6 Other references (supporting)
- codecrafters.io (build-your-own-X pacing), craftinginterpreters.com (chapter-ends-functional gold standard) — pedagogy references for the flagship course blueprint.
- github.com/devicons/devicon — vendored language logos (per owner requirement).
- edoutput.dev — owner portfolio; footer link only, identities fully independent.
