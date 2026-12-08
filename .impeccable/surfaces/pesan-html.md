---
version: 1
slug: "pesan-html"
primary_target: "pesan.html"
related_targets: []
---

# Pesan — surface brief

Mode: Operate. Scope: order form only (pesan.html prototype;
production route /pesan). Payment, claim, confirmation, and status
lookup are later surfaces in the order.

Audience and job: a student with data and model ready, on a phone,
completing an order correctly in minutes. Success = a complete,
valid order draft with the right package, honest agreements ticked,
and a live price summary they understood before submitting.

Proof and constraints: five-step stepper (Package and capacity ->
Your details -> Research brief and model -> Data upload -> Review
and agree) on one page; persistent live price summary (sticky panel
on laptop, in-flow collapsible bar on phone) driven by the same
prototype CONFIG logic as layanan; capacity checked at Step 1 and
again at final submit (full state previewable via ?slots=full, which
switches to the waiting-list branch: contact + package interest only,
no data, no payment); draft autosaved in localStorage; inline
validation in the visitor language; file checks limited to type/size
in the prototype and labelled as such (real content checks are
server-side later, never faked). Submit ends at a clearly labelled
prototype demo confirmation — no real order, no payment. English
default with EN/ID toggle at the bottom of the page. Reviewer stays
anonymous. Static code-first prototype inside the established
Checked Sheet world.

Unresolved: exact expected-output list (confirm with Jeremy's
mother), final prices/capacity/file-size limit (example CONFIG only),
accepted formats final confirmation, production backend/storage,
payment integration (later surface).

## Direction contract

THESIS: The order form is the checked sheet being filled cell by
cell — package, details, model, data, agreement — each step
verified before the next, refusing long ambiguous forms and
pay-first surprises.

OWN-WORLD: Inherits The Checked Sheet unchanged: pale ruled grid,
white sheet, plum-black ink, berry Committed strategy owning the
active step, primary actions, and price summary total; near-sharp
cells, pill controls, one sans family with tabular figures, inline
SVG only.

STORY: A student chooses a package against real capacity, fills
their details and model, uploads checked data, reviews an honest
summary with agreements, then continues to payment (later surface)
—or joins the waiting list without paying when slots are full.

FIRST VIEWPORT: Compact sheet header with capacity chip; plain claim
(no highlight), one-line sub, stepper beginning at Step 1 Package;
live price summary visible beside it on desktop, collapsed bar on
phone.

FORM: Established Checked Sheet world (landing roll seed:22af3d883d8dad3a); surface structure confirmed in the shape brief — five-step form sheet plus waiting-list branch per SITE-SPEC §4.10 — no surface roll, composition settled.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
