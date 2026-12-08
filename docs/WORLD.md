# WORLD.md - the visual world of Sembery
Reference: a clean AI-illustration landing page (white, black line art, one lime accent).
This file is law. If a choice is not allowed here, do not do it.

## 1. Mood in one line
Clean, airy, techy-friendly. White space, black line illustrations, ONE fresh lime-green accent.

## 2. Tokens (put these in ONE CSS variables file, use ONLY these)
--bg:            #FFFFFF   page background
--surface-alt:   #F5F5F5   secondary buttons, input fields
--ink:           #0B0B0B   headings, illustration lines, solid black fills
--ink-muted:     #6E6E6E   body and descriptions
--line:          #E7E7E7   card borders, dividers (1px)
--accent:        #7EE27B   lime green: primary buttons, stars, small fills
--accent-tint:   #EAFBE8   very light green panels
--accent-line:   #7EE27B   dashed or thin green borders and circuit lines
--radius-sm: 8px   --radius-md: 12px   --radius-pill: 999px
--stroke: 2px (icons 1.5px)
(Values are estimated from a screenshot. Check them with an eyedropper.)
NO other colors. No second accent. No gradients. No shadows except a soft green glow under the primary button.

## 3. Typography
- One geometric sans (look at Urbanist, Outfit or Plus Jakarta Sans on Google Fonts, pick ONE, write it in CHOICES.md).
- Headings: LARGE, light to regular weight (400), tight line height, sentence or title case, black.
- Body: small (13-15px), --ink-muted, relaxed line height.
- Big stats: large light-weight numbers with a small label under them.

## 4. Illustration style (most important)
- Black outline art on white. Uniform line weight (~2-2.5px at hero size).
- Solid black fills ONLY on small areas (hair, shirt, shoes, a few objects).
- Lime green fill ONLY on small accents (a dot, a leaf, a wing, a button).
- Thin hairline details (screen text lines, curved arcs, small circles, tiny sparkles and dots).
- People are simple, side or three-quarter view, sitting or interacting with big objects.
- Objects are bigger than people (huge laptop, gears, magnifier).
- No shading, no gradients, no textures, no photos, no 3D.
- Recurring decor: gears, magnifier, arcs, sparkles (4-point star), small outline circles.

## 5. Components
- Primary button: lime fill, black text, small radius, soft green glow.
- Secondary button: light gray fill (--surface-alt), black text, same radius.
- Hero email field: one rounded field with the lime button attached on the right.
- Cards: white, 1px --line border, radius-md, generous padding. Title (medium weight, black) + gray description at top, illustration at the bottom, allowed to bleed off the card edge.
- Prompt-style input: gray field with a lime sparkle icon at the left and a blinking caret.
- Dashed lime-bordered boxes for "grid of items" (batch idea).
- Stats row: big number, small label, thin vertical divider between stats. Stars are lime.
- Logo strip: single-color black logos in one row (ONLY real partner logos, otherwise hide it).
- Illustration gallery: row of white cards with thin green borders; a frosted-glass band (backdrop blur) sits across the middle with a centered heading and the two CTA buttons.
- Feature bento grid: 2 columns of uneven width, cards with a title top-left.
- "Circuit" visual: thin lime lines with rounded corners leading to a lime rounded square holding a black 4-point sparkle.

## 6. Icons
One family only, thin line style, 1.5px stroke, rounded caps. Phosphor (Light) or Lucide (strokeWidth 1.5). Color = --ink or --accent. Never mix families.

## 7. Layout
Lots of white space. Hero: text left, big illustration right. Max content width ~1100-1200px. Sections separated by space, not lines.

## 8. NEVER
- No dark mode for now. No purple, blue or red. No gradients, glassmorphism blobs or neon.
- No stock photos. No emoji as decoration.
- Do NOT copy the Kiwi template's logo, brand name, text or partner logos, and do not trace its artwork.
- No fake logos, reviews or stats. If real data is missing, hide the section.

## 9. Sembery adaptation
- The berry-on-branch mark uses this same line style: berries are ovals with black outline, ONE or TWO of them filled lime, branches as thin black paths, small rectangles for indicators.
- The berries stay lime and black. Do not add a berry-red or purple color (OPEN: Ber may decide later).
- Illustration ideas per slot:
  hero: person sitting on a huge laptop whose screen shows an SEM path diagram, a magnifier over a berry.
  how it works (4): choose a package / upload data / processing at a laptop / receive report.
  privacy: the circuit visual with a lock or shield sparkle chip.
  waiting list: clock plus a small queue of people.
  community: chat bubbles and gears.
  empty states: small line doodles.