# 2. Payments, payouts and licence-key implications

Checked 2026-12-18. Prices/fees from provider pages are in the original currency; IDR conversions use ~USD 1 = Rp18,400 and EUR 1 = Rp19,750 (2026-12-17 reference rates). Fees change; confirm in the merchant contract before building.

## 2.1 Recommendation in one table

| Need | Recommended | Why |
| --- | --- | --- |
| Indonesian buyers paying QRIS / VA / e-wallet in IDR | **Midtrans** (individual or PT Perorangan) | Official pricing is simplest local gateway: QRIS 0.7%, VA Rp4,000, cards 2.9% + Rp2,000; individual registration with KTP (+ NPWP for cards); no monthly fee published. Check the "digital product" rate caveat below. |
| Early local sales with zero integration, before a proper checkout exists | **Mayar** payment link/invoice | Individual verification with KTP + selfie + website/social; payment links/invoices. Fees stack: channel fee + platform admin (1.5% Starter for link/invoice; 4% if sold as "digital download"). Use link/invoice, not the digital-download product type, if Mayar accepts that classification for software licences; confirm. |
| International buyers paying cards (USD) | **Paddle** (default) or **Creem** (lower headline rate) | Merchant of record collects/remits buyer sales tax/VAT, handles invoices/chargebacks, accepts Indonesian individuals (Paddle: business verification not required for individuals/sole traders; domain review requires product, pricing, terms, refund, privacy on HTTPS). Paddle 5% + $0.50; Creem 3.9% + $0.40. |
| Simplest licence-key fulfilment out of the box | **Gumroad** | Built-in licence keys + `/v2/licenses/verify` API; IDR bank payout to Indonesia; individuals allowed. Most expensive fees (~13.2% + $0.80 direct card sale). |
| Do not use | **Lemon Squeezy**, **Stripe (Indonesia)**, **Xendit (pre-entity)** | Lemon Squeezy closed new signups 2026-11-16 and stops processing 2027-03-31. Stripe Indonesia is invite-only preview, IDR bank transfer only, no cards or cross-border; Stripe Managed Payments excludes Indonesia. Xendit requires a registered legal entity (individuals not allowed). |

## 2.2 Detailed provider comparison

### Local Indonesia

| Provider | Type | Published fees (2026-12) | Who can register | Payout | Tax handling | Notes / caveats |
| --- | --- | --- | --- | --- | --- | --- |
| **Midtrans** | Payment gateway (not MoR) | QRIS **0.7%**; VA **Rp4,000**/trx; cards **2.9% + Rp2,000**; GoPay **2%**; ShopeePay **2%**; OVO **1.5%**; DANA **1.5%**; Indomaret/Alfamart **Rp5,000**; Akulaku 1.7%, Kredivo 2%. Pricing page: charges exclude VAT except QRIS, GoPay, ShopeePay; "Gaming & digital product companies are subject to different rates" — **confirm your category rate in writing**. Withdrawal tab: Rp5,000 to bank / Rp2,500 to GoPay (help center has conflicted with "no withdrawal fee"; confirm). | **Individual** (KTP; NPWP required for cards and listed in docs for individuals) or business entity (deed, SK Kemenkumham, director KTP, NPWP, NIB). Needs live website/social with product and price. | IDR bank account in the same name (personal for individual; company account for PT/CV). | Not MoR: seller issues receipts/invoices and handles PPN (if PKP; below Rp4.8B generally non-PKP) and PPh. Gateway fees may carry VAT. | Best local acceptance (QRIS, VA, e-wallet); API + hosted Snap checkout; webhooks for fulfilment. |
| **Mayar** | Sales platform + payment links/invoicing + payment channels (not MoR) | **Channel fee:** QRIS 0.7%; VA Rp4,000; e-wallet 1.5% (Jenius 2%); card 2.6% + Rp2,000; minimarket Rp5,000–7,500. **Platform admin fee (Starter, free plan):** Link Pembayaran / Invoicing 1.5%; Digital Download / Subscription 4% (Business plan Rp349k/mo: 1% / 3%; reported on Mayar pricing, confirm). Withdrawal **Rp2,775** flat. Channel/platform fees can optionally be passed to buyer (dashboard setting). | **Individual** (KTP, selfie with ID, NPWP optional, bank book, website/social), PT Perorangan (KTP, NPWP badan, NIB, establishment statement & certificate, bank book), PT/CV/etc. | Bank/e-wallet account. | Not MoR: seller handles PPh/PPN; Mayar collects channel fee + admin fee (VAT on fees). | Fastest low-volume path: payment link/invoice for a software licence + manual key delivery. No website needed for link payments, but verification still asks for business description/website. |
| **Xendit** | Payment gateway (not MoR) | Official pricing page shows processing fee **Rp4,000** per attempt on cards etc. (since 2026-10-01 per pricing page/third-party reports: incl. failed attempts, payouts, refunds); cards 2.9% + Rp2,000 + Rp4,000; VA Rp9,000 + Rp4,000; QRIS 0.7% VAT-incl. + Rp4,000; e-wallet digital rates higher (GoPay 5%, OVO 5.5%, ShopeePay 3.6% reported) + Rp4,000. Reports of **US$50 monthly minimum** for low-volume/dormant accounts from month 2. **Confirm all in contract.** | **No individuals.** Official help (2026-11-17): supports registered legal entities incl. partnership/corporation; suggests registering a legal entity; docs accept Sole Proprietorship/Perseroan Perorangan. Needs NIB, NPWP, deeds, director KTP. | IDR bank account (entity name). | Not MoR: seller handles PPN/PPh. | Not attractive pre-entity; fixed Rp4k fees hurt small licences. Revisit only at volume. |
| **Stripe Indonesia** | Processor | N/A — not publicly self-serve. | **Invite-only preview**; supports individuals (KTP; NPWP optional) in theory but onboarding is via Stripe sales. | IDR only. | Seller handles tax. | **Only IDR bank transfer (VA) supported; no cards, no cross-border/international.** Not usable for global paid launches. Stripe Managed Payments (MoR) supported locations do not include Indonesia. |

