# Release-readiness checklist

Check boxes in this file or copy into your task tracker. "Owner" is Patrick unless delegated. No item here authorises changing code/config; code changes belong to a future implementation pass (possibly the other builder session).

## Phase A — Now (pre-revenue, invite beta)

### A1. Decisions and repo hygiene (docs-only to start)
- [ ] Decide **licence strategy for future versions** (stay MIT/Apache vs proprietary EULA vs source-available). Record as an ADR in `foundation/adr/` before buying certificate/legal work.
- [ ] Decide **publisher identity** for the long run: personal name vs PT Perorangan company name. (Drives certificate type, Store account type, trademark holder.)
- [ ] Remove or rewrite "1:1 SmartPLS 4 reimplementation", "clean-room SmartPLS 4 reimplementation", "clone/replica" wording in product docs/README/website/Store copy (docs-only edits; do not touch code). Adopt "independent PLS-SEM/CB-SEM app" + non-affiliation disclaimer.
- [ ] Move `foundation/research/craft-anything/smartpls.cany/` to a private legal-hold folder outside the public repo (preserve, do not destroy) after lawyer review; remove vendor-installer journal and `clean_room: false` evidence from public view.
- [ ] Review `FEATURE_PARITY.md`/`MICRO_PARITY.md` for vendor-like internal identifiers; move raw parity research private or rewrite as independent functional specs with public-literature citations.
- [ ] Verify provenance/licence of `apps/sembery/examples/corporate_reputation/data/corporate_reputation_smartpls.csv`; replace with synthetic dataset and rename, or document permission.
- [ ] Build an asset ledger: crates + licences, Kenney sounds (CC0), fonts, icons, example data. (Future build task for `cargo license` audit; record results in docs.)
- [ ] If any friend/contributor has touched or will touch code/design/docs, prepare a short IP assignment/licence + confidentiality/clean-room acknowledgement before further contributions.
- [ ] Optional: move client-data workspace (`data/`, operations notes) to a private repo before public paid launch; keep public app repo free of client metadata.

### A2. Free/cheap legal registrations
- [ ] Run trademark clearance searches for "Sembery" (DJKI PDKI; WIPO Global Brand Database; TMview; USPTO) and document results.
- [ ] Get a trademark agent/lawyer quote for filing Class 9 (and 42 if advised); confirm UMK rate evidence (risk-based NIB or PT Perorangan certificate or UMK recommendation letter).
- [ ] File "Sembery" trademark at DJKI (UMK Rp500,000/class) once holder decision made (individual with NIB now, or PT Perorangan soon).
- [ ] Record copyright (computer program) at DJKI `hakcipta.dgip.go.id` — **Rp0** since 2026-11-30; choose holder (Patrick vs PT) and prepare code snapshot/hash/description without secrets.
- [ ] If US statutory-damages leverage wanted, register with US Copyright Office **before 2027-01-05** ($45 Single / $65 Standard; rises to $55/$85). Use Single Application only if sole author = sole claimant, not work for hire.
- [ ] Confirm individual NPWP/NIK tax account is active; start a simple revenue/expense ledger.

### A3. Website/payment readiness (content only; may need other session/owner edits)
- [ ] Product page on HTTPS with clear description, features, limitations, Windows requirements, **price**, refund policy, privacy policy, support contact.
- [ ] Business email/domain for the product (professional; CA/Store/payment reviewers expect it). Ensure site copy avoids SmartPLS clone/1:1 claims and includes non-affiliation disclaimer if SmartPLS is mentioned.
- [ ] Draft short refund policy consistent with UU 8/1999 (no blanket no-refund clause).
- [ ] Draft privacy notice covering website, buyer email/order/licence data, payment providers/MoR, service-client data.

## Phase B — Before paid launch

