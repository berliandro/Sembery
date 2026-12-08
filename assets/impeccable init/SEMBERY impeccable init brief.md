# SEMBERY: /impeccable init brief

I am Berliandro ("Ber"). Run the impeccable skill's init for this project using
EVERYTHING below as my answers. Ask me a question only if something is truly
missing and cannot be inferred, and batch all your questions into one message.
Do not interview me about things already answered here.

## 0. What I want you to do (in order)
1. Run init and write PRODUCT.md from Section 1 (product truth: who it is for,
   what it does, brand personality, principles, anti-references, constraints).
   If the project already has an AGENTS.md or earlier context file, read it
   first and do not duplicate it.
2. Save Sections 2 to 8 verbatim-in-spirit as docs/SITE-SPEC.md. Reference it
   from PRODUCT.md. Keep every OPEN item marked OPEN.
3. Do NOT build any pages yet. Do NOT choose final colors, fonts or a logo yet.
4. Finish with a short report: what you wrote, what is still OPEN, and the order
   in which you recommend we shape and build the pages (I expect to run shape
   per page next, then document once a visual system exists).

Hard rules for the whole project:
- NEVER fabricate testimonials, reviews, customer counts, logos, publisher
  names, statistics or claims. Use clearly marked placeholders like
  {{PUBLISHER_NAME}} until I supply the real thing. Components that need real
  data (testimonials, sample results) must have a designed "not yet available"
  state and stay hidden until real data exists.
- NEVER show fake scarcity. Every capacity or waiting-list number shown to
  visitors must come from real data.
- All prices, capacity, turnaround, claim window, contact details and policy
  numbers live in ONE config source. No hardcoded numbers in components or copy.
- Primary language of all visitor-facing copy: Bahasa Indonesia, friendly and
  clear, addressing the visitor as "kamu". Write this spec in English.

## 1. Product context (for PRODUCT.md)

### 1.1 What Sembery is
Sembery is a SmartPLS (PLS-SEM) data-processing service for university students
writing a thesis or research paper, starting with UPH. A customer submits a
dataset they have already collected, plus their research model. We process it in
SmartPLS, a reviewer checks the results, and we deliver the processed output
(optionally with a written interpretation). The SmartPLS software itself is
never sold or given to customers. We only deliver results.
It is an analysis service, not "joki": the student's thesis remains theirs, and
we never alter data to change an outcome.