### International / merchant of record

| Provider | Type | Fee (official, 2026-12) | Indonesia seller eligibility & payout | Tax handling | Licence keys | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| **Paddle** (Billing) | MoR | **5% + $0.50** per Checkout transaction; invoice paid by bank transfer 3.5% (MSA 10-2026). Optional Checkout Recovery 10% recovered; chargeback up to $20/€20; currency conversion margin per MSA (up to ~1.5–3% depending on currency); payout wire $15 SWIFT if not local. | **Allowed** — Indonesia not on unsupported seller list; individuals/sole traders allowed (business verification not required). Domain review requires live HTTPS site with product, pricing, terms, refund, privacy; seller handbook requires T&Cs sentence: *"Our order process is conducted by our online reseller Paddle.com. Paddle.com is the Merchant of Record for all our orders. Paddle provides all customer service inquiries and handles returns."* Payout **monthly** (balance converted on 1st, sent by 15th), minimum **$100**, via **wire or Payoneer**; payout currencies listed by Paddle are USD/EUR/GBP/AUD/CAD (no IDR) → expect FX/SWIFT costs. | MoR calculates/collects/remits buyer indirect tax/sales tax/VAT; seller handles own Indonesian income tax. | **Paddle Billing has no built-in licence-key generation** per Paddle migration docs quoted by multiple licensing vendors (Classic closed; Billing fulfillment is via webhook e.g. `transaction.completed` → your licence service or third-party licensing tool). Confirm in onboarding. | Best-established MoR for software; 50¢ fixed fee makes very cheap (<$10) products expensive — Paddle invites bespoke pricing for products under $10. |
| **Lemon Squeezy** | MoR (shutting down) | 5% + 50¢ + 1.5% non-US cards + 1.5% PayPal + 0.5% subscriptions; payout 1% bank ex-US / 3% capped $30 PayPal (historical). | **Closed to new sign-ups since 2026-11-16.** Stops processing payments **2027-03-31**. | Was MoR. | Built-in licence keys historically. | **Do not adopt.** Official blog directs sellers to Stripe Managed Payments (not available in Indonesia) or another provider. |
| **Gumroad** | MoR (since 2025-01-01) | **10% + $0.50** per direct sale **plus card processing 2.9% + $0.30** (help article; pricing page headline only shows 10% + 50¢) → ≈13.2% + $0.80; PayPal fees apply for PayPal; Discover marketplace sales flat **30%** incl. processing. Volume discount 5% + $0.50 once monthly paid sales reach $20,000. | Indonesia supported for **bank payouts in IDR**; individuals allowed; bank payout thresholds/minimums vary (typically $100; local minimums listed); 7-day holding period (weekly/monthly/quarterly schedules). | MoR collects/remits sales tax/VAT/GST worldwide (digital products). | **Built-in licence keys** per product (License key block); verify API `POST https://api.gumroad.com/v2/licenses/verify` with `product_id` + `license_key`; increments uses count by default (`increment_uses_count=false` for read-only checks); returns refunded/disputed flags. No device-activation limit built-in. | Highest fee, least setup; good stop-gap if you want built-in keys and IDR payout without building a licence server. |
| **Stripe Managed Payments** | MoR | — | **Not available for Indonesia-based businesses** (supported: US, CA, selected EU/EEA/UK/CH, AU, HK, JP, SG). | MoR. | N/A | Not an option unless you incorporate in a supported country (not recommended now). |
| **Creem** (alternative) | MoR | **3.9% + $0.40** per successful transaction; no monthly/setup fees; bank payout fee **$7 or 1% whichever higher**; minimum $50; payouts 1st & 15th. | **Indonesia supported** (143 countries list); individuals allowed; bank transfer (USD/EUR → IDR conversion by bank partner) or USDC; products priced in USD/EUR; cards, Apple Pay, Google Pay (no PayPal as of late 2026). | MoR handles VAT/GST/sales tax and invoices. | No native Paddle-style licence keys; use webhook/own or third-party licensing. | Lower headline fee than Paddle/Polar; smaller/younger provider — read terms and test support responsiveness. |
| **Polar** (alternative) | MoR | Starter free: **5% + $0.50** + **1.5% for non-US cards**; Pro $20/mo 3.8% + 40¢; Growth $100/mo 3.6% + 35¢; Scale $400/mo 3.4% + 30¢; payout fees pass-through (Stripe: $2 active payout fee if no payout in 30 days, 0.25% + $0.25 per payout, cross-border up to ~1.25%). | **Indonesia supported** for payouts via Stripe Connect Express; individuals/businesses in payout country; MoR review. | MoR handles tax liability. | Offers licence-key delivery (verify current limits in Polar docs). | Developer-friendly; effective fee for non-US cards is closer to 6.5% + 50¢ at Starter; sales held ~7 days (per third-party review; confirm). |

