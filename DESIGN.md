---
name: Sembery
description: Near-black void grid system with one chartreuse accent for an honest PLS-SEM results service
colors:
  bg: "#090A0F"
  surface-alt: "#11141D"
  ink: "#F3F4F6"
  ink-muted: "#8B92A5"
  line: "rgba(255, 255, 255, 0.08)"
  accent: "#E2FF54"
  accent-tint: "rgba(226, 255, 84, 0.16)"
  accent-line: "#E2FF54"
  bg-void: "#090A0F"
  bg-surface: "#11141D"
  bg-elevated: "#181C28"
  border-hairline: "rgba(255, 255, 255, 0.08)"
  text-primary: "#F3F4F6"
  text-muted: "#8B92A5"
  accent-primary: "#E2FF54"
  accent-glow: "rgba(226, 255, 84, 0.16)"
typography:
  display:
    fontFamily: "Syne, Plus Jakarta Sans, system-ui, sans-serif"
    fontSize: "clamp(2.4rem, 5vw, 3.9rem)"
    fontWeight: 700
    lineHeight: 1.05
    letterSpacing: "-0.02em"
  headline:
    fontFamily: "Syne, Plus Jakarta Sans, system-ui, sans-serif"
    fontSize: "clamp(1.7rem, 3.4vw, 2.4rem)"
    fontWeight: 700
    lineHeight: 1.12
    letterSpacing: "-0.015em"
  title:
    fontFamily: "Syne, Plus Jakarta Sans, system-ui, sans-serif"
    fontSize: "1.22rem"
    fontWeight: 700
    lineHeight: 1.12
    letterSpacing: "-0.015em"
  body:
    fontFamily: "Plus Jakarta Sans, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "15px"
    lineHeight: 1.65
  label:
    fontFamily: "Space Mono, ui-monospace, monospace"
    fontSize: "0.94rem"
    fontWeight: 600
    lineHeight: 1.4
rounded:
  sm: "8px"
  md: "12px"
  pill: "999px"
spacing:
  section: "clamp(52px, 8vw, 96px)"
  section-tight: "clamp(36px, 6vw, 64px)"
  wrap-x: "clamp(18px, 4vw, 36px)"
  card: "26px"
  grid-gap: "18px"
components:
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "#090A0F"
    rounded: "{rounded.sm}"
    padding: "12px 22px"
  button-primary-hover:
    backgroundColor: "{colors.accent}"
    textColor: "#090A0F"
    rounded: "{rounded.sm}"
    padding: "12px 22px"
  button-secondary:
    backgroundColor: "{colors.surface-alt}"
    textColor: "{colors.ink}"
    rounded: "{rounded.sm}"
    padding: "12px 22px"
  button-primary-sm:
    backgroundColor: "{colors.accent}"
    textColor: "#090A0F"
    rounded: "{rounded.sm}"
    padding: "9px 16px"
  chip-capacity:
    backgroundColor: "{colors.accent-tint}"
    textColor: "{colors.ink}"
    rounded: "{rounded.pill}"
    padding: "6px 12px"
  tag:
    backgroundColor: "{colors.accent-tint}"
    textColor: "{colors.ink}"
    rounded: "{rounded.pill}"
    padding: "3px 10px"
  card:
    backgroundColor: "{colors.surface-alt}"
    textColor: "{colors.ink-muted}"
    rounded: "{rounded.md}"
    padding: "26px"
  input-text:
    backgroundColor: "{colors.surface-alt}"
    textColor: "{colors.ink}"
    rounded: "{rounded.sm}"
    padding: "12px 14px"
  nav-link:
    textColor: "{colors.ink-muted}"
    rounded: "{rounded.pill}"
    padding: "8px 11px"
---

# Design System: Sembery

## Overview

**Creative North Star: "Inside Your Own SEM Diagram"**

