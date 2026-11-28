# Design

The recorded visual system for Forja. Every component reads from these tokens; no component hardcodes a color, shadow, radius, or font.

## Direction

**Neo-brutalism-lite.** Brutalist treatment for chrome — 2px ink borders, hard offset shadows, flat punchy fills, sharp micro-interactions — and calm, highly readable typography inside lesson prose (≈68ch measure, 1.7 line-height). Distinctive on a screenshot, comfortable for an hour of reading.

## Tokens (single source: `src/styles/tokens.scss`)

| Token | Light | Dark |
|---|---|---|
| `--bg` | `#f7f7f0` | `#101014` |
| `--bg-elevated` | `#ffffff` | `#17171d` |
| `--bg-sunken` | `#efefe4` | `#0b0b0f` |
| `--fg` | `#101014` | `#f5f5ef` |
| `--fg-muted` | `#57575f` | `#a5a5b0` |
| `--line` | `#101014` | `#f5f5ef` |
| `--line-soft` | `#d8d8ca` | `#2c2c35` |
| `--accent` | `#c8f04b` | `#c8f04b` |
| `--accent-contrast` | `#101014` | `#101014` |
| `--danger` | `#d92d20` | `#ff6b5e` |

- **Course accent:** `--accent-course` defaults to `--accent`; set inline per course from `course.theme.accent`.
- **Typography:** Space Grotesk Variable (display), Inter Variable (body), JetBrains Mono Variable (code). Self-hosted via Fontsource.
- **Scale:** 12 / 14 / 16 / 18 / 22 / 28 / 36 / 52 / clamp hero.
- **Radii:** 6 / 10 / 14 px. **Borders:** 2px solid `--line`. **Shadows:** `5px 5px 0 var(--line)`, small `3px 3px 0 var(--line)`.
- **Motion:** 140–200ms, `--ease: cubic-bezier(.2,.8,.2,1)`; all animation disabled under `prefers-reduced-motion`.

## Components

- **Button:** ink border + hard shadow; press collapses shadow and translates 2px; primary uses `--accent`, secondary uses `--bg-elevated`, ghost has no shadow.
- **Card:** elevated bg, 2px border, hard shadow; course cards lift 2px on hover.
- **Badge:** small uppercase mono label with 2px border; level colors: beginner lime, intermediate course accent, advanced ink/paper inverse.
- **Progress bar:** 2px border, lime fill on sunken track, no rounding beyond 4px.
- **Callout:** 2px border, 4px left bar, icon badge; variants — hint (lime), gotcha (danger), definition (ink inverse), worth-knowing (course accent).
- **Code block:** dark ink surface in both themes; file title bar; highlighted lines use the course accent at 18% opacity; mono 14px.
- **Diagram:** rendered on a light "paper" card in both themes so Mermaid ink lines stay legible.
- **Lesson prose:** no shadow, max 68ch, generous headings with mono module eyebrows; links underlined with 2px accent underline offset.

## Layout

- Sticky top nav (2px bottom border), max-width 1180px container.
- Catalog: hero + stats row + 3-step "how it works" + course grid (repeat auto-fit, min 320px).
- Course page: header (language badge, level, title, progress) + outcomes/prerequisites + module accordion-style list.
- Lesson page: sticky sidebar (280px) + article; sidebar collapses to a `<details>` summary on mobile.

## Rules

1. No hardcoded colors outside `tokens.scss` (course accents excepted, via `--accent-course`).
2. No gradients as decoration; no soft blurred shadows; no "AI beige".
3. Every interactive element has a visible `:focus-visible` ring (3px accent, 2px offset).
4. Dark mode is a token swap, never a separate stylesheet.
5. One h1 per page; headings never skip levels.
6. Icons are inline SVG with `aria-hidden` when decorative.
