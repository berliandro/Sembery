---
name: Sembery
description: Crisp Botanical Paper system - botanical paper ground, deep charcoal ink, one fresh lime accent for an honest PLS-SEM results service
colors:
  bg: "#FAFBF9"
  bg-subtle: "#F1F4F0"
  bg-elevated: "#FFFFFF"
  ink: "#111814"
  ink-muted: "#435049"
  ink-subtle: "#5C6B63"
  line: "rgba(17, 24, 20, 0.10)"
  line-strong: "rgba(17, 24, 20, 0.22)"
  accent: "#7EE27B"
  accent-hover: "#6CD669"
  accent-ink: "#0C1710"
  accent-deep: "#166534"
  accent-tint: "rgba(126, 226, 123, 0.16)"
  accent-line: "#3DA34D"
  danger: "#B91C1C"
  danger-tint: "rgba(185, 28, 28, 0.08)"
typography:
  display:
    fontFamily: "Bricolage Grotesque, system-ui, -apple-system, sans-serif"
    fontWeight: 700
  title:
    fontFamily: "Bricolage Grotesque, system-ui, -apple-system, sans-serif"
    fontWeight: 600
  body:
    fontFamily: "IBM Plex Sans, system-ui, -apple-system, sans-serif"
    fontSize: "15.5px"
    lineHeight: 1.65
  label:
    fontFamily: "IBM Plex Mono, ui-monospace, monospace"
rounded:
  sm: "8px"
  md: "12px"
  pill: "999px"
spacing:
  section: "clamp(56px, 8vw, 92px)"
  section-tight: "clamp(36px, 5.5vw, 64px)"
  wrap-x: "clamp(18px, 4vw, 32px)"
  card: "24px"
  grid-gap: "18px"
---

# Sembery Design System

Single source of visual truth: `assets/tokens.css`. Every visitor-facing
number (prices, capacity, turnaround, claim window, contacts, policy
placeholders, feature flags) lives only in `assets/config.js`.

## Ground

- `#FAFBF9` (`--bg`) - page ground.
- `#F1F4F0` (`--bg-subtle`) - subtle bands (band-subtle sections, footer).
- `#FFFFFF` (`--bg-elevated`) - elevated cards, header chips, form fields.

## Ink

- `#111814` (`--ink`) - headings, strong text, borders of plates.
- `#435049` (`--ink-muted`) - body copy. WCAG AAA ink contrast on
  `--bg` / `--bg-elevated`.
- `#5C6B63` (`--ink-subtle`) - quieter secondary text.
- Lines: `rgba(17, 24, 20, 0.10)` (`--line`) and
  `rgba(17, 24, 20, 0.22)` (`--line-strong`).

## Single Brand Accent

- `#7EE27B` (`--accent`) - the one brand accent, spent on primary
  actions, the current step, checked rows, live dots, and the outcome
  node. `#0C1710` (`--accent-ink`) is the text colour on filled accent.
- `#166534` (`--accent-deep`) - accessible links, eyebrows, and
  checkmarks on light surfaces.
- `#6CD669` (`--accent-hover`), `rgba(126, 226, 123, 0.16)`
  (`--accent-tint`), and `#3DA34D` (`--accent-line`) support the accent.
- Semantic error only: `#B91C1C` (`--danger`) with
  `rgba(185, 28, 28, 0.08)` (`--danger-tint`). No second accent.

## Typography

- `Bricolage Grotesque` (600, 700) - headings (display font).
- `IBM Plex Sans` (400, 500, 600) - body and UI text.
- `IBM Plex Mono` (400, 500, 600) - prices, statistical metrics, step
  numbers, countdowns, capacity chips, and order IDs. Measured, priced,
  or identified content only; prose is never mono.

## Rules

- Single source of truth in `assets/config.js` for every number shown
  to visitors; prototype figures are labelled "example" in the UI.
- Zero fabricated proof: no fake testimonials, customer counts,
  reviews, logos, or scarcity. Hidden sections stay hidden (config
  flags false) until real, verified data exists.
- Sequential `h1 -> h2 -> h3` outline on every page; never skip a level.
- WCAG AAA ink contrast on light grounds; accent-deep, never accent
  lime, for text on light surfaces.
- Honest results: hypotheses are reported as they are, including
  not-supported outcomes; data is never altered to change an outcome,
  and the academic reviewer's name or university role is never shown.
- HTML uses entities for punctuation and math (`&mdash;`, `&middot;`,
  `&beta;`, `&sup2;`, `&rarr;`), never raw non-ASCII symbols.

## Layout Tokens

- Radii: `--radius-sm` 8px, `--radius-md` 12px, `--radius-pill` 999px.
- Content measure: `--maxw` 1140px; wrap padding
  `clamp(18px, 4vw, 32px)`; sections `clamp(56px, 8vw, 92px)`, tight
  sections `clamp(36px, 5.5vw, 64px)`.
- Responsive at laptop landscape and phone portrait: grids collapse at
  960px (single column, mobile nav) and 640px (single column forms,
  horizontally scrollable stepper).
