---
version: 1
slug: "klaim-html"
primary_target: "klaim.html"
related_targets: []
---

# Claim — surface brief

Mode: Operate. Scope: claim page only (klaim.html prototype;
production route /klaim/[token]).

Audience and job: a notified waiting-list student who followed their
claim link. They must see the reserved offer (package, add-ons,
example total), the exact deadline countdown, and continue to data
upload (pesan Step 4) before it expires — or understand the expired/
invalid states honestly.

Proof and constraints: valid state shows reserved-offer summary from
the prototype CONFIG pattern (labelled example amounts) and a live
countdown (48h example window, persisted demo deadline in
localStorage, flips to expired at zero); expired and invalid states
previewable via ?state=expired|invalid demo params, labelled
prototype. Continue action links to pesan.html?step=4 (form gains
step-param support in this round). No real tokens, notifications, or
payment behavior faked. English default with EN/ID toggle at the
bottom of the page. Static code-first prototype inside the
established Checked Sheet world.

Unresolved: final claim window, token security/expiry production
rules, real queue/offer data source, payment (later surface).

## Direction contract

THESIS: The claim is a reserved cell with a visible deadline — offer,
price, and countdown on one checked sheet, refusing ambiguous
"confirm quickly" pressure without the numbers.

OWN-WORLD: Inherits The Checked Sheet unchanged: pale ruled grid,
white sheet, plum-black ink, berry Committed strategy owning the
reserved stamp, countdown, and primary action; near-sharp cells,
pill controls, one sans family with tabular figures, inline SVG only.

STORY: A notified student sees their reserved package and example
total, watches the claim window count down, and continues to data
upload — or learns cleanly that the window closed or the link is wrong.

FIRST VIEWPORT: Compact sheet header with capacity chip; plain claim
(no highlight), one-line sub, reserved-offer panel with countdown
beginning immediately below; primary Continue action inside it.

FORM: Established Checked Sheet world (landing roll seed:22af3d883d8dad3a); surface structure confirmed in the shape brief — reserved offer + countdown per SITE-SPEC §4.12 — no surface roll, composition settled.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
