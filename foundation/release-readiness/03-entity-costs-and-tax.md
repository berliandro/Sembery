# 3. Entity, tax, IP fees and cheaper alternatives

Checked 2026-12-18. Informational research, not legal/tax advice; confirm with an Indonesian accountant/tax consultant and licensed lawyer. Official fees are separated from market estimates; estimates are labelled **[estimate, unverified]**.

## 3.1 Entity options

| Option | Legal form / liability | Setup (official + realistic) | Tax (from 2026) | Fit for Sembery |
| --- | --- | --- | --- | --- |
| **Individual (no entity)** | Sole proprietor; unlimited personal liability; contracts in your name | NPWP: free (NIK-activated); optional NIB via OSS: free | PPh Final **0.5%** on turnover ≤ Rp4.8B/yr, **first Rp500M turnover exempt**, no time limit (PP 20/2026). Non-PKP below Rp4.8B → no PPN. | Works now for invite beta, Midtrans/Mayar individual, MoR individual onboarding, IV code-signing cert, UMK trademark with NIB/recommendation. Weak: personal liability, personal name on certificate/Store individual account, Xendit unavailable. |
| **PT Perorangan** (Perseroan Perorangan, micro/small) | Separate legal entity, limited liability; one WNI founder/shareholder/director; no notary | **Rp50,000 PNBP** (PP 30/2026; AHU portal) + NPWP badan free + NIB via OSS free; optional virtual office/address **[estimate, unverified: Rp1–3M/yr if needed]**; self-filed online in real time. No notary. | PPh Final **0.5%** on turnover ≤ Rp4.8B/yr, **no time limit**, **no Rp500M exemption** (only individuals). Non-PKP below Rp4.8B. New regular PT/CV no longer get 0.5% after 2026-04-22. | **Recommended before paid launch.** Unlocks Xendit, company-name OV certificate, Store Company account, limited liability; UMK trademark rate with certificate. Obligations: deposit proof upload (deadline discrepancy: 60 days per PP 8/2021 cited by multiple sources; one regional AHU page says up to 6 months — verify in AHU portal); annual financial statement to AHU (secondary source says within 6 months of fiscal year end; verify); must stay within UMK criteria (capital ≤ Rp5B; micro ≤ Rp1B, small >Rp1B–Rp5B per PP 7/2021). |
| **CV** (Persekutuan Komanditer) | Partnership, not a separate legal person (unlimited liability for partners); notary deed | Notary + AHU registration; **[estimate, unverified: Rp2–5M+]**. | New CV registered after 2026-04-22: **no PPh Final 0.5%** → general corporate regime. | Not recommended; more cost than PT Perorangan and worse tax/liability. |
| **PT biasa** (Perseroan Terbatas) | Separate legal entity; notary deed; shareholders/directors | Notary + PNBP voucher (AHU FAQ: Rp300k capital <Rp25M; Rp600k Rp25–1,000M; Rp1.1M >Rp1B) + possibly virtual office → **[estimate, unverified: Rp3–10M+]** and minimum paid-up capital rules under UU 40/2007. | New PT: **no 0.5% final** after 2026-04-22 → general PPh Badan (with small-turnover relief rules; ask accountant). | Later: only if >UMK limits, investors, or multiple shareholders. Converting PT Perorangan → PT requires notarial deed and new tax regime. |

**Practical sequence:** stay individual during invite beta → form PT Perorangan when you decide to sell officially and are within ~1 month of launch → buy OV certificate in the PT name → open Xendit (optional) / Store Company account / business bank account in PT name → hold IP and contracts in the PT (or assign from Patrick; see `04-legal-protection.md`).