### 1.2 Name and story
Sembery = SEM (Structural Equation Modeling) + Ber (Berliandro) + Ry (Jery,
Jeremy Situmeang). It sounds like "sembari" (Indonesian for "while" or "on the
side"): we run this as a side project and it might grow into something big.
A berry on its branch resembles an SEM path diagram (berries as latent variables
drawn as ovals, small leaves or buds as indicators drawn as rectangles, branches
as paths). This idea should drive the logo and illustration language. Candidate
tagline directions (pick or improve): "Sembari kamu fokus nulis, datanya kami
olah." / "Olah data SmartPLS, tanpa drama."

### 1.3 People
- Ber: builds the product, website, order flow and design.
- Jeremy Situmeang: Midtrans, terms and conditions, liaison with his mother.
- Jeremy's mother: academic supervisor of UPH students and SmartPLS expert,
  works with a publisher. She reviews results before delivery and is the source
  of the first customers and the free pilot.

### 1.4 Users
- Primary: Indonesian undergraduate and graduate students (starting with UPH
  management students) who already have survey data and need PLS-SEM results
  for a thesis. Typically on a phone, often stressed, on a deadline, unsure
  what output they need, wary of scams and of being judged for asking for help.
- Secondary: students' supervisors who recommend us.
- Their job to be done: "Get correct PLS-SEM results I can understand and put in
  my thesis, from a source I can trust, without being embarrassed or scammed."

### 1.5 Brand personality and principles
- Personality: friendly, calm, credible, a little playful (the berry), academic
  but not stiff. Like a smart senior student who is honest with you.
- Principles:
  1. Trust before conversion: show how it works, what is and is not included,
     and the honest-results promise before asking for money.
  2. Radical clarity: price, turnaround, deliverables and rules visible up front.
  3. Honest numbers and honest results. No dark patterns.
  4. Mobile first for the order flow. A student should be able to order from a
     phone in a few minutes.
  5. Privacy by default: collect only what is needed, say what happens to it.
- Anti-references (avoid): the black, red and white crypto-style look of a
  competitor we reviewed; generic purple-gradient SaaS; glassmorphism blobs;
  stock photos of smiling students; emoji spam; AI-generic hero illustrations;
  a cluttered page of downloads with no hierarchy; any "guaranteed pass" or
  "dijamin lolos" style claims.
- Competitor lessons: that site's UI was dated, its checkout was broken, it
  ran out of AI tokens mid-process, and it allowed registration with an empty
  or unverified email. Do better on reliability, clarity and validation.

### 1.6 Platform and constraints
- Platform: web, responsive. Must work well on laptop (landscape) and phone
  (portrait). Many users are on mid-range Android phones and mobile data.
- Accessibility: WCAG AA contrast minimum, full keyboard use, visible focus,
  respects reduced-motion, semantic structure, form labels and errors that
  screen readers can follow.
- Stack: OPEN. Recommend the simplest option that supports a multi-step order
  form, file upload, Midtrans (or manual transfer fallback), and writing orders
  to a Notion Orders database. WordPress is only a candidate. Propose, do not
  assume.
- Visual direction: let impeccable propose it, within the berry-and-SEM-diagram
  concept above. Light-first. Dark mode optional later.

## 2. Site map (nested)
- / Landing page
- /layanan Services and pricing
- /cara-kerja How it works
- /contoh-hasil Sample results (appears only after the pilot supplies real,
  anonymized samples)
- /tentang About and trust
- /faq FAQ
- /komunitas Community (Discord)
- /resources Free resources (phase 2, except the data template which is phase 1)
- /kontak Contact
- Order flow
  - /pesan Order form (multi-step)
    - Step 1 Package and capacity check
    - Step 2 Your details
    - Step 3 Research brief and model
    - Step 4 Data upload
    - Step 5 Review and agree
  - /waiting-list Waiting list (when capacity is full)
  - /klaim/[token] Claim page (waiting-list person who was notified)
  - /bayar/[orderId] Payment
  - /pesanan/[orderId]/selesai Order confirmation
  - /status Order status lookup, then /status/[orderId]
- Legal
  - /syarat-ketentuan Terms and conditions
  - /privasi Privacy policy
  - /kebijakan-keterlambatan-refund Lateness and refund policy
- System: 404, error, expired link, order not found, maintenance.
No customer accounts anywhere. Orders are identified by a non-guessable order
ID plus the email used at checkout.

## 3. Global elements (on every page unless stated)
- Header: Sembery logo (links to /), nav (Layanan, Cara Kerja, Tentang, FAQ,
  Komunitas), primary button "Pesan Sekarang", and a LIVE capacity chip
  (for example "Slot tersedia: 3 dari 5" or "Slot penuh, waiting list dibuka").
  On mobile: collapsed menu with the button and capacity chip still visible.
- Footer: logo and one-line description; links to all main pages; legal links;
  WhatsApp and email; social links (phase 2); Discord; short privacy note;
  copyright. Tagline here is fine.
- Capacity states (single source of truth, used in header, landing, pricing and
  order form): Open, Last slots (threshold in config), Full with waiting list
  open (show real earliest start estimate), Waiting list full (show "ditutup
  sampai {{date}}" plus a "kabari saya" email capture).
- Help access: a WhatsApp help link (floating on mobile in order and payment
  pages only, not on the landing page).
- Reusable components to design once: stepper, live price summary, status
  timeline, capacity chip, package card, add-on checkbox card, FAQ accordion,
  alert and notice styles, empty states, loading and skeleton states, form
  fields with inline validation, file upload dropzone, countdown timer.

## 4. Page specs

### 4.1 Landing page (/)
Purpose: in under 30 seconds the visitor understands what we do, believes it is
legit, and either orders or scrolls to learn more.
Sections in order:
1. Header (Section 3).
2. Hero
   - H1 (propose 3 options in Bahasa Indonesia, for example "Data skripsi
     kamu, diolah dengan SmartPLS. Kamu tinggal baca hasilnya.")
   - Subheadline: one sentence on PLS-SEM processing plus optional
     interpretation, with a realistic turnaround from config.
   - Primary CTA "Mulai Pesan" (goes to /pesan). Secondary "Lihat cara kerja"
     (scrolls to How it works).
   - Trust microcopy row: "Hasil dilaporkan apa adanya", "Data kamu
     dijaga", "Estimasi {{turnaround}} hari".
   - Visual: the berry-branch-as-SEM-diagram illustration, ideally with subtle
     motion that respects reduced-motion. No stock photos.
3. Social proof strip: {{PUBLISHER_NAME}} partnership and referral from
   supervisors, using only verified facts. Hidden or placeholder until verified.
4. The problem: three short pain points (model confusion, tool cost and
   learning curve, deadline pressure) written with empathy, no shaming.
5. What you get: deliverables list in plain language (reliability and validity
   tables, path coefficients and significance, R-squared and effect sizes,
   mediation or moderation if requested, plus optional written
   interpretation). Mark the exact list OPEN until confirmed with Jeremy's
   mother.
6. How it works: four steps (Pilih paket, Kirim data dan model, Kami olah dan
   review, Terima hasil) with a link to /cara-kerja.
7. Pricing preview: package cards (Basic, Advanced), add-on chips (Interpretasi,
   Express), prices from config marked "contoh" until final, and a link to
   /layanan. Capacity chip repeated here.
8. Our honesty promise: three commitments (results reported as they are; we
   never alter data to change an outcome; your data stays private) and a short
   note that this is an analysis service where the thesis remains the
   student's own.
9. Sample result teaser: appears only when real anonymized samples exist,
   links to /contoh-hasil. Otherwise hidden.
10. Testimonials: appears only with at least 3 real, consented testimonials.
    Otherwise hidden.
11. Free resources teaser (phase 2): hidden until /resources exists.
12. FAQ preview: 6 questions with an accordion and a link to /faq.
13. Community: Discord block with what it is for (updates, Q and A with other
    students) and a note that datasets are never shared there.
14. Final CTA: "Siap olah datamu?" plus capacity chip and the order button.
15. Footer.

### 4.2 Services and pricing (/layanan)
1. Page header and one-line promise.
2. Package comparison: Basic versus Advanced. Plain-language definition of each
   (what model complexity, what outputs). Definitions are OPEN, to confirm with
   Jeremy's mother. Prices from config, marked "contoh" until final.
3. Add-ons: Interpretasi hasil (what it includes, example excerpt when
   available) and Express (what it means, when it is available, extra percent
   from config, and that it is only offered when capacity allows).
4. Turnaround: standard days from config (state whether working days or
   calendar days, OPEN), express days, and when the clock starts (payment
   confirmed AND order form complete).
5. Interactive price calculator: the same logic as order Step 1 with a live
   total.
6. What is not included: we do not collect your data, write your thesis,
   alter data, or guarantee significant results.
7. Capacity status block with the real earliest start date when full.
8. Pricing FAQ (3 to 5 questions) and a CTA to /pesan.

### 4.3 How it works (/cara-kerja)
1. Timeline of the full journey with who does what and typical duration:
   order, payment, data check, processing, review, delivery, revision.
2. What you need before ordering: collected survey data in Excel or CSV, your
   research model (constructs, indicators, hypothesized paths), your expected
   output. Link to the downloadable data template.
3. What happens to your data (short, links to /privasi).
4. Revisions: how many are included (OPEN), what counts as a revision versus a
   new order.
5. Lateness: what happens if we are late and how compensation works (links to
   the policy page). The slot and waiting-list system explained simply: why we
   cap orders, and what the waiting list means (no payment until a slot opens).
6. CTA.

### 4.4 Sample results (/contoh-hasil)
Hidden until real anonymized samples exist. Contents: a sample path model
diagram image, sample tables with annotations explaining how to read them,
what the optional interpretation looks like, and a note that samples are
anonymized and shared with permission.

### 4.5 About and trust (/tentang)
Sembery story (the name, the side-project origin, the berry), the people
(Ber and Jeremy, short bios), the academic reviewer and publisher partnership
(only verified facts; how we describe the reviewer role is OPEN), our values
(the honesty promise), and contact. A short "Apa yang tidak kami lakukan"
(what we do not do) block.

### 4.6 FAQ (/faq)
Grouped accordion. Groups and example questions (answers to be written with
placeholders where policy is OPEN):
- Basics: What is PLS-SEM and SmartPLS? Do I need to own SmartPLS? Is this
  joki? Which data formats?
- Ordering: What do I need to prepare? Can I order if I have not collected
  data yet? What if my model or theory is wrong?
- Results: Will my hypotheses be supported? (honest answer: we report results
  as they are) Do you explain the results? Can I get revisions?
- Time and money: How long does it take? What is express? What payment methods
  work? Refunds? What if you are late?
- Privacy: What happens to my data? How long do you keep it? Who sees it?
- Community: What is the Discord for?
Include a "Masih ada pertanyaan?" WhatsApp block at the bottom.

### 4.7 Community (/komunitas)
What the Discord is for, rules (no datasets, no personal data, no requests for
someone to do your whole thesis), what the secretary bot does (OPEN), join
button, and a link to the rules.

### 4.8 Free resources (/resources), phase 2
Grid of original resources, each with title, description, format, size and a
download button, with clear hierarchy (not a wall of cards). Phase 1 only: the
Sembery data template (Excel) used by the order form. Phase 2 ideas: a
PLS-SEM reading guide, a sample size calculator, a practice dataset. All
original. Do NOT include anything about evading plagiarism checks.

### 4.9 Contact (/kontak)
WhatsApp (number OPEN), email, response hours, and a simple contact form.
Message that order-specific questions should include the order ID.

### 4.10 Order form (/pesan), multi-step
Overall: stepper showing 5 steps, a persistent live price summary (sticky on
laptop, collapsible bottom sheet on phone), draft autosaved in the browser,
back and next without data loss, inline validation, clear error messages in
Bahasa Indonesia, and a capacity check at Step 1 and again at final submit.

Step 1 Package and capacity
- Data complexity: Basic or Advanced, each with a one-line plain explanation.
- Add-on: Interpretasi hasil (checkbox card).
- Turnaround: Standard (default, from config) or Express (only if allowed).
- Live capacity message. If slots are available: proceed. If full: the primary
  button changes to "Gabung waiting list" and the flow switches to the waiting
  list path (collects contact details and package interest only, no data, no
  payment).
- Live total.

Step 2 Your details
- Name, email, WhatsApp (validate format and confirm both by sending a
  confirmation message, since all updates go there), university (UPH preselected
  plus "other"), study program, how you heard about us (including "referred by
  my supervisor").
- Short note on how we will contact you.

Step 3 Research brief and model
- Research title and one-paragraph objective.
- Hypotheses: a repeatable row (from construct, to construct, expected
  direction). Required.
- Model structure: constructs, indicators per construct, mediators and
  moderators, with an option to upload a model diagram image. Required because
  SmartPLS needs the model structure.
- Theory references: optional.
- Expected output: checklist of outputs (reliability and validity, discriminant
  validity, path coefficients, bootstrapping significance, R-squared, effect
  size, predictive relevance, mediation, moderation, multi-group). Required,
  at least one. Exact list OPEN.
- Sample size and data status: data must already be collected. If "not yet
  collected", show a friendly stop message pointing to /resources.

Step 4 Data upload
- Download link for the Sembery data template.
- Dropzone for .xlsx or .csv (other formats OPEN), size limit from config,
  progress and clear errors.
- Automatic checks: header row present, no empty columns, row count, no
  obvious personal identifiers, with a readable summary for the customer.
- Checkbox: "Data ini tidak berisi nama atau identitas responden."
- Privacy notice about retention and deletion.

Step 5 Review and agree
- Full summary of choices with edit links per section, plus price breakdown
  and estimated start and delivery dates.
- Required checkboxes: Terms and privacy; "I understand results are reported
  as they are and hypotheses are not guaranteed to be supported"; "I have the
  right to use this data and respondents gave consent where required".
- Button "Buat pesanan dan lanjut bayar".
- Final capacity re-check. If slots filled in the meantime, move the person to
  the waiting list with a clear explanation and no charge.

### 4.11 Waiting list (/waiting-list)
- Confirmation of joining, with the person's real position in the queue and the
  real earliest start estimate.
- What happens next: we notify by WhatsApp and email when a slot opens; there is
  a claim window (from config, default proposed 48 hours); after that the next
  person is notified. No payment now.
- Ability to leave the list.
- When the list is at its cap: closed state with the date it reopens, plus the
  "kabari saya" email capture.

### 4.12 Claim page (/klaim/[token])
- Shows the offer reserved for the person, a countdown to the deadline, the
  package they chose and the price summary.
- Button continues to data upload (Step 4) then Review then payment.
- Expired state: "Waktu klaim habis", explains what happened, and offers to
  rejoin at the back of the list. Invalid token state.

### 4.13 Payment (/bayar/[orderId])
- Order summary: ID, package, add-ons, turnaround, total.
- Payment methods: only those actually enabled (Midtrans options such as QRIS
  and virtual account, or manual transfer, OPEN). Clear instructions per method.
- Hold and expiry countdown (soft hold duration OPEN: short for instant
  methods, longer for manual transfer). The slot is confirmed only after
  payment is confirmed; the soft hold prevents double selling. Confirm this
  approach with Jeremy.
- Live payment status, auto-updating, with these states: waiting, paid
  (redirects to confirmation), expired, failed, slot no longer available
  (explain and offer the waiting list at the front, no charge).
- Trust notes: payment handled by the provider, we never see card details.
- Manual transfer flow, if used: unique amount or reference code, a proof
  upload, and "we will confirm within X hours" (OPEN).
- WhatsApp help link and a receipt download after payment.

### 4.14 Order confirmation (/pesanan/[orderId]/selesai)
- "Pembayaran diterima" with order ID, calculated start date and estimated
  delivery date.
- What happens next in three steps, and anything we still need from the
  customer (shown clearly if the data check found issues).
- Links to the status page, Discord and WhatsApp. Copy-able order ID.

### 4.15 Order status (/status, /status/[orderId])
- Lookup: order ID plus email (no login). Rate limit the lookup and give a
  generic error for wrong combinations.
- Status timeline: Paid, In progress, In review, Revise (loops back), Delivered.
  Current step highlighted, with the estimated delivery date.
- If late: a clear notice and what the customer is entitled to under the
  policy.
- When delivered: secure, expiring download links; a revision request form
  (within the revision limit); and, after delivery, a gentle request for a
  testimonial with an explicit consent checkbox for publishing it.
- Revision state: shows what was requested and the new estimate.

### 4.16 Legal pages
- /syarat-ketentuan: scope of service; what we do and do not do; the
  honest-results clause (results reported as they are, no guarantee, "not
  supported" still counts as delivered, no data alteration); customer
  responsibilities (data ownership, consent, anonymization); order and payment;
  turnaround and when the clock starts; revisions; intellectual property of
  deliverables; limitation of liability; changes to terms; contact. Jeremy is
  drafting from templates. Mark as DRAFT, to be reviewed.
- /privasi: what we collect, why, legal basis and consent under Indonesia's PDP
  Law (UU 27/2022), where it is stored, who can access it, retention period and
  deletion process, customer rights and how to exercise them, cookies and
  analytics, contact. Retention period OPEN.
- /kebijakan-keterlambatan-refund: how lateness is measured (from confirmed
  payment AND complete order form), compensation tiers (OPEN), refund
  conditions (before processing starts, after, data unusable), waiting-list
  customers are never "late" before they pay, and how to claim.

### 4.17 System pages
404, generic error, order not found, expired or invalid link, maintenance,
and a global banner for capacity or incident notices. All use brand language
and give a way forward (home, status, WhatsApp).

## 5. Transactional messages (WhatsApp and email), copy skeletons needed
Order created (awaiting payment); payment received; processing started; data
issue found (what to fix); sent to review; delivered with links; revision
received; delay notice; waiting list joined; slot available (claim link and
deadline); claim reminder; claim expired; payment expiring. Each message states
the order ID, what happened, what happens next, and a help link.

## 6. Data and config model
- Config (single source): package prices, add-on prices or percentages,
  turnaround days, express rules, slot capacity, last-slots threshold, waiting
  list cap, claim window, soft-hold duration, revision limit, file size limit,
  retention period, WhatsApp number, email, Discord link, feature flags for
  hidden sections.
- Orders: id, status (Draft, Pending payment, Paid, In progress, In review,
  Revise, Delivered, Expired or Cancelled), package, add-ons, turnaround,
  totals, customer details, research brief, uploaded file reference, timestamps
  for payment, start, due and delivery, revision count, notes.
- Waiting list: id, status (Waiting list, Notified, Claimed, Expired), position,
  contact details, package interest, notified-at and claim deadline.
- Orders and waiting-list entries must be mirrored into Notion databases so we
  can run the operation there. The integration approach is OPEN.

## 7. Non-functional requirements
- Performance on mid-range phones and mobile networks: small images, minimal
  JavaScript on content pages, fast first paint.
- SEO basics in Bahasa Indonesia (olah data SmartPLS, analisis PLS-SEM), proper
  titles, descriptions, headings, sitemap and share previews. No keyword
  stuffing and no misleading claims.
- Security: validate and limit uploads, scan files if feasible (OPEN), signed
  expiring download links, non-guessable IDs, rate limiting on lookups and
  forms, no customer data in logs or analytics, HTTPS only.
- Privacy-respecting analytics only, with a cookie notice if required.
- Honest empty states for anything that depends on real data.

## 8. OPEN items (keep marked OPEN everywhere)
Business name confirmation and domain purchase; payment method; WhatsApp
number; final prices, package definitions and the exact deliverables list;
working versus calendar days; express rules and its slot usage; slot capacity;
waiting list cap and claim window; soft-hold duration; revision limit;
lateness compensation tiers; retention period; manual transfer confirmation
time; how the academic reviewer is described publicly; publisher name and what
may be said about the partnership; SmartPLS commercial-use license check;
tech stack and hosting; Notion integration approach; accepted data formats.

Start now with step 1 of Section 0.