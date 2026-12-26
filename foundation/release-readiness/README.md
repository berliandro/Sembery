# Sembery release readiness: master plan

Status: research snapshot, **2026-12-18**. This is planning and research material, not legal, tax, or accounting advice. Everything in this folder is docs-only and does not change the app, release workflow, or existing docs.

**Scope.** What the owner must do to release Sembery as an official, paid desktop app: code signing and SmartScreen, payments, Indonesian entity/tax/IP costs, and legal protection around the SmartPLS clean-room position. Current state assumed: public repo `berliandro/Sembery` (source under `MIT OR Apache-2.0`), Windows Rust/egui app v1.10.1, invite-gated releases only, unsigned `setup.exe`, no paid launch yet.

## Read in this order

| File | What it answers |
| --- | --- |
| [`01-code-signing-and-store.md`](01-code-signing-and-store.md) | Signing options available to an Indonesian individual/entity, CA prices, whether EV matters, Microsoft Store route, exact CI steps when signing is added. |
| [`02-payments-and-licensing.md`](02-payments-and-licensing.md) | Midtrans, Mayar, Xendit, Paddle, Lemon Squeezy (closed), Gumroad, Stripe (invite-only preview), Creem/Polar; fees, eligibility, payouts, tax handling, licence-key/activation options. |
| [`03-entity-costs-and-tax.md`](03-entity-costs-and-tax.md) | Individual vs PT Perorangan vs CV/PT, PPh/PPN rules, DJKI trademark/copyright fees, document and accountant costs, cheaper ordering. |
| [`04-legal-protection.md`](04-legal-protection.md) | Indonesian and international IP/consumer/PDP exposure, public-repo risk findings, clean-room do/don't list, questions for a licensed Indonesian IP lawyer. |
| [`CHECKLIST.md`](CHECKLIST.md) | Actionable checklist split into now / before paid launch / after first revenue / before international expansion. |
| [`COST-TABLE.md`](COST-TABLE.md) | Consolidated cost table in IDR and original currency (USD/EUR/CHF), official vs estimate, with timing. |
| [`SOURCES.md`](SOURCES.md) | All sources with dates and what each supports. |

## Key findings at a glance

