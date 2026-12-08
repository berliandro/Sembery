---
version: 1
slug: "cara-kerja-html"
primary_target: "cara-kerja.html"
related_targets: []
---

# Cara Kerja — surface brief

Mode: Persuade (Read-heavy timeline). Scope: how-it-works page only
(cara-kerja.html prototype; production route /cara-kerja). Order form,
payment, legal pages, and status lookup are later surfaces.

Audience and job: students evaluating Sembery before ordering, mostly
on phones. They must be able to retell the full journey — order,
payment, data check, processing, review, delivery, revision — know
what to prepare, what happens to their data, and what the slot and
waiting-list rules mean, then start an order.

Proof and constraints: timeline rows carry customer-safe status stamps
(Paid, In progress, In review, Revise, Delivered) mirroring the real
order states. No invented per-stage durations; total turnaround only
as a labelled example. Revision count and lateness compensation tiers
are OPEN — state the clock rule, never invent numbers. The data
template panel carries no fake download (file publishes with the order
form). Reviewer stays anonymous. Pure code, inline SVG, no raster.
English default with EN/ID toggle at the bottom of the page, carried
over from the landing page. Static code-first prototype inside the
established Checked Sheet world.

Unresolved: per-stage durations, revision count, lateness tiers,
accepted-format confirmation, policy-page links (legal pages later in
the order), real slot/config wiring.

## Direction contract

THESIS: The order journey is a checked sheet filling row by row —
each status a stamped cell the visitor can verify before paying,
refusing vague "just submit and wait" service pages.

OWN-WORLD: Inherits The Checked Sheet unchanged: pale ruled grid,
white sheet, plum-black ink, berry Committed strategy owning the
Review stamp, active states, and primary action; near-sharp cells,
pill controls, one sans family with tabular figures, inline SVG only.

STORY: A student reads the stamped timeline, sees exactly what to
prepare and where checks and review happen, understands revisions,
lateness, and the waiting list honestly, then starts an order.

FIRST VIEWPORT: Compact sheet header with capacity chip; plain claim
(no highlight), one-line sub, primary Start-an-order action (cara-cta)
beside the slot chip; the stamped timeline begins immediately below.

FORM: Established Checked Sheet world (landing roll seed:22af3d883d8dad3a); surface structure confirmed in the shape brief — stamped timeline rows per SITE-SPEC §4.3 — no surface roll, composition settled.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