### Worked examples (illustrative prices, not recommendations)

Fees calculated on the sale amount, before any tax on fees, currency conversion, or payout fees. MoR fees may be charged on the tax-inclusive total.

**A. Local sale: Rp149,000 (≈US$8.10)**

| Method | Fee | Net to seller |
| --- | --- | --- |
| Midtrans QRIS (0.7%) | Rp1,043 | Rp147,957 |
| Midtrans VA (Rp4,000; +11% VAT on fee ≈ Rp4,440) | Rp4,000–4,440 | Rp145,000–144,560 |
| Midtrans card (2.9% + Rp2,000 = Rp6,321; +11% VAT on fee ≈ Rp6,988) | ~Rp6,321–6,988 | ~Rp142,012–142,679 |
| Mayar payment link Starter: 1.5% platform + 0.7% QRIS = 2.2% (plus Rp2,775 withdrawal; tax on fees extra) | Rp3,278 | Rp145,722 |
| Mayar "Digital Download" Starter: 4% + 0.7% QRIS = 4.7% | Rp7,003 | Rp141,997 |
| Paddle (5% × $8.10 + $0.50 = $0.905) | ≈Rp16,652 (11.2%) | ≈Rp132,348 (before FX/payout) |
| Creem (3.9% × $8.10 + $0.40 = $0.716) | ≈Rp13,173 (8.8%) | ≈$7.38 ≈ Rp135,827 |
| Gumroad (10% + $0.50 + 2.9% + $0.30 = $1.845) | ≈Rp33,948 (22.8%) | ≈$6.26 |

Lesson: fixed fees ($0.50, $0.40, Rp4,000) dominate small prices. Price international licences at **$19–$29+**, and keep local IDR pricing on local rails.