1. **Azure Artifact Signing is not available to an Indonesian individual or Indonesian entity.** Microsoft Learn (2026) lists individuals only in the USA/Canada and Public Trust organizations only in a set of countries that does not include Indonesia. The lowest-cost realistic route is an international CA's individual or organization certificate: SSL.com IV/OV ($129/yr + eSigner cloud $180/yr = **$309 / ~Rp5.7M year one**) or Certum Standard in the cloud (€209 / ~Rp4.1M/yr, cloud signing via SimplySign). EV costs more and **no longer bypasses SmartScreen since 2024**.
2. **Signing does not instantly remove SmartScreen warnings; it changes the message to a verified publisher and lets reputation carry across releases.** Only the Microsoft Store (MSIX re-signed by Microsoft) avoids SmartScreen download warnings. Store registration is now free for individual and company accounts, but the current Sembery gated installer is a downloader and interactive, so it does **not** qualify for the Store MSI/EXE path; an MSIX build without the gate (or a signed offline installer) would be needed. Every signed file still needs a timestamp; CA/B Forum rules cap a single code-signing certificate at roughly 459–460 days, so annual renewal/reissue is normal.
3. **Do not build on Lemon Squeezy or Stripe from Indonesia.** Lemon Squeezy closed new sign-ups on 2026-11-16 and stops processing payments on 2027-03-31 (official announcement). Stripe in Indonesia is an invite-only preview that accepts **only IDR bank transfer, no cards and no cross-border transactions**; Stripe Managed Payments does not list Indonesia. For international cards use a merchant of record (MoR): **Paddle (5% + $0.50; Indonesia seller allowed; individuals allowed)**, **Creem (3.9% + $0.40; Indonesia supported)**, **Polar (5% + $0.50 + 1.5% non-US cards; Indonesia payout supported)** or **Gumroad (10% + $0.50 + card processing ~2.9% + $0.30; native licence keys; IDR bank payout)**. For Indonesian buyers (QRIS, VA, e-wallet), **Midtrans** accepts individuals with KTP (+ NPWP for cards) and is the cleanest local gateway; **Mayar** accepts individuals with KTP and offers payment links, with stacked channel + platform fees.
4. **Fulfilment is the hidden work.** The existing invite gate requires the maintainer to regenerate `keyring.json` and upload it after every new key. That works for a handful of invited users, not for self-serve sales. Options: manual fulfilment (low volume only; Paddle expects uninterrupted fulfilment), Gumroad's built-in licence keys (`/v2/licenses/verify`), or a payment webhook + your own signed offline licence file (Paddle Billing's fulfilment is webhook-based; integration docs from multiple licensing vendors state built-in licence-key generation was a Classic feature not offered in Billing — confirm during onboarding). Any online licence check changes Sembery's "local, no telemetry" story, so a signed offline licence file plus minimal data is the least invasive design.
5. **The public source licence conflicts with selling the app.** `apps/sembery/` is currently published under `MIT OR Apache-2.0`, which legally lets anyone build, redistribute, or sell the code. Invite-gating binaries does not limit that. Future versions need a deliberate licence decision (proprietary EULA or source-available/commercial terms); already-published MIT/Apache versions cannot be revoked. This also affects free signing: SignPath Foundation requires an OSI licence without commercial dual licensing, so a proprietary paid app is **not eligible** for SignPath; Certum's €49 Open Source tier explicitly excludes commercial software.
6. **Cheapest entity path is strong.** **PT Perorangan** costs **Rp50,000** in PNBP, needs no notary, and (under PP 20/2026, effective 2026-04-22) is still eligible for **PPh Final 0.5%** on turnover up to Rp4.8B/year with no time limit. Individuals get the first **Rp500M** of turnover exempt from PPh Final; PT Perorangan does not get that exemption. New CV/PT registrations are no longer eligible for 0.5% final. PT Perorangan also unlocks Xendit, a company-name OV certificate, and a Microsoft Store company account. Forming the entity **before** buying a certificate and before filing a trademark as UMK avoids paying twice (identity change, assignment costs, general trademark rate).
7. **Trademark and copyright are cheap right now; patents are not the priority.** DJKI trademark filing from 2026-08-01 is **Rp500,000/class for UMK** (requires proof such as risk-based NIB or PT Perorangan certificate) vs Rp2.8M/class general. Copyright recordal at DJKI is **Rp0** since 2026-11-30 (Permenkum 26/2026) for computer programs. US copyright registration is $45/$65 now and rises to $55/$85 on 2027-01-05 — if registering, do it before that date. Indonesian patent law excludes computer programs except computer-implemented inventions with technical character (UU 65/2024), and software statistical methods face high abstract-idea risk in the US; do not budget for a patent now, but a freedom-to-operate search is unfunded/unverified.
8. **Legal exposure is mostly about expression, branding, comparisons, and repo hygiene — not the PLS-SEM math.** Copyright protects code/UI/assets, not ideas, methods, or statistics (UU 28/2014 Art 41; US 17 USC 102(b)). Independent implementation from published literature is defensible; copying SmartPLS UI text/icons/layout, using "SmartPLS" in the product name, or marketing Sembery as a "1:1 SmartPLS 4 reimplementation / clone / replica" creates avoidable trademark, comparative-advertising (EU Directive 2006/114/EC Art 4(g) specifically targets "imitation or replica" claims) and unfair-competition risk. The public repo currently contains contradictory evidence that a lawyer must review before paid launch: `PRODUCT.md` says "1:1 SmartPLS 4 reimplementation", `FEATURE_PARITY.md` cites SmartPLS-like internal UI identifiers, `foundation/research/craft-anything/smartpls.cany/` records opening the SmartPLS installer with `"clean_room": false`, and the example dataset file is named `corporate_reputation_smartpls.csv` (provenance/licence unverified). See `04-legal-protection.md`.
9. **PDP/consumer obligations become real when you sell direct.** The app itself is local-only with no telemetry, which keeps scope small, but payment buyers' emails/verification data and website/service client data fall under UU 27/2022 (PDP) and its implementing regulation PP 33/2026 (effective 2027-01-16; 3x24-hour response/breach deadlines; fines up to 2% of annual revenue). EULA/ToS/privacy should be bilingual and cannot rely on unfair standard clauses under UU 8/1999 Art 18. Budget for a licensed Indonesian lawyer.