Sembery is a static prototype of 18 built pages (index, layanan, cara-kerja, tentang, faq, komunitas, kontak, pesan, waiting-list, klaim, bayar, pesanan, status, resources, syarat, privasi, kebijakan, 404) generated under a pinned visual reset replacing the former docs/WORLD.md world. The thesis is built into the pictures: a student sits inside their own SEM diagram on a huge laptop, a magnifier over a berry branch whose paths are the path model. The system refuses the category defaults of purple-gradient SaaS heroes, stock smiling-student photos and guaranteed-pass claims.

The character is clean, airy and techy-friendly: a faint graph grid and top-center spotlight do the atmosphere work, deterministic HTML/CSS panels and Lucide icons carry the imagery, and one chartreuse accent is rationed to actions and small fills. Colour tokens live in exactly one place (assets/tokens.css); the pages themselves are the component record. Visitor-facing numbers are not visual tokens: prices, capacity, turnaround and contacts have a single data source in assets/config.js, from which the capacity chip, prices and day counts render, with prototype figures labelled as examples. Sections that would need real proof - testimonials, sample results, a publisher strip - stay hidden or absent until real data exists (config flags off in the prototype).

Where docs/WORLD.md and the build diverge, the build wins in this record: WORLD describes a hero email field, a prompt-style input, a logo strip and a stats row, but the built pages ship none of them (the stats-row styles exist unused in site.css), so they are not recorded as components here. The hex values in tokens.css are estimated from the reference screenshot and still await an eyedropper check before launch; they are recorded as built, not as verified.

**Key Characteristics:**
- Near-black void ground with faint grid, deterministic panels/diagrams, exactly one chartreuse accent
- Syne 700 display headings, Plus Jakarta Sans body, Space Mono data labels
- Glass cards (1px hairline, blur 12px, inset highlight); soft chartreuse glow on primary actions
- Lucide icons (grape brand mark included) and deterministic HTML/CSS visuals - no hand-drawn SVG scenes
- The berry branch drawn as the SEM path model: oval berries, thin branch paths, small indicator rectangles

## Colors

A closed palette pinned for the reset: void surfaces, near-white text, hairline white-alpha borders, and a single chartreuse voice.

