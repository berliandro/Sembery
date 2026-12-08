---
version: 1
slug: "waiting-list-html"
primary_target: "waiting-list.html"
related_targets: []
---

# Waiting list — surface brief

Mode: Operate. Scope: waiting-list page only (waiting-list.html
prototype; production route /waiting-list).

Audience and job: a student who tried to order while slots were full.
They must see their queue position, the estimated earliest start,
exactly what happens next, and be able to leave the list — with no
payment taken while waiting.

Proof and constraints: joined state with stamped status and next-step
rows (notify by WhatsApp/email, claim link + deadline, no payment
now); position and earliest-start values are labelled demo/example
only (real queue data comes from the production config/backend, never
faked as real); at-cap closed state (previewable via ?state=closed)
shows reopen + notify-me email capture; leave action switches to a
demo cancelled state. Claim window final hours OPEN (prototype uses
the spec's proposed 48h example on the claim page). English default
with EN/ID toggle at the bottom of the page. Static code-first
prototype inside the established Checked Sheet world.

Unresolved: final claim window, real queue data source, token/notification
production behavior, leave-list queue effect.

## Direction contract

THESIS: Queue position is a stamped cell in the sheet — visible,
labelled demo where it is demo, and honest about what happens next —
refusing fake scarcity and silent waiting.

OWN-WORLD: Inherits The Checked Sheet unchanged: pale ruled grid,
white sheet, plum-black ink, berry Committed strategy owning stamps,
active states, and primary action; near-sharp cells, pill controls,
one sans family with tabular figures, inline SVG only.

STORY: A student who found slots full joins the list, sees their demo
position and next steps plainly, can leave anytime, and the at-cap
state explains reopening without taking payment.

FIRST VIEWPORT: Compact sheet header with capacity chip; plain claim
(no highlight), one-line sub, primary Start-an-order action beside
the ghost How-it-works anchor; the stamped waiting status begins
immediately below.

FORM: Established Checked Sheet world (landing roll seed:22af3d883d8dad3a); surface structure confirmed in the shape brief — stamped waiting status per SITE-SPEC §4.11 — no surface roll, composition settled.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