### B1. Entity and tax
- [ ] Form **PT Perorangan** via AHU (PNBP Rp50,000; no notary): KTP, NPWP, address, KBLI, beneficial owner, Pernyataan Pendirian, certificate.
- [ ] Deposit capital / upload proof per portal deadline (verify whether 60 days or 6 months in portal); choose realistic authorized capital.
- [ ] Register NPWP badan (16 digits) and NIB at OSS; check KBLI risk level/standard certificate; save NIB/certificate for UMK trademark evidence.
- [ ] Open PT Perorangan business bank account; use for payment payouts.
- [ ] Engage accountant: confirm PPh Final 0.5% (no Rp500M exemption for PT Perorangan), monthly setor workflow, PPN threshold, MoR payout records, W-8BEN if Store used.
- [ ] If trademark filed personally, record assignment to PT (DJKI official Rp1,100,000) or keep ownership documented by licence agreement (lawyer/accountant).
- [ ] Decide IP holder (PT vs Patrick) and execute assignment/licence where needed; record copyright transfer if holder differs (Rp200,000 official).

### B2. Code signing
- [ ] Choose route: **SSL.com OV + eSigner Tier 1** (default, ~$309/yr), or Certum Standard cloud (€209/yr), or IV if staying individual, or Store-only later.
- [ ] Buy certificate + cloud signing; complete identity/company validation; enroll eSigner/SimplySign; set up TOTP.
- [ ] Add GitHub secrets in protected `signing` environment: SSL.com (`ES_USERNAME`, `ES_PASSWORD`, `CREDENTIAL_ID`, `ES_TOTP_SECRET`) or Certum (`CERTUM_USERNAME`, `CERTUM_OTP_URI`, var `CERTUM_CERTIFICATE_SHA1`). MFA on GitHub; restrict tag creation.
- [ ] Future code session: replace PFX hook in `.github/workflows/release.yml` with cloud signing; sign `sembery.exe`, `sembery-gui.exe`, `sembery-gate.exe` before zipping/encryption/installer build; sign `setup.exe` after ISCC; SHA-256 + RFC 3161 timestamp.
- [ ] Add signature verification gate to release job (`signtool verify /pa /v` / `Get-AuthenticodeSignature`); fail release if unsigned/untimestamped.
- [ ] Dry-run on a test tag/trial; verify cert subject = intended publisher; check installed binaries + setup exe signatures; record results.
- [ ] Test SmartScreen on a clean Windows machine: confirm verified publisher name shown (expect first-download warning initially).
- [ ] Eventually update `docs/CODE_SIGNING.md` and `docs/RELEASING.md` (existing docs; only when pipeline changes).

### B3. Payments and fulfilment
- [ ] Create **Midtrans** account (PT Perorangan or individual): upload KTP/director, NPWP, deed/certificate, NIB, bank account; confirm digital-goods fee rates in writing; enable QRIS/VA (and cards after NPWP review). Alternatively/early: **Mayar** individual/PT verification with payment links.
- [ ] Create **Paddle** account (domain review; product/pricing/terms/refund/privacy live; add required T&Cs sentence) **or Creem** (3.9% + $0.40) **or Gumroad** (if you want native licence keys and IDR payout). Verify onboarding accepts PT Perorangan/individual and payout method (Paddle: wire/Payoneer, min $100, no IDR balance currency; Gumroad: IDR bank).
- [ ] Set pricing: e.g. local IDR price on Midtrans/Mayar; international USD price ≥$19–$29 (fixed fees make <$10 inefficient). Decide launch discount/student pricing if any.
- [ ] Choose fulfilment:
  - [ ] Option 1 (lowest volume): manual maintainer flow — payment confirmed → `sembery-gate issue` → regenerate/upload `keyring.json` → email key (state delivery time on checkout).
  - [ ] Option 2: Gumroad native licence keys + app verify call.
  - [ ] Option 3: Paddle/Creem webhook → own server issues **Ed25519-signed offline licence file**; app verifies; optional lightweight revocation; privacy policy updated.
- [ ] Test end-to-end purchase/refund/chargeback in sandbox/test mode; confirm licence delivery, refund revocation/disable behaviour, support email.
- [ ] Do not use Lemon Squeezy (closing), Stripe Indonesia for cards/global, or Xendit before entity.