**PT Perorangan founding steps (official flow):**
1. Prepare KTP, NPWP (NIK), email, phone, business name, address, KBLI (note: KBLI 2025 used in OSS/AHU from mid-2026 per secondary source; check current code list), beneficial owner data.
2. At `ahu.go.id` (SABH / `ptp.ahu.go.id`): buy PNBP voucher **Rp50,000** (simpatdu/SIMPADHU, bank persepsi), fill electronic **Pernyataan Pendirian** (single founder, WNI, ≥17, legally capable, modal usaha ≤ Rp5B), print statement and electronic registration certificate.
3. Set aside/deposit capital (at least 25% of authorized capital per secondary sources; choose an authorized capital appropriate to the business) and upload proof per portal deadline; do not treat paper capital as trivial.
4. Register NPWP badan (16-digit) and NIB at `oss.go.id`; for low-risk KBLI (software / IT services), NIB may be sufficient; check risk level and any standard certificate requirements (PP 28/2025 framework; per secondary sources).
5. Open a bank account in PT Perorangan name; use it for Midtrans/Mayar/Xendit/Store payouts.

## 3.2 Tax summary (what matters for an app business)

- **PPh Final 0.5% (UMKM):** PP 20/2026 (signed/effective 2026-04-22, amending PP 55/2022) keeps 0.5% final for turnover ≤ Rp4.8B/year but limits it to **individuals, PT Perorangan, and cooperatives**; individuals/PT Perorangan have no time limit; individual first Rp500M exempt; turnover aggregation includes spouse/family and foreign-source income; CV/firma/regular PT newly registered are excluded. Monthly payment via setor sendiri in Coretax (KAP-KJS 411128-420 per DJP materials); report turnover details in annual SPT.
- **PPN (VAT):** statutory 12% since 2025-01-01; effective **11%** for non-luxury goods/services using DPP nilai lain 11/12 (PMK 131/2024, still in force in 2026); PKP registration mandatory above **Rp4.8B** annual turnover; below that, non-PKP and no output PPN unless you opt in voluntarily. Exports of goods and certain services are 0% — ask the accountant whether MoR sales qualify as export of digital services or whether the foreign MoR is the supplier to the Indonesian customer.
- **Foreign MoR income:** payouts from Paddle/Creem/Gumroad/Polar are business turnover (PPh Final 0.5% for individual/PT Perorangan; gross, not net of platform fees — the 0.5% applies to gross turnover while platform fees are effectively a cost you cannot deduct under the final regime). **Ask accountant** how to document gross vs net payment (Paddle invoice likely shows gross sale minus fee).
- **Monthly/annual obligations:** individual: SPT Tahunan 1770; PT Perorangan: SPT Tahunan 1771 (corporate) + PPh Final monthly; monthly PPh 23/26 withholding only if applicable (likely not at start); VAT only if PKP. Late-filing fines exist (e.g., corporate annual SPT Rp1M per UU KUP per secondary source; verify).
- **US withholding (Microsoft Store):** W-8BEN/W-8BEN-E tax profile; US-source sales default 30% withholding unless treaty benefits claimed; Indonesia–US treaty in force (DJP: royalties max 10%, business profits exempt absent PE) — classification of Store proceeds and treaty claim mechanics need a tax adviser.
- **Record keeping:** keep provider payout statements, invoices, receipts, bank statements, and a simple revenue ledger by channel; Indonesian tax requires Indonesian-language/IDR records (accountant will guide).

## 3.3 Copyright (cheap, do now)