## Recommended sequence

### Now (pre-revenue, while invite-gated — do first)

1. **Decide the Phase 2 licence strategy** (public source MIT/Apache vs proprietary/source-available future versions). This gates signing (SignPath), pricing, and EULA. Record the decision (ADR) before spending on a certificate.
2. **Repo legal hygiene** (docs/code changes by owner/other builder session; nothing here changes code):
   - move/scrub internal SmartPLS study material and raw parity research from the public repo, or replace with an independent functional specification;
   - remove "1:1 SmartPLS 4 reimplementation", "clone", "replica" wording; adopt "independent PLS-SEM/CB-SEM desktop app" plus a non-affiliation disclaimer;
   - verify provenance/licence of `corporate_reputation_smartpls.csv` and the "corporate reputation" example; rename/remove if not clearly licensed, or replace with a synthetic dataset;
   - keep an asset/provenance ledger (crates, sounds CC0, fonts, icons, docs).
3. **Get trademark clearance and file "Sembery" early** in Indonesia (Class 9; Class 42 if advised). You can file as an individual UMK with a risk-based NIB at Rp500k/class, or form PT Perorangan first and file in its name. First-to-file means waiting is a real risk.
4. **Record copyright at DJKI (free)** for the code/source snapshot under the chosen holder; if US customers are planned, register with the US Copyright Office before 2027-01-05 to pay $45/$65 instead of $55/$85 (Single Application applies only if one author = sole claimant and not a work for hire).
5. **Open an individual NPWP/NIK-activated tax account if not already active**; start simple bookkeeping now. No entity needed yet if you are not charging for the app.
6. **Fix the website for payments readiness**: real product page with pricing, features, refund policy, privacy policy, contact/support, HTTPS. Paddle requires its exact merchant-of-record disclosure sentence in T&Cs; Midtrans and Mayar require a live website/social page showing product and price for merchant verification.
7. **Apply for a paid email/domain if the website is still on `github.io`** — payment providers and CA identity checks take a website/domain more seriously (optional but practical).
8. **Do not buy a certificate yet if PT Perorangan is likely within 1–3 months.** The certificate subject is the publisher users see; changing from personal name (IV) to company name (OV) resets publisher reputation and wastes the first fee.

### Before paid launch (revenue expected)

