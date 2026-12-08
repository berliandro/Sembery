---
name: Sembery
description: Observatory system - obsidian ground, off-white ink, one chartreuse accent, serif italic signature line for an honest PLS-SEM results service
colors:
  bg: "#06080C"
  bg-subtle: "#0A0F16"
  bg-elevated: "#0D121C"
  bg-raised: "#121927"
  ink: "#F4F7F5"
  ink-muted: "#A8B8C0"
  ink-subtle: "#8B9CA4"
  accent: "#B8FF3B"
  accent-hover: "#A8EC2E"
  accent-ink: "#0C1403"
  accent-deep: "#B8FF3B"
  accent-tint: "rgba(184, 255, 59, 0.13)"
  accent-line: "#8AC91E"
  cyan: "#38BDF8"
  danger: "#F87171"
typography:
  display:
    fontFamily: "Bricolage Grotesque, system-ui, -apple-system, sans-serif"
    fontWeight: 700
  serif-accent:
    fontFamily: "Instrument Serif, Georgia, serif"
    fontStyle: "italic"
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

# Sembery Design System — Observatory

Structure follows the approved observatory comp (hero + diagram plate,
telemetry strip, deliverables workbench, process, pricing configurator,
FAQ). Execution is deliberately restrained: solid surfaces, hairlines,
one accent, no glass, no glow, no fake datasets. Single source of
visual truth: `assets/tokens.css`. Every visitor-facing number lives
only in `assets/config.js`.

## Ground

- `#06080C` (`--bg`) - obsidian page ground.
- `#0A0F16` (`--bg-subtle`) - subtle bands and footer.
- `#0D121C` (`--bg-elevated`) - cards, fields, plates.
- `#121927` (`--bg-raised`) - raised controls and scrollbar thumb.

## Ink

- `#F4F7F5` (`--ink`) - headings and strong text, AAA-adjacent on obsidian.
- `#A8B8C0` (`--ink-muted`) - body copy.
- `#8B9CA4` (`--ink-subtle`) - placeholders and quiet labels.
- Lines: `rgba(255,255,255,0.09)` and `rgba(255,255,255,0.18)`.

## Accent

- `#B8FF3B` (`--accent`) - the one brand accent: primary actions,
  current step, checked rows, live dot, outcome node, telemetry labels.
  `#0C1403` (`--accent-ink`) is text on filled accent.
- `#8AC91E` (`--accent-line`) for accent borders; chartreuse tint
  `rgba(184,255,59,0.13)` for checked/selected surfaces.
- `#38BDF8` (`--cyan`) is reserved for secondary diagram ink only.
- `#F87171` (`--danger`) semantic error only. No gradients, no glow.

## Typography

- `Bricolage Grotesque` (600, 700) - headings. Measured against the
  comp headline (cap height 40.9px at 1280px viewport; rank winner).
- `Instrument Serif` italic - the single serif accent line in the
  hero headline only. Never body copy, never UI labels.
- `IBM Plex Sans` (400, 500, 600) - body and UI.
- `IBM Plex Mono` (400, 500, 600) - prices, metrics, step numbers,
  countdowns, order IDs, telemetry. Measured content only.

## Rules

- No glassmorphism, backdrop blur decoration, ambient glows, or
  gradient text. Solid surfaces + hairline borders; depth from tonal
  steps, not shadows (primary button carries one soft shadow).
- No fabricated proof: one labelled illustrative path model, no fake
  datasets, tabs, counts, testimonials, or scarcity. Hidden sections
  stay hidden until real data exists (config flags false).
- No hero-metric stat rows; proof is the deliverables themselves
  (measurement/workbench tables, bootstrapping reporting).
- Sequential `h1 -> h2 -> h3` outline; exactly one h1 per page
  (state panels demote to h2 with the .h1 style).
- HTML uses entities for punctuation/math (`&mdash;`, `&middot;`,
  `&beta;`, `&sup2;`, `&rarr;`); `data-id` strings use
  `{days}`-style tokens interpolated by site.js, never escaped span
  markup.
- Bilingual EN/ID via `data-id` swaps, including diagram labels and
  footer tagline; config.js is the single source for every number.