| Item | Official details | Cost | Notes |
| --- | --- | --- | --- |
| **ID copyright recordal (DJKI)** | UU 28/2014 Art 40(1)(s) protects computer programs; Art 41 excludes ideas/methods/systems; protection 50 years from first publication (Art 59(1)(e)); recordal is not a precondition (Art 64(2)) but is prima facie evidence (Art 69(4)). Apply at `hakcipta.dgip.go.id`. | **Rp0** from 2026-11-30 (Permenkum 26/2026; DGIP fee page shows Rp0 for all creations incl. computer programs). Other services: transfer recordal Rp200,000; license recordal Rp200,000; name/address change Rp150,000; extract/copy Rp150,000. | Free, so do it. Record the version/code snapshot; include source files/hash manifest and a short description; avoid uploading secrets/private keys or unnecessary third-party materials. Decide holder (Patrick personally vs PT Perorangan) — if company holds it, use an assignment and record transfer (Rp200k). |
| **US copyright registration (optional)** | Foreign works are protected by Berne/US law; registration needed for statutory damages/attorney's fees, and §412 requires registration before infringement or within 3 months of first publication. Foreign works don't need registration just to sue (US Copyright Office Compendium). | Current: **$45** Single Application (one author, same claimant, one work, not for hire) or **$65** Standard electronic; **from 2027-01-05: $55 / $85**; paper $125 → $185. Postage/FX/bank extra. | If registering, do it before **2027-01-05** to save $10–20. Single Application fits if Patrick alone authored and owns it and it's not a work for hire. |
| **EU/other** | No registration required (Berne). Keep authorship/provenance evidence. | Free | Moral rights in Indonesia are inalienable (UU 28/2014); assignment of economic rights should be written. |

## 3.4 Trademark (protect the name early)

- **Law:** UU 20/2016 on Marks and Geographical Indications (amended by UU 6/2023): first-to-file; registered mark gives exclusive rights (Art 3); protection 10 years from filing date and renewable (Art 35 per secondary source); infringement claims Art 83; criminal Art 100; well-known marks can be refused registration for similar goods (Art 21) and their owners may sue (Art 83(3), per legal commentary) even if not registered locally — relevant because SmartPLS is a well-known brand (500,000+ users claim on smartpls.com) and its Indonesian registration status was not checked in this session.
- **Official fees (DJKI, PP 30/2026, effective 2026-08-01):**

| Service | UMK rate | General rate |
| --- | --- | --- |
| Trademark application, per class | **Rp500,000** | **Rp2,800,000** |
| Renewal within 6 months before/at expiry, per class | Rp1,000,000 | Rp3,500,000 |
| Late renewal (≤6 months after expiry), per class | Rp2,000,000 | Rp7,000,000 |
| Opposition to another's application | Rp1,500,000 | — |
| Appeal | Rp4,500,000 | — |
| Record name/address change | Rp450,000 | — |
| Record assignment | Rp1,100,000 | — |
| Record licence agreement | Rp1,400,000 | — |
| Madrid international application admin fee from Indonesia | Rp750,000 per application | — |

- **UMK proof (Permenkum 5/2026 per DGIP news 2026-07-16):** one of Surat Rekomendasi UMK, risk-based NIB, PT Perorangan certificate, or cooperative establishment approval. An individual with a risk-based NIB or a PT Perorangan can therefore qualify for the Rp500k/class rate.
- **Classes:** likely **Class 9** (downloadable computer software) now; **Class 42** (software design/development/SaaS services) if advised. Confirm identification of goods/services with counsel (free-form text can trigger extra USPTO fees in the US, not DJKI).
- **Process/timeline:** online filing → formal examination → publication in Berita Resmi Merek for 2 months (Art 14, secondary sources) → substantive examination → certificate; typically many months; use a trademark agent/lawyer for clearance search + filing if possible. **Clearance search first** in DJKI PDKI, WIPO Global Brand Database, EUIPO/TMview, USPTO; budget agent/consultant **[estimate, unverified: Rp1–5M per application]**.
- **International (only after revenue):** Madrid Protocol via DJKI (Indonesia is a member): WIPO fees in CHF: basic **653** (B&W) / **903** (color) + **EU designation 789** first class + 48 second + 144 each additional + **US designation 460 per class** (from 2026-04-12 per WIPO Information Notice 21/2026) + DJKI admin Rp750,000 + local counsel if refusals. Example US+EU, 1 class B&W: **653 + 460 + 789 = 1,902 CHF** ≈ Rp40.3M + Rp750k + agent. Direct options: **EUIPO** online €850 first class + €50 second + €150 each further (all 27 EU states) + EU representative fees; **USPTO** $350/class base electronic plus US attorney and post-registration maintenance ($325/class at 5 years and 10 years per fee schedule).
- **Watch:** file "Sembery" (word and/or logo) before public paid launch; do not file anything containing "SmartPLS".

