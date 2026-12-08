# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

Production stack: OPEN. Recommend the simplest option that supports a
multi-step order form, file upload, Midtrans (or a manual transfer
fallback), and writing orders to the Notion Orders database. WordPress
is only a candidate — propose, do not assume; whether it can handle
checkout is OPEN until tested.

Static HTML/CSS is the chosen build stack for the current site
(user-confirmed; comp-first build path recorded in
.impeccable/config.json). The rebuilt static pages are a prototype, not
the decided production stack: production scaffold, hosting, payment,
upload, and Notion integration approach remain OPEN.

## Users

Primary users are Indonesian undergraduate and graduate students —
starting with UPH students (management students named first) — who
already have survey data and a research model and need PLS-SEM results
for a thesis. Typically on a phone, often stressed, on a deadline,
unsure what output they need, wary of scams and of being judged for
asking for help.

Secondary users are students' supervisors who recommend Sembery.

Their job to be done: "Get correct PLS-SEM results I can understand and
put in my thesis, from a source I can trust, without being embarrassed
or scammed." The audience is students generally, not UPH only, as the
product grows.

## Product Purpose

Sembery processes a customer's submitted dataset and model in SmartPLS
(PLS-SEM): a reviewer checks the results, and we deliver only the
processed output, optionally with a written interpretation. The
SmartPLS software itself is never sold or given to customers; we only
deliver results. It is an analysis service, not "joki" — the student's
thesis remains theirs.

Success means results delivered as they are — including when a
hypothesis is not supported — reviewed before delivery, within the
turnaround promised once payment is confirmed and the order form is
complete.

## Positioning

Expert-reviewed, honest, results-only processing that a neighboring
service could not truthfully copy: every result is reviewed before
delivery, results are reported as they are, and data is never altered
to change an outcome.

Internally, the reviewer is Jeremy's mother (UPH academic supervisor
and SmartPLS expert, who works with a publisher). How the reviewer role
is described publicly is OPEN (see docs/SITE-SPEC.md, Section 8);
until it is confirmed, public copy must keep the reviewer anonymous —
never name her or her UPH teaching role on the site.

## Operating Context

- Two-person side project. Patrick Norman Berliandro ("Ber") builds
  the product, website, order flow, and design. Jeremy Situmeang
  handles Midtrans, terms and conditions, and is the link to his
  mother. Jeremy's mother reviews results before delivery and is the
  source of the first customers and the free pilot.
- Internal operations run in Notion (one Orders database): Waiting
  List -> Notified -> Paid -> In progress -> In Review <-> Revise ->
  Delivered -> Settled -> Archive. A slot is reserved only after
  payment is confirmed; the lateness clock starts only when payment is
  confirmed AND the order form is complete. No payment is taken while
  someone is only on the waiting list.
- Customer-facing workflows, page specs, transactional messages, and
  the data/config model are specified in docs/SITE-SPEC.md (Sections
  2-8 of the init brief). Order intake requires the collected dataset
  and the research model (constructs, indicators, paths to test);
  hypotheses are required in the planned flow; the exact deliverables
  list is OPEN until confirmed with Jeremy's mother.
- Discord is for community and announcements only. Datasets never go
  through Discord.

## Capabilities and Constraints

- Hard rules: never fabricate testimonials, reviews, customer counts,
  logos, publisher names, statistics, or claims — use placeholders such
  as {{PUBLISHER_NAME}} until real values are supplied, and keep
  components that need real data hidden until that data exists. Never
  show fake scarcity: every capacity or waiting-list number shown to
  visitors must come from real data. All prices, capacity, turnaround,
  claim window, contact details, and policy numbers live in ONE config
  source; no hardcoded numbers in components or copy.
- Visitor-facing copy defaults to English, with an EN/ID toggle at
  the bottom of the page (user-confirmed during landing shaping).
  The Indonesian version is friendly and clear, addressing the
  visitor as "kamu".
- No customer accounts anywhere. Orders are identified by a
  non-guessable order ID plus the email used at checkout.
- Payment: final provider and enabled methods are OPEN. Midtrans is a
  candidate (Jeremy is checking its document requirements), with
  manual bank transfer or virtual account as fallbacks. The slot is
  confirmed only after payment is confirmed.
- Pricing is undecided. Draft example numbers exist in AGENTS.md;
  final prices, package definitions, and turnaround numbers are OPEN.
- Domain and hosting are still needed. "sembery.com" was found at
  roughly $10 and not yet purchased.
- Customer data is personal data under Indonesia's PDP Law
  (UU 27/2022): consent, retention, and deletion rules apply. Privacy
  policy, retention period, and final terms text are OPEN.
- OPEN: whether SmartPLS's licence allows commercial use.
- OPEN (full list in docs/SITE-SPEC.md, Section 8): express rules and
  slot usage; slot capacity; waiting-list cap and claim window;
  soft-hold duration; revision limit; lateness compensation tiers;
  working vs calendar days; accepted data formats; Notion integration
  approach; publisher name and what may be said about the partnership.