### Primary
- **Chartreuse Accent** (#E2FF54): The one accent. Primary-button fill, capacity-chip dot, chartreuse small fills and stars, current-step fills, and - under the accent-line token at the same value - dashed circuit borders and timeline connectors.

### Neutral
- **Void** (#090A0F): Page ground behind the fixed grid/spotlight layer. **Surface** (#11141D): glass card/panel tint (72%) and resting notice fill. **Elevated** (#181C28): resting input fill, table header/row-header fill, nav hover fill.
- **Primary Text** (#F3F4F6): Headings, icon strokes (Lucide, currentColor), labels and borders that must read as structure (featured package card, error notice).
- **Muted Text** (#8B92A5): Body copy, descriptions, resting nav links and footer links.
- **Hairline** (rgba(255, 255, 255, 0.08)): The 1px card border (--border-hairline), dividers, table rules, header/footer rules; functional field borders strengthen to 16% text-primary.
- **Accent Glow Tint** (rgba(226, 255, 84, 0.16)): capacity chip, tags, summary box, dropzone, flagged table cells, text selection, and the field focus ring.
- **Chartreuse on void:** Accent fills always carry void (#090A0F) text - primary buttons, current-step dots, pressed language toggle.

### Named Rules
**The One Chartreuse Rule.** There is exactly one accent (Chartreuse, #E2FF54; --accent-primary, legacy alias --accent). It is spent only on primary actions, small fills, chip dots, current-step fills and dashed circuit lines - its rarity is the point. accent-line is the same value for borders and circuit strokes. Dark void text always sits on the accent fill.

**The Closed Palette Rule.** Colours come only from assets/tokens.css (the eight pinned void/chartreuse tokens plus legacy aliases remapped to them). No indigo/purple gradients and no second accent: the only gradients are the top-center spotlight and the 0.04 graph grid, and glass blur belongs to cards/panels - if a colour is not a token there, it does not ship.

## Typography

**Display Font:** Syne 700 (Google Fonts; fallback Plus Jakarta Sans)
**Body Font:** Plus Jakarta Sans (with system-ui, -apple-system, Segoe UI, sans-serif)
**Label/Mono Font:** Space Mono (Google Fonts) for labels/metadata/data - chips, tags, table heads, prices, totals, step numbers; field labels, nav and buttons stay Plus Jakarta Sans for task legibility

**Character:** Syne carries every heading at weight 700; Plus Jakarta Sans carries body and controls; Space Mono carries data. Headings stay tight and balanced; body text is small, muted (#8B92A5) and relaxed.

### Hierarchy
- **Display** (weight 700, clamp(2.4rem, 5vw, 3.9rem), line-height 1.05, letter-spacing -0.02em): h1 only - the page claim, Syne 700.
- **Headline** (weight 700, clamp(1.7rem, 3.4vw, 2.4rem), line-height 1.12, letter-spacing -0.015em): h2 section heads.
- **Title** (weight 700, 1.22rem, line-height 1.12, letter-spacing -0.015em): h3 card and step titles.
- **Body** (15px, line-height 1.65, muted #8B92A5): paragraphs and descriptions; ledes step up to 1.08rem, reading measures cap at 62ch (lede) to 68ch (.measure, .prose, FAQ answers). Strong text turns text-primary at weight 600.
- **Label** (weight 600, 0.94rem): field labels; nav links (0.95rem, weight 550) and buttons (0.98rem, weight 600) share the same semibold small-sans treatment. Numbers in chips, stats, prices and countdowns are Space Mono.
- **Large numbers** reuse the display register outside the heading scale: price at 1.9rem, summary total at 1.7rem, countdown at 2rem, all text-primary in Space Mono with tight letter-spacing.

### Named Rules
**The Syne Display Rule.** Headings are Syne at weight 700 and large (h1 clamp(2.4rem, 5vw, 3.9rem), h2 clamp(1.7rem, 3.4vw, 2.4rem), tight leading); emphasis comes from size, weight and near-white ink on the void. Body text stays small, muted and relaxed.

## Layout

Content sits in a centred wrap capped by the --maxw token (1180px) with fluid side padding (clamp(18px, 4vw, 36px)); WORLD's 1100-1200px range lands at 1180px. Sections are separated by space - padding clamp(52px, 8vw, 96px), or clamp(36px, 6vw, 64px) tight - not by rules; the only horizontal rules are the sticky header foot, the footer head and internal hairlines. The hero is a two-column grid (copy 1.02fr, art 0.98fr): large Syne 700 h1, one-line lede, chartreuse primary beside elevated secondary, then a trust list under a hairline. Body grids repeat at 18px gap: steps in 4 columns, cards in 3, splits and pricing in 2, the order form as content plus a sticky 330px summary rail (top offset 96px). Two breakpoints only, both max-width: at 960px the hero, split, bento, order layout and pricing collapse to one column and the hero reorders to headline, lede, actions, art, trust; at 720px steps and forms go single-column, the nav hides behind a menu button, and the footer stacks. Reading measures cap prose at 68ch.

## Elevation & Depth

Depth is the fixed void layer plus glass: a radial chartreuse spotlight at top-center and a faint 64px graph grid at 0.04 sit behind everything; cards and panels are translucent surface tint with backdrop blur(12px), a 1px hairline border and an inset top highlight. The accent glow tint - not drop shadows - marks the active or summarised state. The built shadows below are the whole vocabulary; there are no drop-shadow stacks.

### Shadow Vocabulary
- **Primary glow, rest** (box-shadow: 0 10px 24px rgba(226, 255, 84, 0.35)): under the lime primary button at rest - the one soft chartreuse glow.
- **Primary glow, hover** (box-shadow: 0 14px 28px rgba(226, 255, 84, 0.45)): primary button hover, nudged up 1px.
- **Current-step glow** (box-shadow: 0 6px 16px rgba(226, 255, 84, 0.4)): under the lime-filled dot of the current timeline step only.
- **Focus ring** (box-shadow: 0 0 0 3px var(--accent-glow)): field focus halo in chartreuse glow; it is a ring at zero offset, not elevation.
- **Help pill shadow** (box-shadow: 0 10px 24px rgba(11, 11, 11, 0.25)): the one neutral shadow, under the fixed help pill that appears at 960px and below. Recorded as built exception, not a general elevation step.

### Named Rules
**The Glass-at-Rest Rule.** Surfaces rest as glass: translucent --bg-surface fill, backdrop blur(12px), 1px solid var(--border-hairline), inset 0 1px 0 rgba(255, 255, 255, 0.06). Shadow appears as response - the soft chartreuse glow under the primary button and current timeline dot - plus one neutral shadow under the floating help pill, the single built exception.

## Shapes

Small radii on a diagram's geometry: 8px on buttons and inputs, 12px on cards, panels, dropzone and table wrapper, full pill on chips, tags, nav links, step dots, stepper dots and the language toggle. Corners are gently rounded, never sharp technical squares and never bubbly. Borders do the shaping: 1px hairline (white at 8%) on cards and fields, 2px dashed chartreuse on batch, dropzone, circuit and empty-state boxes, a 2px solid text-primary top rule on step cards, and 1.5px text-primary circles for step numbers and timeline dots. The brand mark is the Lucide grape icon in chartreuse. A 4px radius appears once, on the global focus outline; it is a one-off, not a radius step.

### Named Rules
**The Lucide Icon Rule.** Every icon is Lucide via CDN (<i data-lucide="...">, 1.5px stroke, rounded caps, one family); there are no hand-drawn inline SVG illustrations - hero/diagram/chat/queue visuals are deterministic HTML/CSS. The brand mark is the Lucide grape icon.

## Components

### Buttons
Tactile but quiet: one chartreuse action per view, elevated surface for the alternative.
- **Shape:** gently curved (8px radius), 1px transparent border so sizes line up with the secondary.
- **Primary:** Chartreuse fill, void text (0.98rem, weight 600), padding 12px 22px, soft chartreuse glow (see Elevation). Small form drops padding to 9px 16px at 0.92rem.
- **Hover / Focus:** hover lifts 1px and deepens the glow; the global focus-visible treatment is a 2px text-primary outline offset 3px. Disabled sits at 0.55 opacity with no lift.
- **Secondary / Ghost:** Elevated fill, text-primary text, 1px border that strengthens on hover. There is no ghost or outline variant in the build.

### Chips
- **Style:** Accent-glow tint fill, text-primary Space Mono text (0.86rem), chartreuse 1px border, full pill, padding 6px 12px, with an 8px chartreuse dot ringed in text-primary.
- **State:** The capacity chip is the live instance: its text (slots, days) renders from assets/config.js and prototype figures carry the word example. The smaller tag variant (0.78rem, padding 3px 10px) marks things like example pricing. A grey chip-chip style exists in CSS but is unused in the pages and is not part of the recorded system.

### Cards / Containers
- **Corner Style:** 12px radius.
- **Background:** Translucent --bg-surface (72%) glass with blur(12px) and inset top highlight; the order summary box and dropzone use accent-glow tint instead.
- **Shadow Strategy:** inset top highlight at rest (see Elevation) - hairline border plus blur is the separation.
- **Border:** 1px solid var(--border-hairline); hover turns the border chartreuse. The featured package card takes a 1px text-primary border instead, and the error notice takes a 2px text-primary border.
- **Internal Padding:** 26px on cards, 22px on the summary box, clamp(20px, 4vw, 34px) on step panels and circuit boxes.

### Inputs / Fields
- **Style:** Elevated fill, 1px border at 16% text-primary, 8px radius, padding 12px 14px, text-primary text at 0.97rem, text-primary caret. Labels above at 0.94rem weight 600 text-primary; hints at 0.87rem. Textareas start at 96px min-height and resize vertically.
- **Focus:** fill stays elevated, border turns chartreuse, and a 3px accent-glow ring replaces the outline (outline: none on fields only).
- **Error / Disabled:** invalid fields are flagged via aria-invalid by the stepper with the error notice (2px text-primary border); radios and checkboxes are 18px with chartreuse accent colour inside choice rows that highlight their border chartreuse on hover. The dropzone is a dashed 2px chartreuse box on accent-glow tint, radius 12px, centred. The order stepper is pill dots with circled numbers - past steps clickable, current step chartreuse-filled with a void numeral.

### Navigation
Sticky glass header (void at 84% plus blur 12px), footed by a 1px hairline. The brand pairs a 30px berry-branch mark with the wordmark at 1.18rem weight 650; nav links are pills (0.95rem, weight 550, muted) that fill Elevated on hover, and the current page is marked by text-primary text alone - no pill fill. At 720px the links collapse behind an elevated menu button into a vertical stack. The EN/ID toggle lives in the footer as a pill pair; the pressed side fills chartreuse with void text. A fixed text-primary help pill with void text floats bottom-right at widths of 960px and below, clearing the thumb zone with safe-area inset.

### FAQ Accordion
Hairline-ruled list: each question is a full-width summary row (1.02rem, weight 600, text-primary, 18px vertical padding) with a chevron that rotates 180 degrees when open; answers sit under it capped at 68ch. No boxes, no fill change on open.

### Signature Illustration
The recurring visual system is deterministic HTML/CSS, not drawn art: the hero is three overlapping frosted telemetry panels (model output, paths, reliability - example-labelled) tilted in perspective over a slow canvas constellation (#ambient-field, accent at 15%, reduced-motion still frame); the SEM diagram is CSS pill nodes with Lucide arrows and indicator ticks; circuit/chat/queue scenes are CSS medallions, bubbles and Lucide icons. A scrollable figure frame keeps the path diagram legible on phones (540px minimum).

## Do's and Don'ts

### Do:
- Do keep the ground void (#090A0F) under the faint grid/spotlight; carry imagery with deterministic HTML/CSS panels and Lucide icons (never hand-drawn inline SVG scenes), and spend chartreuse (#E2FF54) only on primary actions, small fills and dashed circuit lines, always with void text on the fill.
- Do set headings large, tight and bold in Syne (700) - h1 clamp(2.4rem, 5vw, 3.9rem) - over small muted Plus Jakarta Sans body text (15px, line-height 1.65), with Space Mono for data labels.
- Do build cards as glass surfaces: translucent --bg-surface, 1px solid var(--border-hairline), backdrop blur(12px), inset top highlight, 12px radius and 26px padding.
- Do give the primary button a chartreuse fill, void text, 8px radius and the soft chartreuse glow; pair it with the elevated secondary button for the alternative action.
- Do draw dashed 2px chartreuse borders for dropzone, batch and circuit boxes and for timeline connectors.
- Do keep ambient motion breathing at rest (breathe-float on hero panels with staggered delays, ambient-pulse on glow orbs/status dot; transform/opacity only, will-change: transform) inside prefers-reduced-motion: no-preference, so reduced-motion visitors get the still state. Scroll reveals use [data-reveal] + IntersectionObserver (threshold 0.12, one-way), hero excluded, with no-JS/reduced-motion fallbacks fully visible.
- Do source every shown number - price, slots, days - from assets/config.js, label prototype figures as examples, and hide proof sections until real data exists.

### Don't:
- Don't add a second accent, an indigo/purple gradient, or any hue outside the tokens in assets/tokens.css; the only gradients are the pinned spotlight/grid and the only glass is card/panel blur.
- Don't use stock photos or emoji as decoration.
- Don't show fake logos, reviews, counts or scarcity; if the real data is missing, hide the section.
- Don't use purple-gradient SaaS hero defaults or guaranteed-pass claims.
- Don't copy the reference template's logo, brand name, copy or artwork.
- Don't mix icon families; line icons stay one family at 1.5px stroke with rounded caps.
