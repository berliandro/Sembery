# Sembery — project context

## What this is

- Sembery is a side project run by two friends: a SmartPLS (PLS-SEM)
  data-processing service for university students, starting with UPH.
- Customers submit their research dataset and model; we return only the
  processed results. The SmartPLS software never goes to the customer.
- This is an analysis service, NOT "joki". Results are reported honestly
  (see Policies).
- Name: SEM + Ber (Berliandro) + Ery (Jery). It sounds like "sembari"
  (Indonesian for "while" / a side activity). A berry on its branch also
  looks like an SEM diagram.
- At init the repository is empty: no website or code scaffold yet. Do not
  assume a stack has been chosen (see WordPress OPEN item below).
- GitHub repository: https://github.com/berliandro/Sembery.git

## People

- Patrick Norman Berliandro ("Ber", "andro", "berliandro"; the user):
  builds the website, order flow, and design.
- Jeremy Situmeang ("Jery", "Ucok"): handles Midtrans, drafts the terms
  and conditions, and is the link to his mother.
- Jeremy's mother: UPH college teacher, thesis/academic supervisor of UPH
  students, SmartPLS expert, and author. She reviews every result before
  delivery. Most early customers will come through her students.
- OPEN/unsure: her exact publisher relationship. She works with a
  publisher; Ber is unsure whether Sembery would be the publisher. Do not
  state either version as fact.

## Website rules (when built)

- Responsive: laptop landscape and phone portrait. Accessible color
  contrast. It must not look AI-generated. Target audience: college
  students.
- Avoid the black/red/white crypto-style look of a competitor reviewed.
- No customer accounts or logins. Checkout collects only: name, email,
  and an active WhatsApp number.
- Domain plus hosting are needed. "sembery.com" was found at roughly $10
  (not yet purchased).
- WordPress is the likely option. OPEN: whether it can handle checkout.
- Free resources (original SPSS/SmartPLS cheat sheets, sample-size
  calculator, practice dataset) are a good lead-magnet idea; make them
  original. Do NOT create anything about evading plagiarism checks.

## Order flow and capacity (to be built in Notion)

- A slot is the capacity to complete one order. Set slot length from real
  time per order, starting conservative (Jeremy's mother says 3 days max;
  Ber estimates ~6 hours of work; a 5-day standard turnaround gives a
  buffer).
- A slot is reserved only after payment is confirmed.
- Main flow: Paid -> In progress -> In review <-> Revise -> Delivered.
- Waiting-list flow: Waiting list -> Notified -> Payment, then it joins
  the main flow. No payment is taken while someone is only on the
  waiting list.
- Express may take its own slot. OPEN: exact rule.
- The lateness clock starts only when payment is confirmed AND the order
  form is complete.
- Only show true capacity numbers to customers. No fake scarcity.
- OPEN: maximum waiting-list size, claim deadline after "Notified",
  revision limit.

## Order form (to confirm with Jeremy's mother)

- Required: dataset; model structure (constructs, indicators, and the
  paths to test); expected output; name; email; WhatsApp.
- Theory or hypothesis: likely required, because it justifies the paths.
  OPEN until confirmed.

## Pricing (DRAFT, not final)

- Three variables: (1) data complexity, basic or advanced; (2)
  interpretation of results, yes or no; (3) turnaround time. Customers
  tick the add-ons.
- Example numbers only: Basic Rp1jt, Advanced Rp1.5jt, interpretation
  +Rp500rb, standard 5 days +Rp0, express +25%.

## Policies (for terms and conditions)

- Results are reported as they are. Hypotheses are not guaranteed to be
  supported; a "not supported" result still counts as delivered. We never
  alter data to change an outcome.
- Compensation if we are late. OPEN: amounts/rules not yet defined.
- Data privacy: consent, retention period, deletion. Customers upload
  personal data, so Indonesia's PDP Law (UU 27/2022) applies.
- Jeremy is collecting template terms from other sites.

## Payments, Discord, and social proof

- Midtrans is the leading payment option; Jeremy is checking its current
  document requirements. Fallbacks: manual bank transfer or virtual
  account. OPEN: final choice.
- Discord: yes, for community and announcements only. Datasets never go
  through Discord. A secretary bot already exists, so no human admins are
  needed.
- No certification is needed.
- Social media is phase two, but start posting early because account age
  and activity build trust.
- Social proof: the publisher partnership (see the caveat under People),
  plus a free pilot for graduates of Jeremy's mother's supervision using
  their already-finished data for practice, with testimonials. Get their
  permission to reuse data and to quote or show anonymized results.

## Notion workspace

- Notion structure (built 2026-12-07 with Ber's approval): TeamSpace
  HQ has a "Sembery" home page; Pricing — DRAFT, Terms, Decisions,
  Open questions, and Pilot sit under it, details nested inside each.
- One Orders database (formerly "Tasks Tracker") holds orders and the
  waiting list: Waiting List -> Notified -> Paid -> In progress ->
  In Review <-> Revise -> Delivered -> Settled -> Archive. Settled =
  customer accepted delivery; move to Archive 24h later. Active/
  Settled/Archive views keep it uncluttered (no auto-archive).
- Order properties: Customer, Email, WhatsApp, Package, Interpretation,
  Priority (Standard/Express), Payment confirmed, Form complete,
  Due date, Settled date, Assignee, Review notes. Page template =
  order dossier. The 13 example rows shown to Jeremy are in Trash
  (restorable). Propose structural Notion changes to Ber first; never
  delete real rows without Ber's approval.
- Project `opencode.json` defines a remote MCP server `notion-sembery`
  pointing at Notion's hosted MCP (https://mcp.notion.com/mcp), enabled by
  default (V2 has no `enabled` field; omit `disabled`). OAuth only:
  never ask Ber to paste tokens and never write secrets into files.
- Ask Ber before any destructive action.

## Open items (do not treat as decided)

- Business name confirmation; domain purchase; hosting; whether
  WordPress can handle checkout.
- WhatsApp number: separate cheap number vs. existing.
- Final prices and packages; turnaround numbers; the express-slot rule.
- Maximum waiting-list size; claim deadline after "Notified"; revision
  limit.
- Order form: whether theory/hypothesis is required (confirm with
  Jeremy's mother).
- Payment provider final choice (Midtrans document requirements;
  transfer/virtual-account fallbacks).
- Privacy policy and final terms text, including late-compensation rules.
- Whether SmartPLS's license allows commercial use (check terms or ask
  them).
- Jeremy's mother's exact publisher relationship (see People).