## Brand Commitments

- Name: Sembery blends SEM (Structural Equation Modeling) + Ber
  (Berliandro) + Ry (from Jery, Jeremy Situmeang). It sounds like
  "sembari" (Indonesian for "while" / "on the side"): a side project
  that might grow into something big. A berry on its branch resembles
  an SEM path diagram (berries as latent variables, small leaves or
  buds as indicators, branches as paths); this idea should drive the
  logo and illustration language.
- Candidate tagline directions (not final): "Sembari kamu fokus nulis,
  datanya kami olah." / "Olah data SmartPLS, tanpa drama."
- Personality: friendly, calm, credible, a little playful (the berry),
  academic but not stiff — like a smart senior student who is honest
  with you.
- Visual direction: the Crisp Botanical Lab system (docs/NEW TASK.md,
  Option B) is the visual law for the rebuilt site (white/stone ground,
  deep botanical ink, one restrained lime accent, Bricolage Grotesque +
  IBM Plex Sans/Mono). It supersedes docs/WORLD.md and the former dark
  void world (both kept in git history). DESIGN.md records the built
  Botanical system.
- Anti-references: the black/red/white crypto-style look of a
  competitor reviewed; generic purple-gradient SaaS; glassmorphism
  blobs; stock photos of smiling students; emoji spam; AI-generic hero
  illustrations; a cluttered page of downloads with no hierarchy; any
  "guaranteed pass" / "dijamin lolos" style claims. The website must
  not look AI-generated.
- Competitor lessons: that site's UI was dated, its checkout was
  broken, it ran out of AI tokens mid-process, and it allowed
  registration with an empty or unverified email. Do better on
  reliability, clarity, and validation.
- Free resources (cheat sheets, sample-size calculator, practice
  dataset) must be original. Nothing about evading plagiarism checks.

## Evidence on Hand

- AGENTS.md: full project context, decisions, and open items.
- The init brief (pre-reset copy in git HEAD at
  assets/impeccable init/SEMBERY impeccable init brief.md; removed from
  the working tree in the reset): the brief
  behind this record; Sections 2-8 are saved as docs/SITE-SPEC.md.
- docs/SITE-SPEC.md: sitemap, global elements, page specs,
  transactional messages, data/config model, non-functional
  requirements, and OPEN items. The pre-reset prototype was removed from the working tree for the
  WORLD.md rebuild (see the git-history bullet below).
- Git history: the pre-reset site (17 static pages, the Campus
  Collage DESIGN.md, assets/fig1-berry-sem.svg, self-hosted Figtree
  fonts) is committed at 25d8773 ("Backup before full website reset")
  and was removed from the working tree for the WORLD.md rebuild; it is
  recoverable from git and is not the current working-tree state.
- Rebuilt static site (2026-12-08, code-led after comp downgrade): 18
  pages (index, layanan, cara-kerja, tentang, faq, komunitas, kontak,
  pesan, waiting-list, klaim, bayar, pesanan, status, resources,
  syarat, privasi, kebijakan, 404) generated by the single generator
  scripts/build.mjs (`node scripts/build.mjs`); DESIGN.md records the
  built Crisp Botanical Lab system. Surface briefs for all 18 pages are
  in .impeccable/surfaces/ (stale pre-Botanical direction; refresh on
  next surface pass).
- docs/WORLD.md: the superseded pre-Botanical visual world (white/lime
  direction, tokens and illustration law), replaced 2026-12-08 by the
  Crisp Botanical Lab system in docs/NEW TASK.md Option B.
- Notion workspace: "Sembery" home page and Orders database in the
  TeamSpace HQ teamspace. opencode.json: project config, including
  the notion-sembery MCP server.
- GitHub repository: https://github.com/berliandro/Sembery.git
- Absences future work must not fabricate: no testimonials yet (show
  only with at least 3 real, consented testimonials); no sample
  results until the pilot supplies real, anonymized samples with
  permission; no verified publisher name (use {{PUBLISHER_NAME}}); the
  exact publisher relationship is OPEN; no final pricing; no verified
  SmartPLS commercial licence position.

## Product Principles

1. Trust before conversion: show how it works, what is and is not
   included, and the honest-results promise before asking for money.
2. Radical clarity: price, turnaround, deliverables, and rules visible
   up front.
3. Honest numbers and honest results. No dark patterns. An unsupported
   hypothesis still counts as delivered; never alter data to change an
   outcome.
4. Mobile first for the order flow: a student should be able to order
   from a phone in a few minutes.
5. Privacy by default: collect only what is needed, say what happens
   to it.

## Accessibility & Inclusion

The website must be responsive (laptop landscape and phone portrait)
and meet WCAG AA contrast minimum, with full keyboard use, visible
focus, reduced-motion support, semantic structure, and form labels and
errors that screen readers can follow. Many users are on mid-range
Android phones and mobile data, so performance on modest networks is a
constraint (small images, minimal JavaScript on content pages, fast
first paint).