### B4. Legal documents
- [ ] Engage licensed Indonesian IP/tech lawyer: clean-room/repo audit (see `04-legal-protection.md` questions), marketing copy review, EULA + Terms of Sale + Refund Policy + Privacy Policy (bilingual).
- [ ] Check UU 8/1999 Art 18 compliance (no unfair standard clauses); governing law/forum; consumer-law carve-outs in limitation of liability.
- [ ] PDP/PP 33/2026 readiness for 2027-01-16: privacy notice, lawful basis, data-subject request and breach response process (3×24h), retention, cross-border transfer notes for MoR/cloud, DPO/DPIA assessment. Update service-client DPA/consent wording.
- [ ] Approve final non-affiliation disclaimer and comparison wording for website/Store/README.

### B5. (Optional) Microsoft Store
- [ ] Only if general-availability public release planned: build **MSIX** without invite gate and with in-app GitHub updater disabled for Store build; add Store assets/listing; privacy policy URL; age rating.
- [ ] Create free Store **Company** account via `storedeveloper.microsoft.com`; complete business verification (confirm PT Perorangan accepted); bank + W-8 tax profile.
- [ ] Decide Microsoft commerce (15% fee) vs own commerce (0% fee, still certified; policy 10.8/10.8.2 disclosures).
- [ ] Submit MSIX, pass certification; do **not** submit current gated Inno downloader installer (fails offline/silent/stdlib requirements).
- [ ] (Only if staying pure OSS with no commercial dual licensing) consider SignPath Foundation free signing — accept SignPath Foundation as publisher and manual approval each release.

## Phase C — After first revenue

- [ ] Keep certificate identity consistent; renew/reissue annually (~459–460-day certs; multi-year plan reissues yearly). Budget eSigner renewal.
- [ ] Register international trademarks via Madrid only when US/EU/etc. revenue justifies: Indonesian base mark required; WIPO basic 653 CHF B&W + US 460 CHF/class + EU 789+48+144 CHF + DJKI admin Rp750,000 + agent fees. Direct EUIPO/USPTO alternatives.
- [ ] US copyright registration if not done (note statutory-damages timing under 17 U.S.C. §412).
- [ ] US trademark application via US counsel if US sales material ($350/class base + attorney; maintenance at year 5/10).
- [ ] Accountant annual SPT + annual AHU financial report for PT Perorangan; monitor turnover vs Rp4.8B (PKP/PPN threshold and PPh Final cap).
- [ ] Upgrade licence fulfilment if volume hurts: automate webhook → signed licence, licence portal, refunds/revocation; privacy review.
- [ ] Move to paid/owned infrastructure as needed: stable download URL/CDN (not just GitHub Releases), product email, support ticketing (keep client data minimal).
- [ ] Revisit CA route: if Store sales dominate, keep cert for direct channel; if direct channel ends, drop cert/updates accordingly.
- [ ] Consider E&O/cyber/IP insurance quotes; check availability/cost **[unverified]**.

## Phase D — Before significant international expansion or new funding

- [ ] Convert PT Perorangan to PT biasa via notary if UMK limits exceeded or investors/multiple shareholders (new PPh regime; plan with accountant/lawyer).
- [ ] Update IP assignments, trademark ownership records, contributor agreements, licence terms for new entity.
- [ ] Commission freedom-to-operate patent search for PLS-SEM/CB-SEM/UI features in target markets (attorney).
- [ ] Formal clean-room/audit sign-off by Indonesian + US/EU counsel before aggressive comparative marketing in those markets.
- [ ] Reassess custom licence server/device limits vs privacy and source licence strategy.
- [ ] Revisit Azure Artifact Signing eligibility only if corporate structure/location genuinely changes (do not misrepresent an entity to qualify).

## Launch gate (all must be true before charging the public)

- [ ] Licence for future versions decided and recorded; no "1:1 SmartPLS/clone" wording remains in public docs/site.
- [ ] Lawyer sign-off on repo/clean-room findings, marketing copy, EULA/ToS/refund/privacy.
- [ ] "Sembery" trademark filed (or counsel-approved reason to wait); copyright recorded.
- [ ] Entity/tax structure set (PT Perorangan or documented decision to stay individual), business bank + payment accounts live and tested.
- [ ] Signed release verified (setup exe + installed exes, timestamped, publisher name correct) and SmartScreen behavior tested.
- [ ] Purchase → delivery → activation → refund/revocation path tested; support email monitored; website has live pricing, terms, refund, privacy.
- [ ] Cost/price math reviewed (fees, FX, tax) and price set for local and international buyers.