1. **Form PT Perorangan** (Rp50k PNBP, no notary; NPWP badan + NIB via OSS; deposit proof per portal; annual financial report obligation). Decide whether to record IP in the company name (lawyer/accountant).
2. **Trademark/UHK status**: ensure NIB/PT Perorangan certificate is on file for UMK rate; complete DJKI filing in the entity's name or record assignment (Rp1.1M official fee) if already filed personally.
3. **Code signing**: buy SSL.com OV (company name) **or** IV (personal name if not incorporating) + eSigner Tier 1 annual; complete validation and eSigner TOTP enrollment. Certum cloud is the cheaper alternative if you accept community CI automation. Then update the release workflow from the PFX hook to eSigner/Certum cloud signing (see `01-code-signing-and-store.md` for exact steps) and verify signatures/timestamps on a dry run.
4. **Payments**: open **Midtrans** (individual or PT Perorangan) for local QRIS/VA/e-wallet, and one MoR (**Paddle** preferred for professional software checkout and tax handling; **Creem** cheaper headline rate; **Gumroad** if you want built-in licence keys now). Confirm digital-goods fee rates with Midtrans. Add the required payment/T&C/refund/privacy pages.
5. **Licensing flow**: choose manual keyring issuance (very low volume), Gumroad licence keys, or webhook → signed offline licence. Keep the existing invite-gate fallback and plan the data/privacy wording.
6. **Legal documents**: licensed Indonesian lawyer drafts/reviews **EULA, Terms of Sale, Privacy Policy, Refund Policy, DPA/consent wording for service clients** (bilingual ID/EN); check UU 8/1999 Art 18 and UU PDP/PP 33/2026; prepare IP assignment/contractor terms for any contributors (including the friend if they ever touch code/design/docs).
7. **Accounting/tax**: engage a small-business accountant for PPh Final 0.5% set-up (if PT Perorangan, no Rp500M exemption; if individual, first Rp500M exempt), SPT Tahunan, monthly setor, and W-8BEN treaty claim for Microsoft Store US sales if applicable; confirm treatment of Paddle/Gumroad/Creem payouts (foreign-sourced turnover).
8. **If pursuing Microsoft Store**: build an MSIX without the invite gate and with Store-managed updates (disable in-app updater for Store build), add privacy policy URL, age rating, Store listing; decide Microsoft commerce (15% fee) vs own commerce (0%, still certified; policy 10.8/10.8.2). Do not submit the current gated installer: it is an interactive downloader, not a signed standalone offline installer.
9. **Optional**: apply to SignPath Foundation **only if** the project remains fully OSS with no commercial dual licensing; publisher will be "SignPath Foundation" and every release needs manual approval.

### After first revenue / scaling

1. **International trademarks** via WIPO Madrid (requires Indonesian base mark): for US + EU one class black-and-white: 653 + 460 + 789 = **1,902 CHF (~Rp40.3M)** plus DJKI admin Rp750,000 and agent fees (see `COST-TABLE.md`). Only if US/EU sales justify it; direct EUIPO/USPTO are alternatives.
2. **Consider upgrading certificate** to OV under a PT if you started with IV as an individual, or renew/reissue annually (the CA issues new certs ~459 days). Keep the same publisher identity; do not switch CAs/identities casually.
3. **US copyright registration** if not already done (statutory damages/attorney's fees require timely registration under 17 USC §412); **US trademark** via counsel if US revenue is material.
4. **Formalize company/IP**: if outgrowing UMK limits or taking investment, convert PT Perorangan to PT biasa (notary; new PPh regime — no 0.5% final for new PT), record IP assignments.
5. **Only then consider**: freedom-to-operate patent search, EU VAT/OSS registrations (usually unnecessary while MoR handles tax), custom licence server/device activation, paid analytics/email tooling.
6. **Never**: file a software patent for Sembery's own PLS/CB-SEM algorithms without a patent attorney's sign-off; use another company's Azure Artifact Signing identity (e.g. ArtCraft's Learning Machines Inc) to sign Sembery unless Sembery is genuinely published by that legal entity.

## Estimated budget summary

Official/listed prices converted at roughly USD 1 = Rp18,400, EUR 1 = Rp19,750, CHF 1 = Rp21,200 (reference rates around 2026-12-17). Excludes VAT/PPN, bank/FX fees, and professional fees unless stated; details and links in [`COST-TABLE.md`](COST-TABLE.md).

