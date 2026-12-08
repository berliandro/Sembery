# CHOICES.md - decisions under docs/WORLD.md

Recorded during the WORLD.md rebuild (init update, 2026-12-08). WORLD.md
is law; these choices fill only the slots WORLD.md leaves open.

## Typeface (WORLD section 3: pick ONE of Urbanist / Outfit / Plus Jakarta Sans)
Chosen: Plus Jakarta Sans (self-hosted woff2, latin + latin-ext subsets,
weights 300-800 variable or static equivalents as downloaded).
Reason: it is the only shortlisted face designed for an Indonesian
context, it carries the light large headings WORLD requires (300-400 at
display sizes) plus a readable 500/600 for controls, and its geometric
construction matches the clean line-illustration system. The shortlist
is brief-pinned by WORLD.md, so the usual training-default warning does
not override it.

## Visual world
Pinned whole by docs/WORLD.md ("This file is law"): white ground, black
2-2.5px line illustration, ONE lime accent (#7EE27B). No concept-seed
roll was run against a pinned world; surface briefs record
seed: none (pinned).

## Illustration assets (asset hunt)
Checked first, per the WORLD rebuild notes:
- Open Peeps: CC0 / public domain per openpeeps.com (verified by web
  search 2026-12-08: copy, modify, distribute, remix, commercial use
  without permission).
- Open Doodles: CC0 per secondary listings found in the same search.
Decision: ship NO pack artwork. The packs are flat multi-colour
characters (skin tones, clothing colours, varied stroke weights); none
survives recolouring to black/white/lime at one uniform line weight
without being redrawn, and a redrawn pack figure would still not be a
Sembery berry-SEM diagram. All shipped illustration is original inline
SVG drawn for this site in the WORLD section 4/9 system (uniform
~2px black stroke, lime only on small fills: berries, sparkles, nodes),
which is license-clean by construction and recolourable by token.
Anything that could not be recolored to black, white and lime was
rejected, per the rebuild notes.

## Icons (WORLD section 6)
One family, drawn as inline SVG at 1.5px stroke, rounded caps, 24px
grid, Lucide-style geometry (original simple glyph paths in that
convention; no mixed families). Colour restricted to --ink / --accent /
--ink-muted.

## Stack and build path (user-confirmed in init round)
Static HTML/CSS (+ minimal JS), comp-first: buildPath "comp" recorded
in .impeccable/config.json. Production stack for the order/payment/
Notion backend stays OPEN in PRODUCT.md; this prototype does not decide it.

## Language (user-confirmed in init round)
English default visitor copy with an EN/ID toggle at the foot of every
page (restates the PRODUCT.md Brand/Capabilities record; docs/SITE-SPEC.md
still describes the original Bahasa-primary brief and is superseded on
this point).

## Numbers (hard rule)
All prices, capacity, turnaround and contact placeholders live in ONE
config source: assets/config.js (window.SEMBERY_CONFIG). Components
render from it; no price/capacity numbers are hardcoded in page copy.
Prototype figures are draft examples and are labelled "example" wherever
shown until real data replaces the config source.

## Comp downgrade (2026-12-08, user in words)
Three raster comps were started via the harness image tool; all three
failed (insufficient credits) and the impeccable CLI fallback reports
OPENAI_API_KEY unset. The user-selected option text was: "Downgrade to
code-led, build now" - so this session builds code-led under the pinned
WORLD direction contract while .impeccable/config.json keeps the user's
standing buildPath "comp" intention recorded at init. No raster plates
ship; all illustration is inline SVG drawn in the WORLD system.