## 3.5 Patents: do not budget for filing now

- **Indonesia:** UU 13/2016 as amended by **UU 65/2024** (effective 2024-10-28): Art 4 excludes computer programs except **computer-implemented inventions**; methods of mental activity, games, business, presentation of information, and theories/methods of science and mathematics are excluded unless they have technical character/effect. The elucidation's examples of CII are technical control (GPS navigation, vehicle following distance, remote appliance control) — a statistical estimation GUI is unlikely to qualify. Filing costs + agent fees + multi-year examination are not justified now.
- **US:** software can be claimed, but USPTO's Alice/Mayo subject-matter eligibility analysis treats mathematical concepts, mental processes and methods of organizing human activity as abstract ideas unless integrated into a practical application with an inventive concept (MPEP 2106; USPTO 2024 AI guidance; Ex Parte Desjardins update Dec 2025). Statistical PLS/CB-SEM features face high rejection risk; a US utility patent costs roughly **[estimate, unverified: $10k–25k+ per family]**.
- **EU:** EPO Art 52(2)(c)/(3) EPC excludes programs for computers as such; a computer program needs a **further technical effect** beyond normal hardware operation (EPO Guidelines 2026 G-II 3.6: control of technical process, internal computer functioning/interfaces). Statistical/analytical functionality is unlikely to qualify on its own; costs roughly **[estimate, unverified: €5k–15k+]**.
- **Third-party risk:** a quick public web search found no obvious SmartPLS patent, but **no freedom-to-operate search was done**. If revenue/US sales grow, commission a patent attorney FTO search for the specific PLS-SEM/CB-SEM methods and UI workflows. Low priority now.

## 3.6 Legal documents, accountant, other costs

| Item | What is needed | Cost |
| --- | --- | --- |
| **EULA** (software licence) | Clickwrap acceptance at install/first run; licence grant scope (personal/commercial use, seats/devices), restrictions (reverse engineering/decompilation allowed only to the extent mandatory law permits — watch Indonesian/EU mandatory rights), updates, IP ownership, third-party OSS notices, warranty disclaimer (subject to consumer law), limitation of liability (cannot exclude consumer rights under UU 8/1999), termination, governing law/dispute forum (Indonesia, e.g., court in your domicile; arbitration optional), language (Bahasa Indonesia + English; Indonesian version prevails for Indonesian consumers). | Licensed Indonesian lawyer **[estimate, unverified: Rp5–15M for EULA+ToS+privacy bundle; lower template+review Rp2–5M]**; market quotes vary widely. |
| **Terms of Sale / Refund Policy** | Price, taxes, payment provider/MoR disclosure (Paddle wording if used), delivery/activation, refund window and process, chargebacks, support contact, consumer rights. | Included above; also required by Midtrans/Paddle/Gumroad. |
| **Privacy Policy + PDP compliance** | App is local-only/no telemetry → state that clearly; website/payments collect buyer name/email/order; service business collects survey data. UU 27/2022 + PP 33/2026 (effective 2027-01-16): lawful basis, notice, data-subject rights (respond 3×24h), breach notification (3×24h), DPO if criteria met, DPIA for high-risk processing, cross-border transfer safeguards (MoR/cloud outside Indonesia), retention. Fines up to 2% of annual revenue (administrative). | Lawyer/PDP consultant **[estimate, unverified: Rp2–8M for policy drafting/review]**; DPO/DPIA only if criteria apply. |
| **Service-side documents (operations)** | Client intake consent, DPA/data-processing notice, retention/deletion policy, encryption key handling (already age-based), no client data in public repo. | Lawyer review; operations docs already partly in place. |
| **Accountant / bookkeeping** | Monthly PPh final setor, annual SPT, revenue ledger, invoice/receipt templates, PKP monitoring. | **[estimate, unverified: Rp1–3M/yr for small individual/PT Perorangan; tax consultant ad hoc Rp0.5–1.5M]** |
| **Bank/company admin** | PT Perorangan bank account (often free/min balance), optional virtual office, email/domain. | Varies; domain ~Rp150–300k/yr; business email ~Rp0–1M/yr. |
| **Code-signing certificate** | See [`01-code-signing-and-store.md`](01-code-signing-and-store.md). | SSL.com IV/OV + eSigner $309/yr (~Rp5.7M); Certum cloud €209/yr (~Rp4.1M). |
| **Microsoft Store** | Developer account free; 15% Microsoft commerce fee or 0% own commerce; payout threshold $50. | Rp0 upfront. |

