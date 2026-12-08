---
version: 1
slug: "bayar-html"
primary_target: "bayar.html"
related_targets: []
---

# Bayar — surface brief

Mode: Operate. Scope: payment page only (bayar.html prototype;
production route /bayar/[orderId]). Order confirmation and status
lookup are later surfaces.

Audience and job: a student who created an order (or claimed a slot
and finished the form), paying before the soft hold expires. They
must see the order total, choose a payment method, and understand
that their slot is confirmed only after payment is confirmed.

Proof and constraints: order summary from the prototype CONFIG
pattern (labelled example amounts, filled via data-amt as on
layanan/klaim); live soft-hold countdown (15-minute example window,
persisted demo deadline, flips to expired at zero); methods shown as
prototype radio options (QRIS / virtual account / manual transfer)
labelled as published-when-enabled — no live provider integration
faked, Sembery never collects card details; manual-transfer branch
shows a demo unique amount and simulated proof picker; outcome
states waiting / paid / expired / failed / slot-no-longer-available
previewable via ?state= demo param (paid is also the default
post-pay-click demo outcome), each with one clear next action and no
charge implied where none occurred. English default with EN/ID
toggle at the bottom of the page. Static code-first prototype
inside the established Checked Sheet world.

Unresolved: final payment provider and enabled methods, soft-hold
duration, manual-transfer confirmation time and unique-code format,
production status polling/webhooks, receipt delivery.

## Direction contract

THESIS: Payment is a checked sheet with a visible deadline — order,
total, method, and hold countdown on one ruled panel, refusing dark
checkout patterns and pay-first ambiguity about slot confirmation.

OWN-WORLD: Inherits The Checked Sheet unchanged: pale ruled grid,
white sheet, plum-black ink, berry Committed strategy owning the
hold stamp, countdown, selected method, and primary Pay action;
near-sharp cells, pill controls, one sans family with tabular
figures, inline SVG only.

STORY: A student verifies their example total, picks a method
(manual transfer gets a demo unique amount + proof picker), pays in
the demo flow, and lands on a clear paid/expired/failed/slot-gone
state with exactly one sensible next step.

FIRST VIEWPORT: Compact sheet header with capacity chip; plain claim
(no highlight), one-line sub; the payment panel with hold countdown
and order summary begins immediately below; primary Pay action
inside it.

FORM: Established Checked Sheet world (landing roll seed:22af3d883d8dad3a); surface structure confirmed in the shape brief — order summary, method radios, hold countdown, demo outcome states per SITE-SPEC §4.13 — no surface roll, composition settled.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
