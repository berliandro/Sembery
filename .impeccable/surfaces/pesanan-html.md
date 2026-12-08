---
version: 1
slug: "pesanan-html"
primary_target: "pesanan.html"
related_targets: []
---

# Pesanan — surface brief

Mode: Operate. Scope: order confirmation only (pesanan.html
prototype; production route /pesanan/[orderId]/selesai).

Audience and job: a student who just paid (demo flow). They must see
their order ID, example total and dates, what happens next, and
anything still needed from them — then reach order status.

Proof and constraints: confirmation panel with copyable demo order ID
(from ?order= param, default DEMO-000000, labelled demo), package/
interpretation/total from the prototype CONFIG pattern (labelled
example), start/estimated-delivery example dates computed in-page,
three next-step rows, and a still-needed panel previewable via
?state=needsfix (demo data-check issue). No real order, payment, or
download is faked. English default with EN/ID toggle at the bottom
of the page. Static code-first prototype inside the established
Checked Sheet world.

Unresolved: real order IDs/storage, payment confirmation source,
start-date rules, download delivery (status surface).

## Direction contract

THESIS: Confirmation is a checked sheet receipt — order ID, total,
and dates ruled in rows the student can copy and keep, refusing
vague "thank you" pages that strand the customer without proof.

OWN-WORLD: Inherits The Checked Sheet unchanged: pale ruled grid,
white sheet, plum-black ink, berry Committed strategy owning the
Paid stamp, order ID, and primary actions; near-sharp cells, pill
controls, one sans family with tabular figures, inline SVG only.

STORY: A student who just paid sees their demo order ID and example
dates, copies the ID, reads the next steps (or the one fix needed),
then tracks progress on the status page.

FIRST VIEWPORT: Compact sheet header with capacity chip; plain claim
(no highlight), one-line sub; the confirmation panel with order ID
and summary rows begins immediately below; primary status action
inside it.

FORM: Established Checked Sheet world (landing roll seed:22af3d883d8dad3a); surface structure confirmed in the shape brief — confirmation sheet per SITE-SPEC §4.14 — no surface roll, composition settled.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