| Item | When | Official / listed | Approx. IDR |
| --- | --- | --- | --- |
| PT Perorangan (PNBP, self-filed) | Before launch | Rp50,000 | Rp50,000 |
| NPWP badan + NIB | Before launch | Free | Rp0 |
| DJKI trademark, 1 class UMK | Now / before launch | Rp500,000 | Rp500,000 |
| DJKI copyright recordal (computer program) | Now | Rp0 | Rp0 |
| US copyright registration (single author/claimant) | By 2027-01-04 | $45 now → $55 from 2027-01-05 | ~Rp0.83M → Rp1.01M |
| SSL.com IV or OV certificate + eSigner Tier 1 annual | Before public paid download | $129 + $180 = $309/yr | ~Rp5.7M/yr |
| Certum Standard cloud (alternative) | Before launch | €209/yr | ~Rp4.1M/yr |
| Microsoft Store developer account | Later / optional | Free (individual & company) | Rp0 |
| Microsoft Store commerce fee | Per sale | 15% (or 0% with own commerce; still certified) | — |
| EULA/ToS/privacy legal drafting (estimate, unverified) | Before launch | Market quote | ~Rp5–15M one-off |
| Accountant/bookkeeping (estimate, unverified) | From first revenue | Market quote | ~Rp1–3M/yr |
| WIPO Madrid US+EU, 1 class B&W + DJKI admin | After revenue | 1,902 CHF + Rp750,000 + agent | ~Rp41M + agent |
| EV certificate (not recommended) | — | $349–$1,272 + storage | ~Rp6.4–23.4M/yr |
| Azure Artifact Signing ($9.99/mo) | Not eligible | $119.88/yr | ~Rp2.2M/yr (if eligible; not for Indonesia) |

**Minimum viable paid launch** (official fees + one CA certificate, excluding professional fees, agent fees and payment processing) is roughly **Rp6.2–7.0M** (~US$340–380): PT Perorangan Rp50k + UMK trademark 1 class Rp500k + copyright Rp0 + SSL.com IV/OV + eSigner Rp5.7M (or Certum €209 = Rp4.1M). Legal drafting and accountant fees are the largest real-world unknowns.

## Floating decisions and triggers

| Decision | Recommended default | Change when |
| --- | --- | --- |
| Licence of future versions | Keep repo public now; decide proprietary EULA or source-available before paid launch | If you apply to SignPath or want OSS marketing, stay pure OSS (cannot sell proprietary builds under that scheme) |
| Publisher identity | PT Perorangan name (OV) if entity will exist before launch; otherwise individual name (IV) | If entity is >3 months away, buy IV now and accept a later reputation reset |
| Local gateway | Midtrans individual/PT; Mayar links only for early experiments | Xendit only after PT Perorangan and only if volume makes Rp4k/attempt processing fee worthwhile |
| International MoR | Paddle (or Creem for lower rate; Gumroad if native licence keys matter more than fees) | If buyer base is price-sensitive students paying in IDR, local gateway first |
| Store | Later, MSIX-only | If you need broad consumer distribution and can maintain an MSIX build without the gate |
| Entity | PT Perorangan | If >UMK limits, investors, or multiple shareholders → PT biasa via notary |
| Trademark | File in Indonesia now (UMK rate) | Madrid US/EU after international revenue |

## Unverified / needs confirmation with professionals

- Legal interpretation of the public repo's SmartPLS references, `clean_room: false` journal entry, dataset provenance, and enforceability of the licence change (licensed Indonesian IP lawyer).
- Exact tax treatment of MoR payouts, VAT/PPN on digital sales, and W-8BEN treaty rate on Microsoft Store US sales (licensed accountant/tax consultant).
- Whether Midtrans applies its "gaming & digital product" fee schedule to Sembery, exact digital rates, and settlement/withdrawal terms (confirm in merchant dashboard/contract).
- Paddle payout currency/idr conversion details and onboarding outcome for an Indonesian individual/PT Perorangan (confirm at signup).
- PT Perorangan deposit-proof deadline discrepancy: PP 8/2021 is cited as 60 days by secondary sources, while one regional AHU page says up to 6 months; confirm in the AHU portal.
- Xendit's Rp4,000 processing fee, USD 50 monthly minimum, and digital-goods e-wallet rates (published pricing page shows processing fee; several channel figures and minimum come from secondary reports — confirm in the merchant agreement).
- CA identity-validation outcome for an Indonesian individual/company and whether SSL.com IV/OV is accepted for Indonesia without extra documents (confirm during order; no country restriction found in SSL.com's public pages).
- Microsoft Store company-account verification for a PT Perorangan (new onboarding flow; confirm accepted documents).
- No freedom-to-operate patent search has been done. A quick public search found no obvious SmartPLS patent, but that is not a clearance opinion.