**B. International sale: $29**

| Provider | Fee | Net (before payout/FX) |
| --- | --- | --- |
| Paddle (5% + $0.50) | $1.95 (6.7%) | $27.05 |
| Creem (3.9% + $0.40) | $1.531 (5.3%) | $27.47 |
| Polar Starter (5% + $0.50 + 1.5% non-US card) | $2.385 (8.2%) | $26.62 |
| Gumroad direct (10% + $0.50 + 2.9% + $0.30) | $4.541 (15.7%) | $24.46 |
| Lemon Squeezy (historical reference only) | $2.385 incl. intl +1.5% | Not available to new sellers |

## 2.3 Payout, entity and tax implications

- **Individual vs PT Perorangan:** Midtrans, Mayar, Paddle, Creem, Gumroad and Polar accept individuals/sole traders; Xendit requires a registered legal entity (PT Perorangan accepted). Microsoft Store **Company** account needs a verified business (PT Perorangan likely; confirm); individual Store account is aimed at non-business distribution. An OV code-signing certificate under the company name also requires the entity.
- **Personal bank account vs company account:** payment providers require the payout account name to match the registered seller (Midtrans requires individual account = KTP name; PT = company account).
- **Indonesian tax on receipts:** Provider payouts are your gross business turnover. Under PP 20/2026 (from 2026-04-22):
  - **Individual** (PPh Final 0.5% regime): 0.5% final on turnover up to Rp4.8B/year; first **Rp500M** of turnover exempt; no time limit; foreign-source turnover counts in the Rp4.8B threshold (verify details with accountant).
  - **PT Perorangan:** 0.5% final on turnover up to Rp4.8B/year, no time limit, **no Rp500M exemption** (that facility is only for individual taxpayers).
  - **New CV/PT/firma:** no longer eligible for 0.5% final if registered after 2026-04-22 → general corporate income tax regime (get advice before choosing CV/PT).
  - PPN (VAT): statutory 12% since 2025-01-01, effective **11%** for non-luxury goods/services via DPP 11/12 (PMK 131/2024). Mandatory PKP registration once annual turnover exceeds **Rp4.8B**; below that you are a small entrepreneur and do not charge PPN unless you opt in. Fees charged by Midtrans/Mayar/Xendit/MoR may include VAT; ask for VAT invoices.
  - **MoR sales tax/VAT:** Paddle, Lemon Squeezy (historically), Gumroad, Creem, Polar act as merchant of record and handle buyer-side VAT/sales tax in covered jurisdictions; you still pay Indonesian income tax on the payout. Indonesian PPN treatment of sales to Indonesian consumers via a foreign MoR is not self-evident — ask the accountant whether the MoR collects Indonesian VAT/PMSE and whether you need anything.
  - **US withholding (Microsoft Store):** non-US publishers file IRS W-8BEN/W-8BEN-E; US-source sales can be withheld at 30% unless treaty benefits claimed; the Indonesia–US treaty is in force (DJP lists a 10% cap on royalties and business profits exempt absent a permanent establishment), but which income character applies to Store proceeds is a tax-adviser question. Paddle/Creem/Gumroad/Polar are not US withholding agents for your payout in the same way; they pay your supplier balance under their own terms.
- **Licensing**: see §2.4.

## 2.4 Licence-key and activation implications

Current gate design (from [`docs/INVITE_DISTRIBUTION.md`](../../docs/INVITE_DISTRIBUTION.md)): master secret derives an Ed25519 keyring-signing key and per-version pack keys; each recipient has a 160-bit `SMBR-...` invite key; `keyring.json` holds one X25519 envelope per active recipient; the installer/updater unlocks the encrypted pack; revoked recipients fail on the next keyring fetch; installed copies are not remotely disabled; one key can be shared; source builds skip the gate.

