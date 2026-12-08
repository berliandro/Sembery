---
name: Sembery
description: Observatory theme over the botanical content system - obsidian ground, chartreuse accent, glass surfaces
colors:
  bg: "#06080C"
  bg-subtle: "#0A0F16"
  bg-elevated: "#0D121C"
  bg-raised: "#121927"
  ink: "#F1F5F9"
  ink-muted: "#B7C0CA"
  ink-subtle: "#8B9CA4"
  accent: "#B8FF3B"
  accent-hover: "#A8EC2E"
  accent-ink: "#0C1403"
  accent-deep: "#B8FF3B"
  accent-tint: "rgba(184, 255, 59, 0.16)"
  accent-line: "#8AC91E"
  cyan: "#38BDF8"
  danger: "#F87171"
typography:
  display:
    fontFamily: "Plus Jakarta Sans, system-ui, -apple-system, sans-serif"
    fontWeight: 700
  body:
    fontFamily: "Plus Jakarta Sans, system-ui, -apple-system, sans-serif"
    fontSize: "15.5px"
    lineHeight: 1.65
  label:
    fontFamily: "JetBrains Mono, ui-monospace, monospace"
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

# Sembery Design System — Observatory Theme

Theme-only reskin of the existing content system (all pages, copy,
interactions and information architecture unchanged from the previous
light theme). Visual truth: `assets/tokens.css`; numbers truth:
`assets/config.js`.

## Ground & Surfaces

- `#06080C` obsidian ground with fixed ambient radial glows
  (chartreuse top-right, slate-cyan top-left/bottom, very low alpha).
- Panels (`--bg-elevated` #0D121C at 72% over the ground) use frosted
  glass: `backdrop-filter: blur(22px) saturate(140%)` + 1px hairline
  `rgba(255,255,255,0.09)`. Header bar is the same glass at 78%.
- Hairlines: `rgba(255,255,255,0.09)` / strong `0.18`.

## Ink & Accent

- Ink `#F1F5F9`, muted `#B7C0CA`, subtle `#8B9CA4` (all AAA-leaning
  on obsidian for their sizes).
- Single accent `#B8FF3B` chartreuse; dark ink `#0C1403` on filled
  accent; `#8AC91E` accent lines; slate-cyan `#38BDF8` reserved for
  secondary diagram/data ink. Error `#F87171` only.

## Typography

- `Plus Jakarta Sans` (400–800) display and body.
- `Instrument Serif` token available for italic accents.
- `JetBrains Mono` for prices, metrics, step numbers, order IDs.

## Rules (unchanged from previous system)

- Single source of truth in `assets/config.js`; zero fabricated proof.
- Sequential `h1 -> h2 -> h3`; one h1 per page.
- Entities for punctuation/math in HTML; `{days}` tokens in data-id
  interpolated by site.js.
- Illustrative figures labelled example; premium claims only from
  config/copy already approved.