## 3.7 Cheaper orderings that matter

1. **Form PT Perorangan (Rp50k) before buying the certificate and filing the trademark.** Saves an identity reset on the cert; qualifies for UMK trademark rate (Rp500k vs Rp2.8M per class, saves Rp2.3M per class); company name on OV; Xendit/Store eligibility; limited liability. Only caveat: PT Perorangan loses the individual Rp500M PPh exemption — if first-year turnover is expected under Rp500M, staying individual until turnover approaches Rp500M saves 0.5% tax; weigh against liability and payment/Store needs (roughly Rp2.5M tax at Rp500M turnover vs cost/benefits of entity).
2. **Do not form CV or regular PT now.** CV is not a separate legal entity and loses 0.5% final for new registrations; regular PT costs notary/virtual office and loses 0.5% final. PT Perorangan is the sweet spot.
3. **Copyright recordal is free (Rp0)**; do it. US copyright registration before 2027-01-05 saves $10–20 (minor but easy if you want US statutory-damages leverage).
4. **Trademark:** use UMK rate; file 1 class (9) first, add class 42 only if advised; do a clearance search before filing rather than paying for a refused application. Defer Madrid ($40M+) until international revenue justifies it.
5. **Code signing:** skip EV, DigiCert, Sectigo, GlobalSign; choose SSL.com IV/OV + eSigner (best official CI) or Certum cloud (cheapest); skip SignPath unless staying purely OSS (free but publisher = SignPath Foundation and no proprietary builds).
6. **Payments:** avoid paying for Stripe/Managed Payments workarounds; avoid Lemon Squeezy; start Midtrans individual/PT for local, Paddle or Creem for international; use Gumroad only if built-in licence keys are worth the extra ~8% vs Paddle/Creem. Avoid incorporating abroad just for Stripe Managed Payments (Stripe Atlas + US compliance costs, not recommended for a solo Indonesian app at this stage).
7. **Do not pay for a patent** or a US/EU FTO search until revenue or a concrete threat; the PLS-SEM methods are published academic methods and software-as-such exclusions apply.
8. **Legal spend order:** (a) clean-room/repo audit + trademark clearance now (one lawyer session + optional filing help); (b) EULA/ToS/privacy bundle before paid launch; (c) IP assignment/contractor terms when anyone else contributes; (d) international enforcement/trademarks after revenue.
9. **Do not register a foreign company or use a family/friend's entity** to access Azure Artifact Signing, Stripe, or lower fees unless there is a genuine business relationship and tax advice — misrepresenting the seller/publisher creates contract and tax risk.

## 3.8 Open questions

- Accountant: expected first-year turnover vs Rp500M exemption — individual vs PT Perorangan trade-off; exact PPh/PPh 23/26/PPN treatment of MoR payouts; e-Faktur/PKP timing; documentation of gross vs net platform fees.
- Lawyer: PT Perorangan deposit deadline and annual report obligations (portal discrepancy); IP ownership between Patrick and PT Perorangan; moral rights and assignment wording; UMK trademark evidence accepted by DJKI for an individual with NIB vs PT certificate.
- CA/Store: whether PT Perorangan is accepted for OV validation and Microsoft Store Company account.
- Xendit/Mayar/Midtrans: exact digital-goods rates and withdrawal terms in the contract.
