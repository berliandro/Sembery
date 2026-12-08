---
version: 1
slug: "status-html"
primary_target: "status.html"
related_targets: []
---

# Status — surface brief

Mode: Operate. Scope: order status lookup and timeline only
(status.html prototype; production routes /status, /status/[orderId]).

Audience and job: a student returning days later with order ID +
email (no login). They must see where their order stands on the
Paid -> In progress -> In review <-> Revise -> Delivered timeline,
download results when delivered (prototype placeholders), and
request a revision.

Proof and constraints: lookup validates demo credentials only
(order IDs starting DEMO- + valid email shape; wrong combinations
get one generic error, no enumeration) and is labelled prototype;
timeline states previewable via ?state=inprogress|review|revise|
delivered|late demo params with the current step berry-highlighted;
delivered state shows disabled prototype download buttons, a
revision-request form (demo submit switches to revise state), and a
consented-testimonial panel (demo); late state shows the delay
notice with compensation wording deferred to the published policy
(no invented tiers). No backend, storage, or real downloads faked.
English default with EN/ID toggle at the bottom of the page. Static
code-first prototype inside the established Checked Sheet world.

Unresolved: real order storage/lookup security and rate limiting,
download expiry, revision limit count, testimonial storage/consent,
lateness compensation tiers.

## Direction contract

THESIS: Status is the order's own checked sheet filling row by row —
each state stamped as it happens, refusing both silent waiting and
fake live tracking.

OWN-WORLD: Inherits The Checked Sheet unchanged: pale ruled grid,
white sheet, plum-black ink, berry Committed strategy owning the
current-step stamp, active states, and primary actions; near-sharp
cells, pill controls, one sans family with tabular figures, inline
SVG only.

STORY: A returning student enters ID + email, sees their stamped
timeline with the current step lit, downloads (demo) when delivered,
or requests a revision that loops the timeline back to review.

FIRST VIEWPORT: Compact sheet header with capacity chip; plain claim
(no highlight), one-line sub; the lookup form panel begins
immediately below with order ID + email fields.

FORM: Established Checked Sheet world (landing roll seed:22af3d883d8dad3a); surface structure confirmed in the shape brief — lookup plus stamped timeline per SITE-SPEC §4.15 — no surface roll, composition settled.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
