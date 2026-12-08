---
name: Sembery
description: "Campus Collage — a student's thesis desk pinned together: taped paper scraps, sticky notes, and pen annotations on a flat plain-white desk. All 17 pages share the white token system; the landing wears the collage scraps, the other 16 keep flat sheet-page panel structures on the same tokens."
colors:
  desk: "#ffffff"
  paper: "#ffffff"
  paper2: "#f4f4f2"
  kraft: "#eceae6"
  ink: "#171512"
  ink-soft: "#403b34"
  muted: "#6e675d"
  line: "#e2e2e2"
  line-strong: "#a6a6a6"
  berry: "#8e2f52"
  berry-deep: "#671e3b"
  berry-ink: "#5e1a34"
  berry-tint: "#f7e3ec"
  berry-mid: "#b45f7c"
  pen: "#2456a6"
  sticky: "#ffd84d"
  tape: "rgba(225,225,225,.78)"
  fig-branch: "#4a443c"
  fig-leaf: "#8a8378"
  fig-construct: "#a84a68"
  fig-tag-stroke: "#c9b0bc"
  fig-name: "#221826"
  fig-indicator: "#463a52"
  stampmark-ground: "rgba(255,253,247,.55)"
  final-button-shadow: "rgba(0,0,0,.25)"
typography:
  display:
    fontFamily: "Figtree, system-ui, sans-serif"
    fontSize: "clamp(2.3rem, 4.6vw, 3.3rem)"
    fontWeight: 700
    lineHeight: 1.04
    letterSpacing: "-0.028em"
  headline:
    fontFamily: "Figtree, system-ui, sans-serif"
    fontSize: "clamp(1.55rem, 3vw, 2.15rem)"
    fontWeight: 700
    lineHeight: 1.18
    letterSpacing: "-0.02em"
  body:
    fontFamily: "Figtree, system-ui, -apple-system, 'Segoe UI', sans-serif"
    fontSize: "17px"
    fontWeight: 400
    lineHeight: 1.6
  label:
    fontFamily: "Figtree, sans-serif"
    fontSize: "0.88rem"
    fontWeight: 700
    letterSpacing: "0.04em"
  subhead:
    fontFamily: "Figtree, sans-serif"
    fontSize: "1.18rem"
    fontWeight: 700
  lede:
    fontFamily: "Figtree, sans-serif"
    fontSize: "1.12rem"
  brand:
    fontFamily: "Figtree, sans-serif"
    fontSize: "1.22rem"
    fontWeight: 700
  package-name:
    fontFamily: "Figtree, sans-serif"
    fontSize: "1.25rem"
    fontWeight: 700
  panel-title:
    fontFamily: "Figtree, sans-serif"
    fontSize: "1.3rem"
    fontWeight: 700
  mobile-display:
    fontFamily: "Figtree, sans-serif"
    fontSize: "1.6rem"
    fontWeight: 700
  language-title:
    fontFamily: "Figtree, sans-serif"
    fontSize: "1.55rem"
    fontWeight: 700
  price:
    fontFamily: "Figtree, sans-serif"
    fontSize: "2rem"
    fontWeight: 700
  button-text:
    fontFamily: "Figtree, sans-serif"
    fontSize: "1rem"
    fontWeight: 700
  step-title:
    fontFamily: "Figtree, sans-serif"
    fontSize: "1.05rem"
    fontWeight: 700
  list-text:
    fontFamily: "Figtree, sans-serif"
    fontSize: "0.96rem"
  reading-small:
    fontFamily: "Figtree, sans-serif"
    fontSize: "0.95rem"
  check-text:
    fontFamily: "Figtree, sans-serif"
    fontSize: "0.93rem"
  table-text:
    fontFamily: "Figtree, sans-serif"
    fontSize: "0.9rem"
  note-small:
    fontFamily: "Figtree, sans-serif"
    fontSize: "0.92rem"
  figure-coefficient:
    fontFamily: "Figtree, sans-serif"
    fontSize: "15px"
    fontWeight: 700
  figure-indicator:
    fontFamily: "Figtree, sans-serif"
    fontSize: "17px"
    fontWeight: 600
  figure-name:
    fontFamily: "Figtree, sans-serif"
    fontSize: "18px"
    fontWeight: 700
  figure-initial:
    fontFamily: "Figtree, sans-serif"
    fontSize: "19px"
    fontWeight: 700
rounded:
  square: "0"
  band: "3px"
  card: "4px"
  check: "5px"
  pill: "99px"
  circle: "50%"
spacing:
  sheet-inline: "clamp(10px, 2.5vw, 28px)"
  band-inline: "clamp(18px, 4vw, 44px)"
  band-block: "clamp(34px, 5vw, 58px)"
  band-block-tall: "clamp(48px, 6vw, 76px)"
  carahero-block-end: "clamp(40px, 6vw, 72px)"
  hero-gap: "clamp(28px, 4vw, 54px)"
  panel: "32px"
  callout: "16px 18px"
components:
  button-primary:
    backgroundColor: "{colors.berry}"
    textColor: "#ffffff"
    rounded: "{rounded.pill}"
    padding: "13px 24px"
  button-primary-hover:
    backgroundColor: "{colors.berry-deep}"
    textColor: "#ffffff"
  button-ghost:
    backgroundColor: "#ffffff"
    textColor: "{colors.berry-ink}"
    rounded: "{rounded.pill}"
    padding: "13px 24px"
  button-ghost-hover:
    textColor: "{colors.berry-deep}"
  chip:
    backgroundColor: "{colors.berry-tint}"
    textColor: "{colors.berry-ink}"
    rounded: "{rounded.pill}"
    padding: "7px 13px"
  chip-on-deep:
    backgroundColor: "#ffffff"
    textColor: "{colors.berry-ink}"
    rounded: "{rounded.pill}"
    padding: "7px 13px"
  nav-link:
    textColor: "{colors.ink-soft}"
    rounded: "{rounded.pill}"
    padding: "8px 11px"
  nav-link-hover:
    backgroundColor: "{colors.paper2}"
    textColor: "{colors.berry-ink}"
  tape:
    backgroundColor: "{colors.tape}"
    padding: "0px"
  sticky-note:
    backgroundColor: "{colors.sticky}"
    textColor: "{colors.ink}"
    rounded: "0px"
    padding: "16px 16px 14px"
  photocopy:
    backgroundColor: "#ffffff"
    textColor: "{colors.ink}"
    rounded: "0px"
    padding: "14px"
  stampmark:
    backgroundColor: "{colors.stampmark-ground}"
    textColor: "{colors.berry}"
    rounded: "{rounded.check}"
    padding: "4px 10px"
  band:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    rounded: "{rounded.band}"
    padding: "clamp(34px, 5vw, 58px) clamp(18px, 4vw, 44px)"
  band-tint:
    backgroundColor: "{colors.kraft}"
    textColor: "{colors.ink}"
    rounded: "{rounded.band}"
    padding: "clamp(48px, 6vw, 76px) clamp(18px, 4vw, 44px)"
  band-cool:
    backgroundColor: "{colors.paper2}"
    textColor: "{colors.ink}"
    rounded: "{rounded.band}"
    padding: "clamp(48px, 6vw, 76px) clamp(18px, 4vw, 44px)"
  checksheet:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    rounded: "{rounded.band}"
    padding: "0px"
  circled-flagged-cell:
    backgroundColor: "{colors.berry-tint}"
    textColor: "{colors.berry-ink}"
    rounded: "{rounded.circle}"
    padding: "9px 11px"
  check-button-pressed:
    backgroundColor: "{colors.berry-tint}"
    textColor: "{colors.berry-ink}"
    rounded: "{rounded.check}"
    padding: "10px 11px"
  figbox:
    backgroundColor: "#ffffff"
    textColor: "{colors.ink}"
    rounded: "{rounded.band}"
    padding: "16px"
  package:
    backgroundColor: "#ffffff"
    textColor: "{colors.ink}"
    rounded: "{rounded.card}"
    padding: "20px 22px 22px"
  package-featured:
    backgroundColor: "#ffffff"
    textColor: "{colors.ink}"
    rounded: "{rounded.card}"
    padding: "20px 22px 22px"
    border: "1px solid {colors.berry-mid}"
  addon:
    backgroundColor: "#ffffff"
    textColor: "{colors.ink}"
    rounded: "{rounded.card}"
    padding: "16px 18px"
  total-bar:
    backgroundColor: "{colors.paper2}"
    textColor: "{colors.berry-ink}"
    rounded: "{rounded.card}"
    padding: "14px 18px"
  honesty-band:
    backgroundColor: "{colors.kraft}"
    textColor: "{colors.ink}"
    rounded: "{rounded.band}"
    padding: "clamp(48px, 6vw, 76px) clamp(18px, 4vw, 44px)"
  final-band:
    backgroundColor: "{colors.berry-deep}"
    textColor: "#ffffff"
    rounded: "{rounded.band}"
    padding: "clamp(34px, 5vw, 58px) clamp(18px, 4vw, 44px)"
  language-segment-active:
    backgroundColor: "{colors.berry}"
    textColor: "#ffffff"
    rounded: "{rounded.pill}"
    padding: "9px 26px"
---

# Design System: Sembery

## Overview

**Creative North Star: "Campus Collage"**

A student's thesis desk pinned together — data sheet, SEM photocopy, sticky reminders — refusing both corporate SaaS polish and uncontrolled mess; the collage is chaotic in placement, exact in execution. The page ground is a flat plain-white desk (#ffffff) with no background gradient, grid, or hairline pattern on any page. On the landing page, individual paper scraps sit on that desk at small, deliberate rotations, held by tape strips, overlapped by a sticky note and a rotated CHECKED stamp, and annotated in pen blue and berry. On the other 16 pages the same white tokens carry flat panel structures inside one bordered sheet container (see Layout and the Appendix), with no rotation, tape, or panel shadows. Berry (#8e2f52 and its ramp) remains the brand accent; ink is near-black (#171512).

In the first viewport the visitor does not skim marketing: the left column makes an oversized plain claim (no highlight behind it), a two-line sub, the primary Start-an-order action with a live slot note and trust row; the right column is a taped checked dataset sheet rotated -1.2deg in the foreground, a sticky note overlapping its corner, a rotated CHECKED stamp straddling its bottom-left corner, the flagged cell circled in pen, and the SEM photocopy peeking behind it. The proof is unchanged in copy and interaction: ruler A—G, header row ticked, one missing value (LM1 for R-003) flagged and explained in plain language, captioned as an illustrative example, with three check buttons driving the note.