| Approach | How it works | Code impact | Fit / caveats |
| --- | --- | --- | --- |
| **0. Keep invite gate only (invite-only beta)** | Maintainer runs `sembery-gate issue` + regenerates/uploads `keyring.json` per buyer | None | Fine for a few manual sales; not scalable; Paddle expects uninterrupted fulfilment after payment; buyer waits for manual key issue. |
| **1. Manual keyring issuance on payment** | Check payment (Midtrans/Mayar/Paddle email), run issue + keyring upload, email key | None (process only) | Acceptable for first 10–30 sales; keep a clear delivery SLA on checkout; automate as soon as volume grows. |
| **2. Gumroad native licence keys** | Enable License key block on Gumroad product; app calls `POST https://api.gumroad.com/v2/licenses/verify` with `product_id`, `license_key`; check `success`, `purchase.refunded`, `purchase.chargebacked`; `increment_uses_count=false` for routine checks | App change: licence entry + HTTPS verify call + caching/offline grace | Fastest built-in path; **requires online check** (or cached signed token); Gumroad gives no device activation limit (uses counter only); 13.2% + $0.80 fees; IDR payout. |
| **3. Paddle/Creem/Polar webhook → own signed licence** | Payment provider sends `transaction.completed` (or equivalent) to a small server; server creates a licence record and returns/emails a **signed licence file or key** (Ed25519, like existing keyring code) that the app verifies offline; optional periodic refresh/revocation list | Server (Cloudflare Worker/Function + DB; low cost), app change: import/verify signed licence, optional online check, device limit if desired | Best UX and preserves "works offline"; keeps buyer data minimal; with Paddle Billing this (or a third-party licensing service) is required for automated fulfilment because built-in keys are a Classic feature; Paddle/Creem/Polar handle sales tax. Third-party licence tools exist (LicenseManager/Clavem/Keygen etc.) but add another vendor/privacy surface. |
| **4. Device-bound activation API** | Key + hardware ID registered online with seat limit | Most code/server work | Strongest casual-sharing control but conflicts with privacy/no-telemetry positioning; overkill while source is public under MIT/Apache; avoid for v1. |

**Critical legal link:** while the source remains under `MIT OR Apache-2.0`, anyone can legally build from source and redistribute/sell it; no licence key or DRM changes that. Paid launch needs a licence decision for future versions (proprietary EULA or source-available terms) before spending on activation infrastructure. See [`04-legal-protection.md`](04-legal-protection.md).

**Design suggestion for v1 paid:** payment → webhook/server or manual → Ed25519-signed licence file bound to buyer email/order id (not hardware) → app verifies offline; issuer public key embedded; optional lightweight revocation check; licence terms grant use, updates for a period, and seat/personal-use scope. Reuse the existing Ed25519/keyring crypto patterns in `pls-dist`. Keep customer data minimal (email, order id, payout ref) and add it to the privacy policy.

## 2.5 Website/policy prerequisites before applying

- Live product page on HTTPS with clear product description, **pricing**, features, limitations, system requirements (Windows 10/11 x64), support email/phone where required, **Terms & Conditions**, **Refund Policy**, **Privacy Policy**.
- Paddle required wording in T&Cs: *"Our order process is conducted by our online reseller Paddle.com. Paddle.com is the Merchant of Record for all our orders. Paddle provides all customer service inquiries and handles returns."*
- Paddle requires the product to be software; no physical goods or human services; uninterrupted fulfilment/activation after payment.
- Midtrans: live website/social page with product and price; individual KTP (+ NPWP for cards); bank account matching KTP/company.
- Mayar: business verification form (KTP + selfie, NPWP optional, bank book; PT Perorangan adds NPWP badan, NIB, establishment statement/certificate).
- All: coherent refund policy (Indonesian consumer law does not allow blanket "no refunds" clauses; see `04-legal-protection.md`).

## 2.6 Open questions

- What exact fee category will Midtrans apply to Sembery (software is a digital product; "gaming & digital product companies are subject to different rates")?
- Will Paddle onboard an Indonesian individual with an invite-gated/encrypted GitHub release as fulfilment? (Paddle's domain review and uninterrupted-fulfilment requirement may require a stable public download URL and licence delivery flow; clarify before relying on it.)
- Which licence approach for paid v1 (manual vs Gumroad vs own signed licence), and when the licence of the codebase changes?
- Accountant confirmation of VAT/PPh on MoR payouts, and whether Midtrans/Mayar receipts require e-Faktur/PKP status at expected turnover.
- Xendit processing fee/monthly minimum and digital e-wallet rates (confirm written quote before considering it after PT Perorangan).