**Rollout status (read this first):** All 17 pages now wear the white token system. The landing page (index.html) wears it as Campus Collage scraps on the desk; the other 16 pages (404, bayar, cara-kerja, faq, kebijakan, klaim, komunitas, kontak, layanan, pesan, pesanan, privasi, status, syarat, tentang, waiting-list) have migrated to the same tokens (--bg and --sheet #ffffff, --sheet2 #f4f4f2, --band #eceae6, --ink #171512, --ink-soft #403b34, --muted #6e675d, --line #e2e2e2, --line-strong #a6a6a6, berry and pen ramps unchanged) while keeping their flat panel structures, now shadowless panels at 4px corners. There are no pending-rollout pages and no page still wears the retired Checked Sheet palette. The Appendix documents the migrated sheet-page primitives as white-token values with their shipped behaviours.

**Palette supersession:** The warm cream desk was replaced by a flat plain-white system; collage structure, rotations, tape, sticky note, stamp, copy, and interactions on the landing page are unchanged — palette only. On the migrated pages the palette change also flattened the panels (shadows deleted, 6px corners eliminated) as shipped.

The voice is calm, plain-spoken, and verifiable — a smart senior student, not a salesperson. One family (Figtree) does all the talking, with weight and tabular figures separating claim, instruction, and data. Berry is never mere decoration: it marks what is active, flagged, selected, or actionable, so colour itself performs a check; pen blue (#2456a6) is the annotator's hand (the circled cell, the check note, the FAQ chevron), not a second action accent. Honesty is built into the components rather than asserted around them: illustrative data is captioned, draft prices carry an Example tag and a per-price suffix, slot tallies are qualified as examples, and the kraft honesty band states that results are reported as they are — a not-supported hypothesis still counts as delivered. The reviewer stays anonymous in public copy (never named, never affiliated in copy). No testimonials or invented figures. The system refuses dark "joki" service styling, the black/red crypto look, purple-gradient SaaS washes, glass blobs, guaranteed-pass claims, and AI-generic hero art. Document titles use a "|" separator ("X | Sembery"; the landing title is "Sembery: SmartPLS results, checked and honest"). Visitor copy ships in English with an EN/ID segmented toggle at the bottom of the page; switching changes the words only, never the visitor's place, and the Indonesian copy addresses the visitor as "kamu".

**Key Characteristics:**

- Flat plain-white desk ground (#ffffff) with no background image on any page; meta theme-color #ffffff; sheetwrap max-width 1180px, content wrap 1060px. On the landing page each band, the header, and the footer is its own paper scrap on the desk; on the 16 migrated pages one bordered .sheet container (4px radius, flat) holds header, sections, and footer on the same desk.
- Berry owns state and action: primary buttons, the pressed check, the flagged cell ground, the selected language segment, live totals, and focus — never mere presence. Pen blue (#2456a6) annotates: circled cell outline, check-note text, FAQ chevron.
- Collage signature in the first viewport (landing only): taped checksheet rotated -1.2deg (tape strips at its top corners), SEM photocopy peeking behind it rotated 2.4deg, sticky note rotated 2.6deg overlapping the checksheet corner, CHECKED stampmark rotated -9deg straddling the bottom-left corner, flagged LM1 cell circled in pen, A—G ruler, a real semantic table, three check buttons, and an illustrative-example caption.
- Small disciplined rotations on the landing page only, never beyond the shipped angles: header -0.3deg, bands -0.3deg / +0.3deg (even), checksheet -1.2deg, photocopy 2.4deg, sticky note 2.6deg, figbox 1.1deg, packages -0.5deg / +0.5deg, add-ons -0.4deg / +0.4deg, community list 0.6deg, final band -0.5deg, language segment -0.6deg, footer 0.3deg, check note -0.4deg. Migrated sheet pages are unrotated.
- Near-sharp paper with pill controls: landing bands, checksheet, and figbox 3px; header, packages, add-ons, total bar, steps, community, footer 4px; migrated sheet-page panels, inputs, and the .sheet container itself 4px (no 6px radius remains anywhere); check buttons and the landing stampmark 5px; pills 99px; circles 50% only for step numerals, SEM constructs, and the pen circle around the flagged cell; coefficient tags at 4px radius inside the figure.
- One family: self-hosted Figtree 400—700 in latin and latin-ext; tabular-nums on every number — table, prices, totals, chips, slot lines, and figure coefficients. The full used size scale is enumerated in Typography and in the frontmatter.
- Shadows are landing-collage depth only, softened again to short blurs (header 0 10px 12px, photocopy 0 12px 12px, bands and figbox 0 14px 12px, checksheet 0 16px 14px, primary buttons 0 12px 18px) (the sticky note keeps its shipped 0 14px 28px shadow); migrated sheet-page panels are flat with a 1px edge and no shadow. See Elevation & Depth.
- Motion decorates, never gates: SEM paths draw in once when 30% visible (1.5s, staggered), and all content is fully visible and usable with JavaScript off (noscript fallbacks on every page) or reduced motion on.
- State stamps are no longer decorative labels above headings: the pill stamp survives only above counters on live/held panels (waiting-list Waiting, klaim Reserved, bayar Awaiting payment), above the komunitas join paragraph (Discord), above its paragraph on the three legal draft panels, as pesanan Paid above the order-id row, and as 404's banner Example. Headings and words carry the state everywhere else — kontak channels, cara-kerja timeline (actor text only), status alerts and timeline, bayar outcome panels, and all five 404 syspanels are stamp-less. See Components and the Appendix.
- Honest labelling is structural: Example tag, sheet caption, per-price example suffixes, and slot chips qualified as examples until real data replaces them.
- Rollout: complete. All 17 pages wear the white system (landing collage scraps plus migrated flat sheet pages sharing the same tokens).

Retired world (one line): "Checked Sheet" — one white sheet on a pale ruled grid (#e9eef3), flat and square — is fully retired; the migrated pages keep only its panel structures and behaviours, re-tokenised to the white system and documented in the Appendix.

## Colors

A plain-white palette: white paper scraps and a neutral-gray honesty band on a flat white desk ground, neutral ink grays, one berry ramp that carries every state, plus the collage materials — pen blue, saturated sticky yellow, and neutral clear tape. The berry tints do quiet duty (chip, pressed fill, discs); the saturated end of the ramp is spent only on action. The featured (Advanced) package takes no berry-tint wash: it stays white under a 1px berry-mid border on every page that shows it. Muted text steps up to soft ink on tinted surfaces (ruler, table row headers, state stamps, cool/tint band notes, dropzone small print) so secondary text never drops a contrast step on a tint.

### Primary
- **Berry** (#8e2f52): The action colour. Primary button fill, tick and flag icons, radio and checkbox accents, focus outline, the selected language segment, the Digital Literacy construct fill, the brand mark leaf, the CHECKED stampmark ink/border, and the new geometric brand mark. White text on it is 7.84:1.
- **Deep Berry** (#671e3b): Berry at full pressure — primary button hover, link hover, ghost-button hover text, the final band ground, and the SEM figure's arrowheads and coefficient numbers. White on it is 11.50:1.
- **Berry Ink** (#5e1a34): Berry darkened for text on tints — links, chip and tag text, end-label last cell, step numerals, add-on prices, and the live total.
- **Berry Tint** (#f7e3ec): Berry diluted for fills — slot chip ground, pressed check-button ground, step numeral discs, flagged cell ground, text-selection ground, the berry state-stamp ground, and the final-band button's hover ground.
- **Berry Mid** (#b45f7c): The ramp's working mid — chip, tag, and step-disc borders, the featured package border, the brand mark's two small circles, and the photocopy Academic Performance construct fill.

### Neutral
- **Desk** (#ffffff): The page ground outside the paper scraps — a flat plain-white desk with no background image (no radial light, no grid, no hairlines). The meta theme-color (#ffffff) matches it for browser chrome. On migrated pages the same values are named --bg (desk) and --sheet (container).
- **Paper** (#ffffff): The default scrap and panel ground — bands, the checksheet, the header, package bodies, the footer, the segmented toggle ground, and every migrated panel. It is plain white, sharing the desk ground; scraps and panels separate from the desk by borders, shadows (landing only), tape, and rotation, not by tint. The same #ffffff is used for check buttons, add-on/step grounds, packages, and text on berry.
- **Paper2** (#f4f4f2): The inset neutral ground — ruler strip, table head and row headers, total bar, cool bands (band--cool), nav hover, and the neutral state-stamp ground. On migrated pages this value is --sheet2.
- **Kraft** (#eceae6): The honesty band ground (band--tint) — a neutral-gray ground that sets the promise apart as a taped sheet of its own. (In this system band--tint means kraft, not a berry tint; migrated pages name the same value --band.) Capacity, draft, still-needed, bot, and fix callouts on migrated pages also sit on this ground.
- **Ink** (#171512): Headlines, brand, strong text, and sticky-note text (18.22:1 on paper; 13.17:1 on sticky).
- **Soft Ink** (#403b34): Body-secondary text — lede, ruled rows, navigation, FAQ answers, figure indicator labels, and secondary text on tinted surfaces (11.09:1 on paper).
- **Muted Ink** (#6e675d): Tertiary text on white grounds — captions, notes, hints, the detached language note, and footer fine print (5.58:1 on paper; 5.07:1 on paper2; 4.65:1 on kraft). On tinted surfaces (ruler, row headers, stamps, band notes, dropzone small print) the shipped styles step this up to soft ink instead.
- **Line** (#e2e2e2): The 1px hairlines that grid the paper: table cells, rows, FAQ dividers, package list rules, photocopy border.
- **Strong Line** (#a6a6a6): Firmer 1px frames for bands, the checksheet, packages, steps, figbox, ghost button, segmented toggle, the add-on cards, migrated panels and inputs, and the .sheet container. Also the scrollbar thumb (#a6a6a6) on a transparent track with a desk-coloured border.

### Collage materials
- **Pen Blue** (#2456a6): The annotator's hand — the 2.5px ellipse circling the flagged cell, the landing check-note text (borderless, transparent, italic pen text; no left bar), and the FAQ chevron. Annotation only; it never takes over action/state from berry.
- **Sticky** (#ffd84d): The saturated sticky-note ground. Text on it is ink at 13.17:1.
- **Tape** (rgba(225,225,225,.78)): Neutral clear tape strips — the landing checksheet's two top strips, the centred tape on every landing band, the sticky note's top tape, and the figbox's top-left tape. Decorative only (aria-hidden / pseudo-elements, pointer-events none); never a control, never text-bearing. Migrated sheet pages ship no tape.

### Figure colours (promoted frontmatter tokens)
Inline SVG figure literals are now first-class frontmatter colours under a fig- prefix, used by both SEM figures (landing photocopy peek and taped figbox):
- **fig-branch** (#4a443c): SEM branch strokes in neutral gray.
- **fig-leaf** (#8a8378): indicator circles in both figures — figbox indicator pairs (r13–17) and the photocopy peek's r6 indicator circles; no ellipses remain in either figure.
- **fig-construct** (#a84a68): the Learning Motivation construct fill in both figures and the figbox Academic Performance fill (white initials on it pass at 5.46:1); the photocopy Academic Performance construct remains berry-mid (#b45f7c).
- **fig-tag-stroke** (#c9b0bc): coefficient-tag strokes in the figbox.
- **fig-name** (#221826): construct names in both figures (18px/700).
- **fig-indicator** (#463a52): indicator labels in both figures (17px/600).
- **stampmark-ground** (rgba(255,253,247,.55)): the landing CHECKED stampmark ground.
- **final-button-shadow** (rgba(0,0,0,.25)): the final-band primary button shadow colour.

The photocopy and figbox grounds are paper (#ffffff); final-band paragraph text is #ffffff on deep berry (11.50:1), and honesty-row rules are rgba(103,30,59,.28). Text selection is berry tint ground with berry-ink text.
Contrast note (world-independent): every text/ground pairing above is shipped to pass WCAG AA; any new pairing must be verified AA before use. Recomputed for the plain-white values: ink on paper 18.22:1, ink on paper2 16.55:1, soft ink on paper 11.09:1, muted on paper 5.58:1 (4.65:1 on kraft, 5.07:1 on paper2), pen on paper 7.10:1, ink on sticky 13.17:1, berry-ink on berry-tint 10.25:1. White on berry (7.84:1) and white on deep berry (11.50:1) are unchanged because those hex values and the white text on them are unchanged.

### Named Rules
**The Active-Cell Rule.** Berry and its ramp (#8e2f52, #671e3b, #5e1a34, #f7e3ec, #b45f7c) mark only what is active, flagged, selected, or actionable: the primary action, the pressed check button, the flagged cell ground, the chosen package and add-ons, the selected language segment, state stamps on live/held panels, the featured package border, and the focus ring. Pen blue (#2456a6) annotates (circled cell, check note, FAQ chevron) and sticky/tape/kraft are collage materials, not state colours. If an element is merely present, it stays in neutral ink and lines. Emphasis is a state, never a decoration.
**The One Accent Rule.** The berry ramp is the only action hue beyond neutral ink grays, the collage materials (pen, sticky, tape, kraft), and the SEM figure literals (fig-branch #4a443c, fig-leaf #8a8378, fig-construct #a84a68, fig-tag-stroke #c9b0bc, fig-name #221826, fig-indicator #463a52). No second action accent, no purple gradient wash, no glass. If a new element needs emphasis, it borrows berry state styling; it never introduces another action hue.

## Typography

**Display Font:** Figtree (self-hosted variable 400—700, woff2 in latin and latin-ext subsets, with system-ui, -apple-system, "Segoe UI", sans-serif fallback)
**Body Font:** Figtree (same files, same fallback stack)
**Label/Mono Font:** None — data is Figtree with tabular-nums

**Character:** One voice, weighted. Tight-tracked 700 at display sizes reads as a printed thesis title; at body sizes it is plain instruction; in tables and tallies, tabular figures keep columns and prices aligned like a spreadsheet. There is no serif and no mono anywhere in the system — pen annotations are colour and the check note's weight, not a handwriting face. Paragraphs wrap pretty (p, .lede) and headings wrap balanced (h1, h2, h3) wherever the shipped styles declare it, so neither orphans nor ragged heading breaks are left to chance.

### Hierarchy
The full used scale, exactly as shipped in CSS, inline styles, and SVG figure text (also enumerated in the frontmatter): clamp(2.3rem, 4.6vw, 3.3rem), clamp(1.55rem, 3vw, 2.15rem), 17px, 2rem, 1.6rem, 1.55rem, 1.3rem, 1.25rem, 1.22rem, 1.18rem, 1.12rem, 1.05rem, 1rem, 0.96rem, 0.95rem, 0.93rem, 0.92rem, 0.9rem, 0.88rem, plus SVG figure text 15px, 17px, 18px, and 19px.
- **Display** (Figtree 700, clamp(2.3rem, 4.6vw, 3.3rem), line-height 1.04, letter-spacing -0.028em, balanced): The hero claim only, inside the left hero column (landing) or the compact carahero on migrated pages. At 560px and below it steps to a fixed 1.6rem. No highlight treatment sits behind it.
- **Headline** (Figtree 700, clamp(1.55rem, 3vw, 2.15rem), line-height 1.18 landing / 1.2 migrated pages, letter-spacing -0.02em, balanced): Section titles. The language-toggle heading overrides at a fixed 1.55rem inline on every page.
- **Subheads** (Figtree 700): h3 subheads at 1.18rem (row, timeline, and panel subheads; balanced wrapping), step-panel titles and the monogram at 1.3rem, package names at 1.25rem, the brand wordmark at 1.22rem, and step/FAQ/add-on titles at 1.05rem share one subhead voice at nearby sizes.
- **Body** (Figtree 400, 17px, line-height 1.6): Everything read. The lede runs 1.12rem in soft ink (pretty-wrapped); row, panel, draft-panel, note, and timeline paragraphs cap at a 68ch measure (landing: .row p, .honrow p, .note; migrated pages: the same plus .draftpanel p, status/claim/pay/fix/join/bot/form/step panel paragraphs, and .trow p). Step and package text runs 0.95—0.96rem in soft ink; notes, captions, errors, and the banner run 0.88—0.92rem (muted on white, ink-soft on tints and on the kraft honesty band).
- **Label and data** (Figtree 700, tabular-nums): ruler letters, tags, end-labels, slot chips, and state stamps at 0.88rem (the landing header chip keeps 0.88rem at 901px and above, padding 7px 11px); checked tables, stepper buttons, and hints at 0.9rem; the sticky note at 0.93rem/600 in ink (line-height 1.45) and check buttons at 0.93rem/600; the landing check note at 0.95rem/600 italic in pen blue (borderless, transparent ground); captions (.figcap/.sheetcap) at 0.88rem. Prices and the big state numerals (queue position, countdowns) step up to 2rem/700 tabular; the live total is 1.3rem/700 in berry ink. Inside the SEM figures, indicator labels are fig-indicator (#463a52) at 17px/600, construct names fig-name (#221826) at 18px/700, initials white at 19px/700, and coefficients deep berry at 15px/700 (frontmatter figure-* tokens).

### Named Rules
**The One-Family Rule.** Figtree is the only typeface in the system — display, body, controls, tables, sticky/check notes, and figure data alike. Differentiate with weight (400/600/700), tracking, colour (ink/pen/berry), and tabular-nums. Never add a serif, mono, or handwriting face to signal "data" or "annotation"; aligned numbers come from tabular figures, and annotation comes from pen colour and rotation.

## Layout

Flat white desk, then paper. The sheet wrapper caps at 1180px with fluid outer margins and inline padding (the sheet-inline spacing token); inside it, a 1060px content wrap centres every band's content. Two structures share the desk: on the landing page there is no single containing sheet — the sticky header, each band, and the footer are individual paper cards on the desk, each with its own border, shadow, small rotation, and (for bands) a centred tape strip. On the 16 migrated pages one .sheet container (white, 1px strong-line border, 4px radius, overflow hidden, no shadow) holds the sticky header bar, sections, and footer, so panels separate by their 1px edges and grounds, never by shadows. One first-band spacing rule is a final rule in each page's main stylesheet, appended at its end (.hero+.band on the landing page, .carahero+.band on sheet pages, padding-top clamp(56px,7vw,88px)), so it applies with JavaScript on; bands below the first keep the standard block padding below. Band padding is the band-block spacing token at the default step, with the cool and tint variants stepping taller: default .band block padding clamp(34px, 5vw, 58px) with band-inline clamp(18px, 4vw, 44px) horizontally; .band--cool and .band--tint override the block axis to clamp(48px, 6vw, 76px). The compact text-first hero (.carahero, migrated pages) pads clamp(26px, 4vw, 48px) inline-axis with a taller bottom of clamp(40px, 6vw, 72px). Band grounds recur: paper (default), paper2 (band--cool), kraft (band--tint, honesty band and its taped presence only), and the closing deep-berry final band. Primary state panels pad 32px; secondary callouts (draft, still-needed, bot, fix) pad 16px 18px. The landing header is sticky (top: 10px), a rotated paper card holding brand, section nav, slot chip, and the small primary CTA; the migrated header is a sticky top:0 bar inside .sheet with the same contents and no rotation.

Two-column bands use fluid fractions with the hero-gap token: hero 1.02fr/0.98fr (copy left, collagewrap right), what-you-get 0.92fr/1.08fr (list left, taped SEM figbox right). Pricing pairs packages at 1fr/1.12fr with a 24px gap and add-ons at 1fr/1fr with a 12px gap on the landing page (the shared sheet-page stylesheet still declares 18px for both grids, where neither grid is in the shipped DOM); steps are four ruled cells in one framed row at unequal columns 1fr 1fr 1.6fr 1fr on desktop. On migrated pages the kontak channels stack as divider rows (WhatsApp and Email as transparent rows under top hairlines, the Discord/community card featured with a berry-mid border), and the tentang people sit in one bordered box split at unequal divider columns (1.15fr / 0.85fr, 20px person padding). At 900px and below, hero, what-you-get, packages, add-ons, and ruled/honesty rows stack to one column, steps go two-across, and both header variants reflow into the same grid areas (brand / menu, chip / cta, nav / nav) with the nav collapsed behind a Menu button. In the landing collage at 900px and below the photocopy peek shrinks and rises less (top -58px, width 52%), the checksheet tape--tr strip relocates from the top-right to the bottom-right (bottom -18px, right 26px, width 84px, rotate 4deg), the sticky note becomes static (margin 16px 0 0 auto, rotate 1.6deg) so it no longer overlaps, and the collagewrap gains margin-top 64px to clear the peek. At 560px and below, steps go single-column under top hairlines, the display size steps to 1.6rem, and tables drop to a 320px minimum width inside their scrollers (the landing figbox scrolls horizontally with its SVG at a 460px minimum). Anchor landings are governed by html scroll-padding-top (88px desktop, 124px at 900px and below; landing 84px / 140px), with .tablewrap scroll-padding-inline 14px; a few panel and clause targets keep their own scroll-margin-top of 96px (step-panel headings, legal clause headings, and named panels on kontak and komunitas).

The EN/ID language toggle sits at the bottom of the page — its own centred band after the final berry band and before the footer — so language choice never competes with the offer. Density is a desk's: taped scraps (landing) or flat ruled panels (migrated pages), tabular tallies, captions under figures, and hairlines doing the organising work inside each scrap or sheet.

**Rollout:** complete on all 17 pages. The landing layout's scraps-on-desk structure is landing-only by design; the migrated pages use the .sheet container structure on the same tokens, flat panels and 4px corners throughout.

## Elevation & Depth

Layered paper on the landing page; flat panels everywhere else. On the landing page depth is stacking and rotation on the desk: the photocopy peeks behind the checksheet (z-index 0 under z-index 2), the sticky note overlaps the checksheet's corner (z-index 3), tape strips sit at z-index 5 (band tape z-index 3), and the stampmark straddles the checksheet corner at z-index 6. Shadows are neutral ink-tinted (rgba(23,21,18,...)), soft, and structural — each says "this scrap is lifted off the desk / the scrap beneath it", never "this UI is floating glass". Every landing scrap shadow now blurs at 20px or less, except the sticky note, which keeps its shipped 0 14px 28px shadow. On the 16 migrated pages panels are flat: the old panel shadows are deleted (.sheet, .checksheet, .figbox, state panels, form panels, and summary carry no box-shadow at all, only their 1px strong-line edge), and the only remaining shadows are the primary buttons (0 12px 24px), the table scroll cue, and the tape rules below where they exist.

### Shadow Vocabulary
- **Tape** ("box-shadow: 0 2px 5px rgba(23,21,18,.14)"; sticky-note tape "0 2px 4px rgba(23,21,18,.15)"): The small contact shadow under every tape strip itself (landing only).
- **Header card** ("box-shadow: 0 10px 12px rgba(23,21,18,.16)"): The sticky rotated landing header lifted off the desk. The migrated header bar has no shadow.
- **Photocopy peek** ("box-shadow: 0 12px 12px rgba(23,21,18,.18)"): The SEM photocopy sheet behind the checksheet.
- **Band** ("box-shadow: 0 14px 12px rgba(23,21,18,.18)"): Each landing content band as a scrap on the desk. Migrated bands are flat sections with a top hairline.
- **Figbox** ("box-shadow: 0 14px 12px rgba(23,21,18,.20)"): The taped SEM figure scrap in what-you-get.
- **Checksheet** ("box-shadow: 0 16px 14px rgba(23,21,18,.22)"): The hero dataset sheet, topmost scrap under the sticky note and stamp.
- **Sticky note** ("box-shadow: 0 14px 28px rgba(23,21,18,.22)"): The sticky reminder overlapping the checksheet. Unchanged by the softening pass; the one landing shadow that still blurs past 20px.
- **Primary button** ("box-shadow: 0 12px 18px rgba(103,30,59,.30)" landing; "0 12px 24px rgba(103,30,59,.28)" migrated pages): A berry-tinted lift under the one filled pill.
- **Button on deep band** ("box-shadow: 0 12px 18px rgba(0,0,0,.25)" landing; "0 12px 24px rgba(0,0,0,.25)" migrated pages; colour token final-button-shadow): The white closing pill on deep berry keeps a neutral dark lift.
- **Table scroll cue** ("box-shadow: inset -18px 0 12px -12px rgba(23,21,18,.25)" landing; ".28" migrated pages): An inset shadow at the checked table's right edge signalling horizontal scroll when the table overflows.
- **Flat panels (migrated pages)** ("box-shadow: none"): .sheet, .checksheet, .figbox, state/form/summary panels, and channel rows carry no shadow; separation is the 1px edge, ground, and spacing.

**Grain note:** the landing stylesheet defines .paper-grain and .grain (fixed, opacity .05, multiply, z-index 60), but the shipped index.html DOM instantiates neither class — treat grain as defined-but-unused on this surface; do not claim a visible grain overlay, and do not add one without a shipped DOM change.

### Named Rules
**The Collage-on-Desk Rule.** Depth is paper stacking on the desk: photocopy (z 0) behind checksheet (z 2), sticky note (z 3) overlapping, tape and stampmark above. Each landing scrap carries one neutral shadow and one small rotation from the shipped angle set. Migrated pages stay flat by the same rule's other half: a panel that needs emphasising gains a berry-mid border or a tint ground, never a shadow. Nothing is glass, nothing floats without a paper reason, and rotations never exceed the shipped values — collage energy with disciplined spacing.

## Shapes

Near-sharp paper, pill controls, honest tape. Landing bands, the landing checksheet, and the figbox take 3px corners behind a 1px strong-line frame; the landing header, packages, add-on cards, steps frame, community list, total bar, and footer take 4px. On migrated pages every panel, input, and the .sheet container itself takes 4px corners — the former 6px sheet radius is eliminated everywhere and no shipped rule uses it. Check buttons and the landing stampmark sit at 5px; coefficient tags inside the SEM figure are 4px rectangles. The sticky note and the photocopy peek are square-cornered paper (0px radius) — a sticky pad and a photocopy sheet are not rounded cards. State stamps, tags, chips, and the layanan add-on cells are pills at 99px with 5px 10px padding and 1.2 line-height. Anything chosen or pressable is a pill at 99px: buttons, slot chips, the Example tag, the language segment, the skip link, the menu button, even the scrollbar thumb. Circles (50%) are reserved for step numerals, the three berry constructs in the figure, and the pen ellipse drawn around the flagged cell (border-radius 50% on the cell's ::after). The featured package earns emphasis with a 1px berry-mid border instead of extra rounding. Packages open with a ruled end-label strip — a spec header divided by hairlines whose last cell is berry ink — the closest thing here to a spreadsheet's column header band. Package cards are clean in the shipped DOM: rotation only, no tape strips (see Components; the stylesheet's .pkg .tape rule matches nothing in the shipped package DOM and is inert).

### Named Rules
**The Near-Sharp Rule.** Landing paper scraps (bands, checksheet, figbox) take 3px corners; framed cards (header, packages, add-ons, steps, community list, total bar, footer) and every migrated panel take 4px; check buttons and the stampmark take 5px; figure coefficient tags 4px; sticky note and photocopy peek 0px. Controls that are pressed or chosen (buttons, chips, tags, stamps, segmented toggle, skip link) are pills at 99px. Near-sharp paper, pill controls — never soften a scrap into a blob or square off a control, and never reintroduce the retired 6px sheet corner.

## Components

### Buttons
- **Shape:** Pill (99px radius), 700 weight at 1rem, inline icon gap 9px, transitions over 0.25s on the sheet ease (cubic-bezier(.22,1,.36,1)).
- **Primary:** Berry fill (#8e2f52), white text, padding 13px 24px, berry-tinted shadow (landing 0 12px 18px rgba(103,30,59,.30); migrated pages 0 12px 24px rgba(103,30,59,.28)). Hover deepens to #671e3b, lifts 1px, and tilts -0.5deg (translateY(-1px) rotate(-.5deg)) — the one sanctioned hover tilt. The small header variant is 9px 18px at 0.95rem.
- **CTA labels:** Header and hero primaries keep the startOrder label ("Start an order" / "Mulai order"). The closing final-band primary on pages with a final band, and the legal-page hero primaries, use the finalOrder label instead ("Begin your order" / "Mulai order kamu"), so the last ask on a page reads as a commitment, not a restart.
- **Secondary / Ghost:** White fill, berry-ink text, 1px strong-line border; hover moves the border to berry and the text to deep berry. Used for "See how it works" beside the hero primary. A disabled ghost on migrated pages (forthcoming channels) overrides to a berry-tint ground with berry-ink text behind a berry-mid border at full strength (no opacity wash); see the Appendix.
- **Focus:** Global visible ring — 3px berry outline, 2px offset, 3px radius — on every interactive element; the closing band's button switches the ring to white so it survives on deep berry.

### Chips and Tags
- **Slot chip:** Berry-tint fill, berry-mid border, berry-ink 700 text at 0.88rem with tabular figures, padding 7px 13px. It always carries its qualifier ("3 slots open — example") in the header, the total bar, and the closing band. On the deep berry band the same chip inverts to white fill with a white border. At 901px and above on the landing page the header chip padding steps to 7px 11px; its size stays 0.88rem.
- **Example tag:** White fill, berry-mid border, berry-ink 700 at 0.88rem, padding 5px 10px, line-height 1.2, sitting inline after the pricing headline so draft pricing can never be misread as final. The layanan add-on cells wear the same pill (berry-tint ground variant).
- **Ruler and end-labels:** The checksheet ruler and the package end-label strip set at 0.88rem/700; the ruler's letters are soft ink on paper2 (stepped up from muted on the tint), the end-label's last cell is berry ink.

### Tape (signature material, landing only)
- **Base strip (.tape):** Absolutely positioned rectangle, 104px — 26px, background rgba(225,225,225,.78), shadow 0 2px 5px rgba(23,21,18,.14), z-index 5, pointer-events none. Always aria-hidden (or a decorative pseudo-element); never interactive, never text-bearing.
- **Checksheet variants:** tape--tl at top -22px, left 18px, rotate -4deg; tape--tr at top -22px, right 18px, rotate 5deg. At 900px and below tape--tr relocates to bottom -18px, right 26px, width 84px, rotate 4deg (top: auto), so the strip stays on the sheet edge when the collage restacks.
- **Band tape:** Not an element — the ::before pseudo-element on every landing .band: 112px — 26px, centred (left 50%, translateX(-50%) rotate -2deg), top -13px, z-index 3, same tape ground and shadow. It is how every landing band reads as taped to the desk. Migrated bands have no tape.
- **Sticky-note tape:** The ::before pseudo-element on .stickynote: 74px — 22px, centred, top -11px, translateX(-50%) rotate -2deg, shadow 0 2px 4px rgba(23,21,18,.15).
- **Figbox tape:** A real .tape span inside .figbox at top -13px, left 38px, rotate -5deg.
- **Packages — no tape (shipped DOM reality):** The shipped .pkg cards contain no tape spans and are clean rotated cards. The stylesheet still carries a .pkg .tape rule (top -2px, centred, 92px — 22px, z-index 6) but it matches nothing in the shipped DOM and is inert — do not document or build package tape from it.

### Sticky Note
The hero reminder: a square-cornered sticky scrap, 210px wide, background #ffd84d, italic ink 600 at 0.93rem (line-height 1.45, font-style italic as shipped), padding 16px 16px 14px, margin -26px 0 0 auto so it overlaps the checksheet's lower corner, rotate 2.6deg, shadow 0 14px 28px rgba(23,21,18,.22), z-index 3, with its own tape strip (::before, above). Copy is a plain prompt. At 900px and below it goes static (no overlap): margin 16px 0 0 auto, rotate 1.6deg.

### Photocopy Peek
The sheet behind the sheet: an absolutely positioned photocopy scrap peeking out from behind the checksheet — top -96px, right -14px, width 64%, background #ffffff, 1px line border, padding 14px, rotate 2.4deg, shadow 0 12px 12px rgba(23,21,18,.18), z-index 0 (behind the checksheet's z-index 2). Its inline SVG is aria-hidden decoration: straight gray branch lines (fig-branch #4a443c; L-segment stems, no curves), three constructs (Digital Literacy berry #8e2f52, Learning Motivation fig-construct #a84a68, Academic Performance berry-mid #b45f7c), and indicator circles (r6, fig-leaf #8a8378) — neither figure uses ellipses. At 900px and below: top -58px, width 52%. The collagewrap (.collagewrap, position relative, margin-top 6px) is the stacking parent; at 900px and below it gains margin-top 64px so the peek clears the copy above.

### Stampmark (CHECKED, landing hero)
The rubber stamp: absolutely positioned at left 18px, bottom -16px — straddling the checksheet's bottom-left corner — z-index 6, 2px solid berry border and berry 700 text at 0.9rem with letter-spacing .14em, padding 4px 10px, radius 5px, rotate -9deg, opacity .82, pointer-events none, background stampmark-ground rgba(255,253,247,.55). Shipped copy is "CHECKED", aria-hidden. This landing stampmark is a rotated rubber stamp on the checksheet; it is distinct from the pill state stamp on migrated pages (see Appendix) — same word family, different object: never restyle one into the other. The pill state stamp is no longer placed above headings as a generic label anywhere; where it survives it sits above a counter or paragraph on live/held panels (see Appendix for the per-surface placements).

### Header / Top Card and Sheet Header Bar
Two shipped variants share one contents contract. Landing: a sticky rotated paper card (not a translucent bar): position sticky, top 10px, z-index 20, background paper, 1px strong-line border, radius 4px, shadow 0 10px 12px rgba(23,21,18,.16), padding 13px clamp(16px,3vw,26px), rotate -0.3deg. Migrated pages: a sticky top:0 bar inside .sheet, white, border-bottom 1px line, no radius, rotation, or shadow, padding 14px clamp(18px,4vw,44px). Both carry the same brand mark and the canonical six-link section nav (Results, How it works, Services, About, FAQ, Community; the landing header adds an in-page "The problem" anchor first and uses in-page anchors for Results and Services), the slot chip, and the small primary CTA (startOrder label). Section links are soft-ink 600 pills (0.95rem, 8px 11px) that fill paper2 and turn berry ink on hover. The header main nav marks the visitor's own page with aria-current="page" (landing header none, since its Results/Services links are in-page anchors; kontak is not in the header nav). At 900px and below both variants untilt/flatten (top 0) and become the same grid areas: brand / menu, chip / cta, nav / nav; the nav hides behind a pill Menu button (aria-expanded, aria-controls="main-nav") and opens as a ruled row under the header (nav.open).

### Brand Mark
The geometric mark shipped in every header (and the footer wordmark): a berry almond leaf (path fill #8e2f52) with a white vertical vein stroke, flanked at its base by two berry-mid circles (r3, #b45f7c), 26px square beside the 1.22rem/700 "Sembery" wordmark. It replaced the earlier berry-branch-and-leaves drawing; the two small berry-mid circles are the berries, the white vein is the leaf's spine. Decorative SVG (aria-hidden) inside the labelled brand link.

### Checksheet Collage (signature composition)
The hero's right column is a stacked collage, back to front: .photocopy (z 0, peeking top-right), .checksheet (z 2, rotate -1.2deg, radius 3px, 1px strong-line border, background paper, shadow 0 16px 14px rgba(23,21,18,.22), overflow visible so its tape and stamp can straddle the edges), .stampmark (z 6, bottom-left corner), and .stickynote (z 3) overlapping the lower corner. Inside the checksheet: two tape strips (tape--tl / tape--tr, above), a column ruler (A—G, soft-ink 700 at 0.88rem with wide tracking on paper2, aria-hidden), a real semantic table (caption, scoped column and row headers, 0.9rem tabular figures, 1px line cells; the table keeps min-width 460px inside its horizontal scroller, dropping to 320px at 560px and below, with scroll-padding-inline 14px on the scroller), a column of three check buttons, and the stationed check note. The table caption states plainly that the data is an illustrative example, not a real student's. Overflow is visible on the checksheet itself (the table scroller clips its own table, not the collage furniture). On migrated pages .checksheet is a flat ruled panel (4px radius, no shadow) wherever the dataset preview is reused; see the Appendix.

### Circled Flagged Cell and Pen Annotations
- **Flagged cell:** Berry-tint ground, berry-ink 700 text, position relative — and circled, not outlined: its ::after draws a pen ellipse (inset 3px -3px, 2.5px solid pen blue #2456a6, border-radius 50%, rotate -4deg, pointer-events none). The flag icon sits in the Check column where other rows tick. This pen circle replaces the prior world's inset berry outline — berry-tint ground + pen circle is the shipped treatment.
- **Check note (landing):** No box and no left bar — border: 0, transparent ground, no radius, padding 12px 14px, margin 0 12px 14px, rotate -0.4deg, and italic pen-blue 600 text at 0.95rem — the annotator's sentence under the checks, ruled like a margin note rather than a card. The sheet-page .checknote is a different treatment (1px line border, 4px radius, sheet2 ground, soft ink, no italic); do not copy the landing note onto sheet pages or vice versa.
- **Check buttons (interaction contract, unchanged):** The three checks (header row present / one missing value flagged / no respondent names found) behave as a pressed-state group: the pressed button takes berry-tint ground, berry-mid border, and berry-ink text (aria-pressed="true"); the rest are white with a transparent border (hover reveals a line border; radius 5px, padding 10px 11px, 0.93rem/600 soft ink). Pressing a check rewrites the check note in plain language for that check — defaulting to the flagged missing value (LM1, column D, missing for R-003) — and pressing also swaps the note's language with the EN/ID toggle. Everything is operable by keyboard and screen reader; the ruler is the only decorative part.

### Rotated Bands (landing) and Flat Bands (migrated pages)
Landing: every content section is a .band scrap: background paper, 1px strong-line border, radius 3px, shadow 0 14px 12px rgba(23,21,18,.18), padding clamp(34px,5vw,58px) clamp(18px,4vw,44px), margin clamp(22px,3.5vw,40px) 0, rotate -0.3deg; even bands (nth-of-type(even)) rotate +0.3deg; .band--cool and .band--tint override the block padding to clamp(48px,6vw,76px). Each band carries the centred ::before tape strip (above). Variants: band--cool swaps the ground to paper2; band--tint swaps it to kraft (the honesty band). The closing band adds .final (berry-deep ground, rotate -0.5deg — its rotation wins over the even-band rule by source order in the shipped stylesheet). Bands are the reading order; the desk shows between them. Migrated pages: .band is a flat section inside .sheet — same 34px/58px block padding and tall cool/tint override, a 1px line top border instead of a frame, no shadow, rotation, or tape; band--cool is sheet2 and band--tint is --band (kraft value).

### Cards and Containers
- **Packages:** Clean rotated cards on the landing page — no tape in the shipped DOM (see Tape). White-paper ground (#ffffff), 1px strong-line border, radius 4px, overflow hidden, rotate -0.5deg (Basic); behind a ruled end-label strip (0.88rem/700, hairline-divided cells, last cell berry ink), body padded 20px 22px 22px. The featured (Advanced) package keeps a white ground (#ffffff) with a 1px berry-mid border and rotate +0.5deg — emphasis by border colour only, not by a berry-tint wash, rounding, shadow, or tape; the same 1px berry-mid treatment marks the featured package on migrated pages and the layanan current-state row (.staterow.is-current).
- **Add-ons:** Full-card labels on #ffffff behind a 1px strong-line border at radius 4px, padding 16px 18px, rotate -0.4deg (first) / +0.4deg (second) on the landing page, with a native 20px checkbox at accent-color berry and the price right-aligned in berry ink tabular. Inside the migrated order form's step panel they flatten to borderless rows (see Appendix).
- **Total bar:** Paper2 ground, 1px strong-line border, radius 4px, padding 14px 18px; the live total sets at 1.3rem/700 in berry ink with tabular figures, flanked by its label and the slot chip.
- **Inputs and choice:** The landing surface itself has no text inputs (choice is made with native radios/checkboxes); the shipped order form lives on pesan.html and its field primitives are in the Appendix. Package radios are 19px native radios inside a clickable label; add-on checkboxes are 20px native checkboxes inside full-card labels. Both take accent-color berry (#8e2f52), keep native keyboard behaviour, and inherit the global focus ring. The live total recomputes on change: base package plus the interpretation add-on (Rp500rb when ticked), then express multiplies by 1.25, formatted in Indonesian dot-thousands (Rp1.000.000). The total label names the chosen package.

### Taped Figbox / SEM Figure Pocket
The what-you-get figure is a berry path model on a taped photocopy scrap: background #ffffff, 1px strong-line border, radius 3px, padding 16px, rotate 1.1deg, shadow 0 14px 12px rgba(23,21,18,.20), with one real tape span at top -13px, left 38px, rotate -5deg. Inside: three constructs (Digital Literacy #8e2f52, Learning Motivation fig-construct #a84a68, Academic Performance fig-construct #a84a68 in this figure; white 19px/700 initials on each) with fig-name (#221826) 18px/700 names, fig-indicator (#463a52) 17px/600 indicator labels beside gray indicator circle pairs (fig-leaf #8a8378, r13–17; no ellipses remain in either figure), straight fig-branch (#4a443c) connector lines, and three straight berry paths (.sem-path lines, stroke #4a443c 3.4px, #671e3b marker arrowheads kept) carrying white coefficient tags (4px radius, fig-tag-stroke #c9b0bc stroke, deep-berry 15px/700 tabular numbers). Motion is a single draw-in: when the figbox is 30% on screen, an IntersectionObserver adds the run class and the three paths stroke themselves over 1.5s on the sheet ease, staggered 0s / 0.25s / 0.45s (gated by .figbox.run under @supports). The draw is strictly decorative — without JavaScript, under the @supports fallback, or with reduced motion, the figure simply rests fully drawn. At 560px and below the figbox scrolls horizontally (overflow-x auto) with its SVG at a 460px minimum width. Its caption labels the coefficients illustrative, matching the hero sheet's honesty cue. On migrated pages .figbox is the same straight-line circle figure as a flat 4px panel with no tape, rotation, or shadow (the tentang berrypanel wears it with the same circles and lines).

### Steps
Four ruled cells in one framed row (white, radius 4px, 1px strong-line border, overflow hidden) at unequal desktop columns 1fr 1fr 1.6fr 1fr: each cell pads 22px 18px behind a left hairline, and the numeral now sits inline with its heading — a 34px berry-tint disc (berry-mid border, berry-ink 700 tabular, 50% radius) aligned on the title's first line (inline h3), followed by 0.95rem soft-ink text — no disc-over-heading stack. At 900px the frame goes two-across with top hairlines on the second row; at 560px it stacks single-column. As shipped, the berry-tint ground on the third cell (.steps li:nth-child(3)) is a final rule in the landing page's main stylesheet, appended at its end, so it applies with JavaScript on and the third cell rests on berry-tint while the other three cells rest on white. The migrated form stepper is a different object (pills with small discs; see Appendix), and the cara-kerja/status timelines carry state in a meta column (see Appendix).

### Kraft Honesty Band
The promise band is a kraft scrap: band--tint ground (#eceae6) with the tall band block padding, the usual centred tape and -0.3deg/+0.3deg band rotation on the landing page, ruled rows (.honrow) whose hairlines are rgba(103,30,59,.28) (a deepened berry rule, top border on .honlist and bottom border on each row). Each row pairs a title (berry tick icon) with soft-ink text: results reported as they are (a not-supported hypothesis still counts as delivered; data is never altered to change an outcome), the thesis stays the student's, and data stays private. On kraft, notes and figure captions step up to soft ink for legibility. This band carries the product's core policy as a designed scrap, set off by kraft so it reads as a vow taped to the desk, not as fine print.

### FAQ Accordion
Six hairline-divided items. Each question is a full-width 700 button (1.05rem, 19px 4px padding) with a pen-blue chevron (color #2456a6) that rotates 180deg over 0.3s when expanded; answers sit in soft ink capped at 68ch and toggle independently (aria-expanded, aria-controls, hidden panels). Closed by default, every answer remains reachable by keyboard and is announced by its button; with JavaScript off a noscript fallback shows every answer and the mobile nav. Interaction contract unchanged; only the chevron colour is pen blue.

### Community List
A rotated paper card (radius 4px, 1px strong-line border, background #ffffff, padding 8px 18px, rotate 0.6deg) holding ticked and flagged rows in soft ink 600: announcements and student Q&A are ticked; sharing datasets or personal data there is flagged. The flagged row borrows the sheet's warning icon in berry, so the one prohibition reads at a glance.

### Berry Final Sheet
Deep berry (#671e3b) closes the desk: a .band.final scrap (rotate -0.5deg, berry-deep border to match) with white headline, #ffffff paragraph capped at 60ch, a white pill button with deep-berry text (hover ground berry tint, shadow final-button-shadow rgba(0,0,0,.25) at 18px blur landing / 24px migrated), the finalOrder label ("Begin your order"), and the white variant of the slot chip beside it. Focus inside this band is a white outline, the single deliberate exception to the berry ring. Pages without a final band close on their last section or the language toggle instead.

### Language Toggle
A centred band at the page bottom, after the final berry band and before the footer, holds the EN/ID segmented control: a paper pill frame (1px strong-line border, 4px padding, rotate -0.6deg) with two 700 pills (9px 26px); the pressed segment fills berry with white text (aria-pressed). Behaviour as built (world-independent, unchanged): the page ships as English static copy; the script rewrites every marked string from its Indonesian dictionary, sets the document language, re-renders the check note and the pricing total in the new language, and remembers the choice on the device (localStorage) for the next visit. The note under the toggle (muted, 0.92rem, capped at 56ch) promises that switching changes the words only, never the visitor's place in any queue — the toggle is a reading aid, not a transaction. Indonesian copy addresses the visitor as "kamu" throughout. English is the default; ID is the toggle.

### Footer
Quiet desk furniture on the landing page (paper scrap, 1px strong-line border, radius 4px, rotate 0.3deg) and a flat bottom bar inside .sheet on migrated pages (top hairline, no rotation or shadow). Both variants carry the brand wordmark at 1.05rem, then the same two navs: a seven-link Footer nav (Results, How it works, Services, About, FAQ, Community, Contact; Services points at index.html#pricing, or #pricing on the landing page itself) and a Legal nav (Terms, Privacy, Lateness and refunds). Links are soft ink 600 with berry-ink hover; fine print is muted. The footer main nav marks the visitor's own page with aria-current="page" where its link targets that page (the layanan footer Services link points at the landing pricing anchor, so layanan marks only its header nav), and the Legal nav marks its own page on the three legal pages. Nothing in the footer competes with the closing band above it.

### World-independent rules (restated for the white system)
- **Accessibility/contrast:** WCAG AA for every text pairing (see Colors for shipped ratios); a 3px berry focus ring at 2px offset (3px radius) on every interactive element, switching to white inside the berry-deep final band; a skip link that lands at top 12px on focus; html scroll-padding-top for anchored landings (88px / 124px at 900px and below; landing 84px / 140px). Tables keep scoped headers and a horizontal scroller (460px minimum, 320px at 560px and below). Icon-only meaning is never colour alone — checks, flags, stamps, and states also carry words, icons, or position.
- **Reduced motion and no-JS:** Under prefers-reduced-motion the shipped stylesheet sets scroll-behavior auto and kills all animation and transition (animation/transition none, !important on the universal selector). The SEM draw also respects it. Every page ships a noscript fallback (FAQ answers visible, mobile nav shown with the Menu button hidden; the order-form steps unhidden), so content never depends on motion or JavaScript to be readable or operable; rotations are resting transforms, not animation.
- **Honesty and example labelling:** Illustrative data is captioned in place ("Illustrative example — not a real student's data"); figure coefficients are captioned illustrative; draft pricing carries the Example tag, a per-price example suffix, and the pricing note; slot chips and turnaround lines are qualified as examples. No testimonials, no sample results presented as real, no invented figures, no guaranteed outcomes. A not-supported hypothesis is still a delivered result; data is never altered to change an outcome. Datasets never go through the community server. No payment is taken while someone is only on the waiting list.
- **Anonymous reviewer:** Public copy never names the reviewer or asserts an institutional affiliation; expertise is claimed as "expert-reviewed" only.
- **Interaction contracts (unchanged by the migration):** check buttons are an aria-pressed group rewriting the plain-language note; FAQ items toggle independently with aria-expanded/aria-controls and hidden panels; pricing recomputes base + interpretation, then 1.25 for express, in Indonesian dot-thousands, and names the package; choice controls are native radios/checkboxes with accent-color berry under the global focus ring; the Menu button (900px and below) toggles the nav with aria-expanded/aria-controls; the language toggle swaps words only, re-renders the check note and total, and persists locally. Copy, structure, and interactions are unchanged from the prior worlds — only the visual tokens, panel flatness, and stamp placements changed.

## Do's and Don'ts

### Do:
- Do keep the desk-and-paper structure: flat plain-white desk (#ffffff) on every page; rotated taped scraps with sticky note, photocopy peek, and stampmark on the landing page within the shipped angle set; flat 1px-edged panels inside the .sheet container on migrated pages.
- Do reserve the berry ramp for action and state — primary buttons, pressed checks, the flagged cell ground, live state stamps, the featured package border, the selected segment, live totals, and focus (see The Active-Cell Rule); reserve pen blue for annotation.
- Do label illustrative content as illustration in the same breath: sheet caption, Example tag, per-price example suffixes, and slot tallies qualified as examples, until real data replaces them.
- Do set every number — table cells, prices, totals, chips, slot lines, coefficients — in Figtree with tabular-nums.
- Do keep a visible focus ring everywhere: 3px berry outline at 2px offset, switching to white on the berry-deep final band.
- Do let motion decorate only: the SEM figure path draws in once when seen; every word and control works with JavaScript off (noscript fallbacks ship on every page) and with reduced motion on.
- Do ship English by default with the EN/ID segmented toggle at the bottom of the page; the Indonesian copy addresses the visitor as "kamu", and switching changes words only, never queue place.
- Do state the rollout honestly wherever the system is described: all 17 pages wear the white token system; the landing wears it as collage scraps, the other 16 as flat sheet-page panels.

### Don't:
- Don't claim any page is still pending rollout or still wears the retired Checked Sheet palette: the migration is complete on all 17 pages, and the Appendix primitives are current white-token values, not legacy lookups.
- Don't resurrect retired Checked Sheet tokens (#e9eef3 ground, 6px sheet corners, plum-locked panel shadows) as current tokens, and don't add panel shadows to migrated pages — flat panels separate by 1px edges and grounds.
- Don't tape the package cards: the shipped .pkg DOM is clean and rotated; the .pkg .tape rule is inert. Don't add tape, grain overlays, or rotations beyond the shipped set without a shipped change — the .grain/.paper-grain rules are defined but not instantiated in the shipped landing DOM, and migrated pages ship no tape at all.
- Don't place the pill state stamp above headings as a generic label: it survives only above counters on live/held panels (waiting Waiting, klaim Reserved, bayar Awaiting payment), above the komunitas join paragraph (Discord), above its paragraph on legal draft panels, and as pesanan Paid above the order-id row; headings and words carry the state on kontak channels, the cara-kerja timeline (actor text only), status panels and timeline, bayar outcome panels, and 404 syspanels.
- Don't introduce a second action accent hue, a purple gradient wash, glassmorphism, any highlight behind the hero claim, or any decorative body background (grid, hairlines, radial light) — the desk is flat white. Pen blue annotates; berry acts.
- Don't present testimonials, sample results, slot counts, or prices as real until real data exists; use the honest example labelling instead, and keep data-dependent proof hidden until its threshold is met.
- Don't promise outcomes in copy or styling: no "guaranteed" language anywhere; a not-supported hypothesis is still a delivered result, and the kraft honesty band says so visually.
- Don't hide content behind scroll-triggered animation or JavaScript; resting states are fully drawn, fully read, and fully operable.
- Don't set data or prices in proportional figures, and don't add a mono, serif, or handwriting face for data or annotation flavour.
## Appendix: Operate and sheet-page primitives (migrated white-token system)

Status for everything in this appendix: the 16 non-landing pages (404, bayar, cara-kerja, faq, kebijakan, klaim, komunitas, kontak, layanan, pesan, pesanan, privasi, status, syarat, tentang, waiting-list) have migrated to the shared white token system documented above (--bg/--sheet #ffffff, --sheet2 #f4f4f2, --band #eceae6, --ink #171512, --ink-soft #403b34, --muted #6e675d, --line #e2e2e2, --line-strong #a6a6a6, berry ramp unchanged). They keep their panel structures and behaviour contracts, now flat: panels carry a 1px strong-line edge at 4px corners with no shadow, the former 6px corners and plum panel shadows are gone, and primary state panels pad 32px while secondary callouts pad 16px 18px. Six secondary callouts carry flattening overrides as final rules in the main stylesheet, appended at its end (cara-kerja .slotcallout/.tmpl, faq .stillpanel, komunitas .botpanel, pesanan .fixpanel, layanan .comparewrap: border 0, radius 0; legal .draftpanel: border 0 with a 3px berry-mid top border, radius 0), so they apply with JavaScript on; the bordered base rules still govern the primary panels (.statuspanel/.claimpanel/.paypanel/.confpanel/.steppanel/.summary/.formpanel/.syspanel/.joinpanel), which keep their 1px borders in the main stylesheet. The primitives below are documented exactly as built on those migrated pages. Global anchor offset is html scroll-padding-top (88px, 124px at 900px and below); the few panel/clause targets noted below keep a 96px scroll-margin-top as shipped.

### Pesan Form Primitives (Operate)
The primitives below come from the order form (pesan.html) and are the durable extension later bayar, klaim, and status surfaces must reuse rather than reinvent. They use the migrated white tokens only and add no frontmatter token beyond those documented above; figure, theme-colour, final-band, and scrollbar literals remain as documented in Colors.

- **Stepper pills (stepper, stepbtn, numbered stepn discs):** Pill buttons (99px radius, padding 6px 13px 6px 6px, 600 weight at 0.9rem) on white behind a 1px strong-line border (#a6a6a6), muted text with a 26px circular number disc in berry tint with a berry-mid border and berry-ink tabular numeral. The active step is marked aria-current="step" and takes a berry-tint fill (#f7e3ec), a berry border (#8e2f52), and berry-ink text. A .done step keeps the white ground and takes berry-ink text with a berry-mid border. :disabled locks a step at opacity 0.85 (the shipped override of the base 0.55 rule) with a not-allowed cursor; in full-capacity mode every step beyond the first is disabled this way, so the visitor cannot advance past the waiting-list branch. **Step-change focus:** switching steps moves focus to the new panel heading (tabindex="-1", focused with prevent-scroll, then scrolled into view); clicking forward through the stepper validates each intermediate step first and focuses the first invalid field.
- **Fields (field):** The label is a block 700-weight ink line with a 7px gap below it. Text, email, telephone, number, select, and textarea controls are full-width, white, ink, 4px corners behind a 1px strong-line border, padded 11px 12px in the inherited Figtree; textareas stand at least 84px tall and resize vertically. Focus is the system-wide visible ring — a 3px berry outline at 2px offset with a 3px radius on :focus-visible. An invalid control ([aria-invalid="true"]) takes a berry-deep border (#671e3b) with a 2px berry-tint outline. Help text (.hint) is muted at 0.9rem with a 6px top margin (soft ink where it sits on a tint); the error message (.err) is berry-deep 600 at 0.92rem with a 7px top margin. **Required marking is programmatic in the built artifact:** a required control carries aria-required="true" and aria-describedby pointing at its hint and/or error element — there is no visual asterisk or other required glyph to copy. Grouped controls sit in a fieldset (.fs) behind a 1px ruled-line border at 4px corners whose legend is 700 soft ink padded 0 8px; inside a step panel the fieldset flattens (borderless, transparent, padding 14px 0 4px) and its add-on rows flatten with it (borderless, padding 10px 4px). Checkbox rows (.checkline) are flex rows (11px gap, 10px vertical padding) in 600 soft ink with a native 20px checkbox at accent-color berry, top-aligned by 2px, keeping native keyboard behaviour.
- **Hypothesis repeater (.hyporow):** A repeating grid row — from-construct input, to-construct input, direction select (Positive / Negative), and a small ghost Remove button — laid out as 1fr 1fr 150px auto with a 10px gap, labelled per cell in the field style, under an Add-hypothesis ghost button. Adding clones the row, renumbers its ids and label targets, and focuses the new row's from-field; removing the last remaining row clears it instead of deleting it. Validation sets aria-invalid on an incomplete from/to pair and surfaces the group error beside the repeater. At 700px and below the row collapses to two columns and the direction select takes the first column.
- **Dropzone (dropzone, vhinput):** A dashed 2px strong-line border at 4px corners over the sheet2 ground, padding 28px 18px, centred 600 soft ink with a pointer cursor, and a small-print subline 6px below the main line in soft ink (stepped up from muted on the tint). The .drag state it takes on dragenter/dragover (removed on dragleave/drop) swaps in a berry border over a berry-tint fill. **The keyboard pattern is the point:** the real file input is visually hidden but still focusable — absolutely positioned at 1px by 1px with opacity 0.01, never display: none — wrapped inside the dropzone label, so tabbing to it rings the dropzone itself through :focus-within (3px berry outline, 2px offset) and the label opens the native picker.
- **Capacity box (capbox):** The capacity message as a borderless tint strip inside the step panel: no border and no radius (the shipped flattening override), --band ground (#eceae6), padding 14px 16px, 18px below it, 600 berry-ink text. It carries the slot tally at the package step and the stop message when survey data is not yet collected, so a capacity fact reads as one calm tinted strip instead of an alert.
- **Price summary (summary, summarytoggle, summarybody):** On desktop the summary is the sticky right column of the form grid (1fr beside a 320px column, 26px gap): white, 4px corners behind a strong-line border, stuck at top 96px under the sticky header while the visitor works, with no shadow. Rows are hairline-divided flex lines with right-aligned tabular amounts; the total sets at 1.35rem/700 in berry ink. At 900px and below the grid stacks to one column and the summary becomes an in-flow collapsible bar at the top of the form (order: -1, position static, full width, no shadow): its toggle button (full width, 700, padding 14px 16px) carries aria-expanded and aria-controls naming the body and shows the "Price summary" label only, with no amount in the toggle; the body stays hidden unless the summary is .open, then block-displayed with a top hairline, a 52vh maximum height, and its own scroll. **It is in-flow, not a fixed bottom sheet or overlay** — the price stays part of the document flow for capture/screenshot fidelity and never covers fields, the stepper, or the sticky header.
- **Review rows (reviewrow, editbtn):** The review step is a semantic definition list of hairline rows (flex, baseline-aligned, 13px vertical padding): the term is 700 soft ink held to the left, the value right-aligned in ink, and each editable row ends in a borderless underlined berry-ink Edit button that returns to the owning step through the same stepper focus path. Rows without an owning step (the estimated dates) carry no Edit button.
- **Prototype CONFIG pattern (prototype only):** The built page wires its amounts through one page-local CONFIG object — package radios carry data-key naming a config key, amount elements carry data-amt (with data-short for the compact rendering) and percentage elements carry data-pct, and the total recomputes from the checked package plus any ticked add-on, applying the express percentage last. This is wiring to copy, not numbers to copy: every value in the built prototype is a labelled draft example, and production still owes the single shared config source for prices, capacity, turnaround, and file limits rather than per-page numbers.

### Waiting and Claim State Components (Operate)
The primitives below come from the waiting-list surface (waiting-list.html) and the claim surface (klaim.html), and are the durable state extension later status and payment surfaces must reuse rather than reinvent. They use the migrated white tokens only and add no frontmatter token.

- **Stamp (stamp, stamp--berry; stamp--loop defined but unused):** A non-interactive pill state label (99px radius, padding 5px 13px, 700 at 0.88rem, letter-spacing 0.07em) whose copy reads in sentence case in markup and is uppercased by text-transform: uppercase. The neutral treatment is a 1px solid strong-line border (#a6a6a6) on a sheet2 ground (#f4f4f2) with soft-ink text (#403b34); the berry treatment (stamp--berry) swaps to a berry-tint ground (#f7e3ec), a berry-mid border (#b45f7c), and berry-ink text (#5e1a34). The dashed loop variant (.stamp--loop) remains defined in the sheet stylesheets but no shipped element wears it. **Placement doctrine (as built):** the stamp is no longer placed above headings as a generic label. It survives only above a counter, paragraph, or row on live/held or confirming surfaces: berry WAITING above the joined waiting-list panel's position, berry RESERVED above the valid klaim countdown, berry AWAITING PAYMENT above the bayar countdown, berry Discord above the komunitas join paragraph, berry Draft above its paragraph on all three legal draft panels, neutral PAID above the pesanan order-id row, and berry EXAMPLE beside the 404 banner message. Everywhere else the heading and words carry the state with no stamp: all kontak channels including the featured Discord card, the bayar paid/expired/failed/slot-gone outcomes, the pesanan fix panel, the status Late and Revise alerts and every status timeline row, the cara-kerja timeline meta column (actor text only), all five 404 syspanels, and the waiting-list closed/left and claim expired/invalid panels. Berry is spent only on the live, held, or draft moment; no state is conveyed by stamp colour alone.
- **Status panel (statuspanel, poswrap / poslabel / posnum):** The waiting-list state panel: a bordered white panel (1px solid strong line #a6a6a6, 4px corners, white ground, padding 32px, no shadow) sitting on the cool band (sheet2 #f4f4f2). The berry WAITING stamp opens the joined panel, then the queue position sets as one ruled line — a 700 soft-ink label beside the position number at 2rem/700 in berry ink (#5e1a34), letter-spacing -0.02em, tabular figures, line-height 1 — followed by a hint that the values are prototype demo values and by ruled rows whose labels themselves carry "(example)" (earliest possible start, the visitor's chosen interest). The joined panel's action is the ghost Leave-the-waiting-list button; the left panel reuses the identical panel shell stamp-less, with a primary Rejoin action, so leaving and rejoining never change the panel's shape.
- **Claim panel and countdown (claimpanel, countwrap / countlabel / countnum):** The claim panel is the same shell under its surface name — identical border, 4px corners, white ground, 32px padding, no shadow — composed top to bottom as: berry RESERVED stamp, countdown row, claim-by deadline hint, reserved-offer summary rows, prototype-figures hint, then the primary Continue action. Only the valid panel carries a stamp. The countdown is numbers only: a strong element at 2rem/700 in berry ink (#5e1a34), letter-spacing -0.02em, tabular figures, line-height 1, ticking once a second in HH:MM:SS in the prototype, while its human label ("Time left to claim") is a separate 700 soft-ink element beside it. The ticking number carries no aria-live — it is not a live region and is never announced per second; the standing deadline is carried by the separate claim-by hint line below it.
- **Reserved-offer summary rows (sumrow / sumtotal, inside the claim panel):** Composition only — this is the Price Summary row pattern documented in the pesan primitives above, restated inside the claim panel rather than as a second token set. In the claim composition the rows are hairline-divided flex lines (space-between, 14px gap, 10px vertical padding, 1px line bottom border #e2e2e2, about 0.95rem) with right-aligned tabular amounts, closing in a baseline-aligned total row (14px top padding) whose amount sets at 1.35rem/700 in berry ink with tabular figures. The panel around them, not the rows, is what is new here.
- **State swap — prototype trigger, durable pattern:** The ?state= query values (closed on waiting-list; expired and invalid on klaim) and the demo Leave/Rejoin buttons are prototype-only preview triggers, explicitly not a pattern to copy into production, where the state arrives from live queue and token data. The durable pattern underneath them is: one panel per state in the shared shell with only the current state's panel visible; on klaim, the hero also swaps to per-state copy and hides its actions and slot line in every non-valid state, and a countdown reaching zero flips the valid panel to the expired panel and stops the timer; on waiting-list, leaving swaps the panel and moves focus to the newly shown panel. No state is conveyed by stamp colour alone — each panel also carries its own heading and next action in words.
- **Prototype CONFIG wiring (prototype only):** On klaim the reserved amounts are wired through one page-local CONFIG object: amount elements carry data-amt keys (package, interpretation), the script fills each amount from CONFIG and sets the total as their sum in Indonesian dot-thousands formatting, and the example claim window's deadline persists locally for the demo. This is wiring to copy, not numbers to copy: every figure and the window length in the built prototypes are labelled example values, and production still owes the single shared config source for the real offer, window, and total when orders open — no payment is taken on either page.

### Bayar Payment Primitives (Operate)
The primitives below come from the payment surface (bayar.html), and are the durable extension later checkout and status surfaces must reuse rather than reinvent. They use the migrated white tokens only and add no frontmatter token. The method options in the prototype are labelled demo options only: no live provider integration is faked, and Sembery never collects card details.

- **Method radio cards (.method, :has(input:checked)):** Inside the payment panel the shipped flattening makes each method a borderless row: flex with a 12px gap, top-aligned, transparent ground, padding 10px 4px, 12px below each row, and a pointer cursor. The control is a native 20px radio at accent-color berry (#8e2f52), flex-none with a 2px top margin, keeping native keyboard behaviour; beside it the title is a block strong line and the description a block soft-ink span at 0.95rem with a 2px top margin. **The selected state is the :has pattern:** .method:has(input:checked) swaps the row to a berry-tint ground (#f7e3ec) with a berry border colour and no script toggling a class, so clicking anywhere on the row selects the radio inside it. The interaction contract is that where :has is unsupported the tint simply does not appear, but the radio's own checked state still shows the selection and the group still behaves as a native radio group — :has is the styling layer, never the state itself. The fieldset holding the methods is likewise borderless in the panel (padding 0).
- **Manual-transfer inset merged into the proof zone (.manualbox, .proofzone):** The manual branch, revealed only while the manual-transfer radio is checked, is no longer a nested dashed box: .manualbox is a borderless, transparent, padding-0 wrapper inside the payment panel that flows straight into the proof zone it contains. Its first line is the exact-amount instruction at margin 0 ("Transfer exactly" followed by the amount in a strong element — .manualbox strong sets tabular numerals so the figures align like a spreadsheet — followed by the inline "(demo unique amount)" qualifier), with a muted hint below it to use the order ID as the transfer note, noting that the manual confirmation time is published before orders open. The unique amount itself is prototype-only behaviour (an example total plus a page-local suffix; see the CONFIG note below), always labelled as a demo amount, never presented as a final payable figure.
- **Proof zone (.proofzone, .vhinput):** The payment-proof instance of the documented pesan dropzone pattern, worn by a label inside the manual branch, directly under the exact-amount lines: block and positioned relative, a 2px dashed strong-line border (#a6a6a6) at 4px corners over a white ground, padding 20px 16px, 10px above it, centred 600 soft ink, pointer cursor, and no drag swap in bayar.html. **The keyboard pattern is reused unchanged:** the real file input is visually hidden but still focusable (.vhinput: absolutely positioned at 1px by 1px with opacity 0.01, never display: none) wrapped inside the proof-zone label, so tabbing to it rings the zone itself through :focus-within (3px berry outline, 2px offset) and the label opens the native picker. Prototype behaviour is filename-only: choosing a file merely displays its name in the hint below the zone, and no real upload is claimed or implied.
- **Paid outcome — stamp-less on bayar (stamp):** No paid stamp ships on this surface. The bayar waiting panel opens with the berry treatment on AWAITING PAYMENT above its countdown — berry is spent only while the hold is live and the slot is still held (WAITING, RESERVED, AWAITING PAYMENT) — and the paid, expired, failed, and slot-gone outcome panels carry no stamp at all; their headings state the outcome. The system's one remaining neutral PAID stamp sits on the pesanan receipt above its order-id row (see Pesanan Confirmation State below).
- **State-swap hero (durable behaviour, prototype triggers):** The payment panels share one shell with only the current state's panel visible, and the hero mirrors the panel: each non-waiting state swaps in its own hero title and lede and hides the hero actions and slot line, which appear only in the waiting state. The countdown interval is cleared independently of that hero copy — leaving the waiting state stops the timer whatever the hero now says, and the timer reaching zero flips the waiting panel to the expired panel. No state is conveyed by stamp colour alone: each panel also carries its own heading and next action in words. The ?state= preview values (paid, expired, failed, slotgone) and the ?outcome= preview applied after the demo Pay tap (defaulting to the paid demo outcome) are prototype-only triggers, explicitly not a pattern to copy into production, where the outcome arrives from the real payment flow (provider wiring still OPEN).
- **Prototype CONFIG wiring (prototype only):** As on pesan and klaim, the bayar amounts are wired through one page-local CONFIG object: amount elements carry data-amt keys, the script fills each amount from CONFIG, sets the example total as the package plus interpretation figures, and sets the manual amount as that total plus the manualSuffix demo unique amount, all formatted in Indonesian dot-thousands. This is wiring to copy, not numbers to copy: every figure in the built prototype is a labelled example, no amount here is presented as final, and production still owes the single shared config source for prices and the final payment terms when orders open.

### Pesanan Confirmation State (Operate)
The additions below come from the order-confirmation surface (pesanan.html) and are the durable extension later status surfaces must reuse rather than reinvent. They use the migrated white tokens only and add no frontmatter token. The receipt panel's order ID, example totals, and example dates on this surface are prototype example wiring (labelled demo/example in the page, as on the earlier surfaces), never final figures; this addition documents only the still-needed panel, its hero variant, and the copy feedback on that receipt.

- **Receipt panel (.confpanel) and its Paid stamp:** The confirmation receipt is a primary state panel (1px solid strong line, 4px corners, white ground, padding 32px, no shadow). It opens with the neutral PAID stamp (see Waiting and Claim above) above the order-id row — the one remaining neutral terminal stamp on this surface and in the system (bayar's paid outcome panel carries none).
- **Still-needed panel (.fixpanel, #fix-panel):** The held-for-a-fix composition: a 1px solid berry-mid border (#b45f7c) at 4px corners in the base rule on a --band ground (#eceae6), padding 16px 18px with an 18px top margin and no shadow, composed top to bottom as a heading (margin 14px 0 8px; no stamp — the Needs-fix stamp is gone and the heading carries the state), an explanatory paragraph in soft ink at margin 0, and a ghost action. A final .fixpanel rule (border:0, radius:0) appended at the end of the page's main stylesheet supersedes that base rule, so the panel renders borderless with square corners with JavaScript on. The copy carries the production behaviour in the same breath as the prototype preview: the built page names a demo data-check issue ("one column needs a header label"), while the production reading stated in the copy is that the exact fix appears here with a re-upload link and nothing is processed until the data passes the check; the ghost button is that re-upload action (labelled "(demo)" and pointed at the order form in the prototype). The panel starts hidden and sits directly below the receipt panel in the confirmation flow — receipt first, then this still-needed panel when present, then the next-steps rows — so a fix is read as part of the receipt, never as a separate page.
- **Needsfix hero variant (prototype trigger, durable rule):** This is the pesanan instance of the per-state hero rule already documented for klaim and bayar — per-state hero copy with the hero actions hidden or re-targeted per state — not a new token set. Here nothing is hidden: the hero primary (#pesanan-cta) is re-targeted from the receipt panel (#conf-panel) to the fix panel (#fix-panel) and the ghost status link stays, while the hero title and lede swap to the needsfix strings. That swap runs through a separate per-language STRINGS dictionary (STR[lang].fixT / fixL, set as textContent on #pesanan-title / #pesanan-lede), not through the data-i18n dictionary; because the language loop restores every data-i18n node from its saved original, setLang calls applyHero after that loop so the needsfix hero is re-applied in the newly selected language instead of being overwritten by the restore. The ?state=needsfix preview value and the STR swap are prototype-only wiring, explicitly not a pattern to copy into production, where the held state arrives from the real order and data-check result.
- **Copy feedback on the receipt (#copy-btn, #copy-status):** The order-ID copy button swaps to the copied label and announces the same word in a visually hidden role="status" span (the .sr pattern), with a single 1800ms timer — any pending timer cleared first — restoring the canonical label for the current language (the Indonesian dictionary label in ID, the saved original label in EN). On failure the canonical label is restored at once, the status span announces the select-the-ID-and-copy-manually text, and the selection made by the fallback copy attempt is kept (it is only cleared on success), so the visitor can still copy by hand.

### Legal Pages Primitives (Operate)
The primitives below come from the three legal prototype pages (syarat.html, privasi.html, kebijakan.html), which carry these rules verbatim, and are the durable extension later legal and policy surfaces must reuse rather than reinvent. They use the migrated white tokens only and add no frontmatter token. Nothing on these pages is final legal text: each page opens under the DRAFT wording contract below, and every rule whose numbers are still open says so in place instead of presenting an invented figure.

- **Draft panel (.draftpanel):** The prototype-status panel that opens the clauses band on all three legal pages: a 1px solid berry-mid border (#b45f7c) at 4px corners in the base rule on a --band ground (#eceae6), padding 16px 18px with a 22px bottom margin and no shadow. It is a composition of already-documented parts, not a new pattern — the documented berry stamp (stamp--berry; "Draft" in sentence case in markup, uppercased by the stamp's own CSS, composed here rather than restyled) above one soft-ink paragraph (margin 10px 0 0). **The DRAFT wording contract:** that paragraph reads verbatim "Draft — final text is published openly before orders open. This prototype page shows the agreed structure and the rules that are already settled." — final text is published openly before orders open, the prototype shows only the agreed structure and the settled rules, and each still-open item (revision rounds, working- versus calendar-day counting, contact details, liability detail) is named as forthcoming inside its own clause row. Same berry-mid-on-band family as the capacity strip, the still-needed panel, and the bot callout, with stamp plus paragraph only: no heading, no action. As shipped, a flattened final override (border: 0, border-top: 3px solid berry-mid, radius: 0) appended at the end of each legal page's main stylesheet supersedes that base rule, so the panel renders borderless apart from its 3px berry-mid top border, with square corners, with JavaScript on.
- **Contents chips (.toc):** The wayfinding row under the "On this page" heading (nav.toc, aria-label "Contents"): a wrapping flex row (gap 8px, margin 0 0 24px) of the documented pill chip worn as anchors — each entry is a .chip anchor (berry-tint fill #f7e3ec, berry-mid border #b45f7c, berry-ink 700 text, 99px radius, padding 7px 13px) with the underline removed (.toc a), one chip per clause in clause order, linking to that clause's heading id (#s1, #s2, ...). Anchored landings are governed by the global html scroll-padding-top (88px / 124px); clause headings (.row h3) additionally keep their shipped scroll-margin-top of 96px, so an anchored jump never lands the clause title under the sticky header. A contents row, not a tab state: no selected or current treatment is built into the chips.
- **Compact hero (.carahero):** The band-padding variant for pages that open with text instead of the two-column hero: padding clamp(26px,4vw,48px) inline and block-start with the band-inline horizontal step and a taller block-end of clamp(40px,6vw,72px). A longstanding pattern now formally recorded: it opens cara-kerja, pesan, klaim, and bayar as well as the three legal pages (on cara-kerja the shared three-value form is the effective rule, declared immediately below an earlier padding it supersedes). Composition inside the usual .wrap: a plain claim heading with no highlight treatment, one lede sentence in soft ink, the hero actions row (primary plus ghost), and the slot line — the page's whole ask stated in one compact band before the ruled content begins.
- **Clause rows (.row inside .rows):** The documented ruled-row pattern reused unchanged for legal text — heading cell beside soft-ink body cell (grid minmax(190px,320px) / 1fr, gap 8px 30px, padding 20px 4px, 1px line bottom hairline under a top-ruled .rows frame, collapsing to one column at 900px and below), with the clause title as the heading cell (1.18rem/700, balanced, carrying the anchor id and its 96px scroll-margin) and the clause text as one plain-sentence paragraph in the body cell capped at a 68ch measure. No measure, weight, or colour is re-derived for legal copy; the only legal-instance additions are the heading anchor id and its scroll margin.

### Kontak Channel Panels (Operate)
The primitives below come from the contact surface (kontak.html, production route /kontak), and are the durable extension later contact surfaces must reuse rather than reinvent. They use the migrated white tokens only and add no frontmatter token. No WhatsApp number, email address, or response hours are presented as real on this surface: those details are still OPEN and publish with the live order flow, so the forthcoming channels below are labelled prototype-only in place, and the disabled channel buttons and demo form success are prototype behaviours documented here as patterns, not as live behaviour.

- **Stacked channel rows (.changrid, .chanpanel):** As migrated, the channels stack as divider rows at every width (the late shipped override wins over the earlier three-column grid): .changrid is a single column with no gap, and each plain .chanpanel is a borderless transparent row (top 1px line hairline, 0px radius, padding 20px 4px, no shadow) — WhatsApp first, Email second — each composed of heading, explanatory copy in soft ink (margin 0 0 16px), then the action. The third channel, Discord/community, is the featured card instead: a 1px berry-mid border at 4px corners on white, padding 22px, 18px above it — the one channel card that keeps a frame, because it is the one channel that works today.
- **Channel stamps — none:** No kontak channel carries a stamp, including the featured Discord card (its berry Community stamp is gone; the heading, copy, and primary action carry today's availability in words). The WhatsApp and Email rows are likewise stamp-less, so state is never carried by stamp colour alone: each channel also says it in words in its heading, copy, and action label.
- **Disabled tint button — the forthcoming action (durable treatment, prototype trigger):** A forthcoming channel's action is a genuinely disabled pill button (never a fake enabled-looking control), overridden from the ghost treatment by the shipped .btn[disabled] rule to a berry-tint ground (#f7e3ec) with berry-ink text (#5e1a34) behind a 1px berry-mid border (#b45f7c) and a not-allowed cursor. **Contrast-safe, never opacity-washed:** the rule applies no opacity reduction at all, so the label stays berry-ink on berry tint at full strength (10.25:1) and remains plainly readable — deliberately unlike the pesan stepper's :disabled opacity (0.85), which locks navigation steps rather than labelling a route. The available counterpart is the active primary button (berry #8e2f52, white text, deepening to #671e3b on hover) on the featured Discord card. Production /kontak retains this forthcoming-to-active pair when WhatsApp and email publish: plain row plus disabled tint button swaps to the featured treatment together with a live number or address, and no invented number or address stands in for the real details meanwhile.
- **Form panel (.formpanel):** The contact form's shell: 1px solid strong-line border (#a6a6a6) at 4px corners on white, padding 32px, no shadow, with scroll-margin-top (96px) on the panel and its demo success block so the sticky header never covers either (global scroll-padding-top is the primary offset). Inside, the panel composes the already-documented Pesan form primitives unchanged — see Pesan Form Primitives above rather than restating them here: the block 700 label with its 7px gap, full-width white controls behind the strong-line border at 11px 12px padding, .hint help text, .err messages, [aria-invalid="true"] taking the berry-deep border with the 2px berry-tint outline, required marking as aria-required plus aria-describedby with no visual asterisk, submit validation that focuses the first invalid field, and the demo success swap (form hidden, demo confirmation shown and focused, send-another resets and refocuses the first field). The kontak fields are full name, email, topic select, an optional order ID (hint only, no aria-required), and message. **The one deviation:** the message textarea stands at a minimum height of 110px here, against 84px on pesan (both resize vertically) — the only field-size difference to copy or avoid copying deliberately.
- **Up-front demo labelling (prototype only):** The form carries its demo note in hint style directly under the submit button, before any submission — "Prototype form — submitting shows a demo confirmation; nothing is sent." — so the prototype status is read before acting, not only discovered afterwards in the success panel.

### System Page Primitives (Operate)
The primitives below come from the system/error surface (404.html), and are the durable extension later error, expired-link, and maintenance surfaces must reuse rather than reinvent. They use the migrated white tokens only and add no frontmatter token. The ?type= states and the example banner below are prototype-only preview wiring: no real notice, maintenance window, or failure is presented as real, and production error routing, the banner's data source, and its dismissal are still to be wired.

- **Banner strip (.sysbanner):** The site-wide notice strip, shown in the prototype as one labelled instance directly under the sticky header inside the sheet, on this surface only: a non-interactive flex row (role="note", gap 12px, centred, wrapping) on a berry-tint ground (#f7e3ec) behind a single 1px berry-mid bottom border (#b45f7c), padding 10px clamp(18px, 4vw, 44px) — the band-inline step — with 600 berry-ink text (#5e1a34) at 0.92rem. It composes the documented berry stamp beside its message: the stamp reads Example (sentence case in markup, uppercased by the stamp's CSS) and the message reads verbatim "In production this strip carries real capacity or incident notices site-wide." **The copy contract is deferred production, not a live notice:** the prototype strip claims no real capacity or incident, carries no "nothing is wrong" reassurance clause, and has no dismissal control built; site-wide wiring arrives only with the production data source, and until then the EXAMPLE stamp is what keeps the strip honest.
- **Panel head (.syshead):** The state panels (.syspanel) reuse the documented primary panel shell (white, 1px solid strong line, 4px corners, 32px padding, no shadow), each opened by its .syshead flex row (gap 14px, centred, wrapping, 8px below it, heading margin 0) with the heading standing alone — all five syspanels are stamp-less as shipped, so no stamp wraps beside or above the diagnosis. The 560px-and-below rule that top-aligns the row and steps the heading down remains in the stylesheet; with no stamp in the row it now only restyles the lone heading.
- **System stamps — banner only:** No stamp shape or token is added on this surface — see the Stamp entry above for the treatments themselves. The only stamp on 404.html sits in the banner strip: berry EXAMPLE beside the banner message, labelling the prototype instance itself. The five syspanels (not found, error, expired, invalid link, maintenance) carry no stamp in any state, neutral or berry; every panel says its state in its heading and its single recovery action, and no state is carried by stamp colour alone.
- **Per-state hero swap (durable pattern, prototype trigger):** The ?type= values (notfound default, error, expired, invalid, maintenance; unknown values fall back to notfound) are prototype-only previews, explicitly not a pattern to copy into production, where the state arrives from real routing. The durable pattern underneath is the klaim/bayar one restated: per-language STR dictionaries keyed by state carry each non-default hero title and lede, applyHero swaps the hero title, lede, and document title from them (re-applied after the language restore, so a language switch never resurrects the default hero), and the hero actions and slot line are hidden in every non-default state — in maintenance the header CTA and slot chip hide as well — while exactly one state panel shows. Cross-reference Waiting and Claim State Components and Bayar Payment Primitives above; this surface adds only the STR keying and the ?type= fallback.

### Tentang People Box (Operate)
The primitives below come from the about surface (tentang.html). They use the migrated white tokens only and add no frontmatter token.

- **One bordered people box (.peoplegrid, .person, .personbody, .monogram):** As migrated, the two people sit inside a single framed box instead of two cards: .peoplegrid is one bordered container (1px solid strong line #a6a6a6, 3px corners, white ground, overflow hidden) split at unequal divider columns 1.15fr / 0.85fr with no gap, the second person separated by a 1px line left border. Each .person is borderless and transparent within it (0px radius, no shadow, padding 20px; .personbody is a flex row with a 16px gap). At 700px and below the box stacks to one column and the divider becomes a top hairline. The monogram tile (56px, 4px corners, berry-tint ground, berry-mid border, berry-ink 1.3rem/700 initial) opens each person row; person copy is soft ink capped at the 68ch panel measure. The earlier two-card treatment (separate bordered .person cards, 1fr 1fr) is superseded by the shipped override and must not be rebuilt.

### Timeline Rows (Operate)
The primitives below come from the process surface (cara-kerja.html), home in on the status surface (status.html), and recur on layanan.html. They use the migrated white tokens only and add no frontmatter token.

- **Cara-kerja timeline meta (trow, actor only):** The seven process rows (.trow, grid 190px meta column / 1fr, gap 10px 28px, padding 20px 22px, top hairline inside a bordered .timeline frame at 4px corners) carry no stamp in the meta column: the .tmeta column holds only the actor line (.actor at 0.88rem soft ink 600 — You, You then us, We, Our reviewer), beside the h3 title (1.18rem) and its soft-ink paragraph in the body column. State, actor, title, and words travel together; no row depends on stamp colour alone. The dashed .stamp--loop class remains defined in the stylesheet but no row wears it.
- **Status timeline (trow with JS current marking):** The five order-state rows reuse the same trow shell stamp-less: every row ships an empty first cell (<div></div>) where a meta stamp once sat, and applyState still marks the current row (is-current) while its guarded querySelector for a [data-stamp] element finds none to restyle. The Late and Revise alert panels likewise carry no stamp — their headings state the condition (the Late panel keeps its inline berry-mid border on a --band ground) — and the Delivered results panel is stamp-less too. Timeline paragraphs cap at the 68ch measure.
- **Layanan current state row (.staterow.is-current):** The services state rows are bordered white rows (1px solid strong line, 4px corners, padding 16px 18px); the row that describes the presently shown example takes a 1px berry-mid border on a --band ground and an inline "Shown now (example)" tag — the same featured-border language as the Advanced package, marking "this is the live example" without a wash or a shadow. The comparison table's old edge fade is deleted; the table scrolls inside .tablewrap (scroll-padding-inline 14px) like every other migrated table.

