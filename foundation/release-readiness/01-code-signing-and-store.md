# 1. Code signing, SmartScreen and Microsoft Store

Checked 2026-12-18. This supplements [`docs/CODE_SIGNING.md`](../../docs/CODE_SIGNING.md) (verified 2026-12-16 and still accurate on SmartScreen/EV behavior); it adds current CA prices, Indonesian eligibility, and exact steps for adding signing to the release workflow. No workflow or code files were changed.

## 1.1 Current state

- `apps/sembery` releases (`v1.10.1`) ship four assets: the gated per-user Inno Setup `setup.exe`, encrypted `sembery-pack-*.enc`, signed `keyring.json`, and `SHA256SUMS.txt`.
- The setup exe, `sembery.exe`, `sembery-gui.exe` and `sembery-gate.exe` are **unsigned**. `.github/workflows/release.yml` has an optional PFX-based `signtool` hook (`WINDOWS_PFX_BASE64` / `WINDOWS_PFX_PASSWORD`) that assumes an exportable `.pfx`. Modern publicly trusted code-signing keys are **not exportable as PFX** (SSL.com: "private keys can never be exported as a downloadable .pfx file"; CA/B Forum hardware key-storage rule since 2023-06-01). So even with a certificate, the workflow's PFX hook will need to be replaced by a cloud-signing step (or use a token on a self-hosted runner).
- ArtCraft apps are signed by Learning Machines Inc via Microsoft ID Verified CS AOC CA (Azure Artifact Signing). That identity belongs to that entity; do not use it for Sembery unless Sembery is genuinely published by that legal entity.

## 1.2 SmartScreen facts (verified 2026)

From Microsoft Learn (SmartScreen reputation, last updated 2026-05-04; Code signing options, 2026-11-10; Current status of distribution features, 2026-08-24):

| Signing / distribution | First-download SmartScreen behavior | Reputation across releases |
| --- | --- | --- |
| Microsoft Store (MSIX, re-signed by Microsoft) | **No warning** — Store-distributed apps are covered by Microsoft's certificate | Store-managed |
| Valid OV or EV Authenticode certificate | **Can still warn** as "unrecognized"; verified publisher name is shown | Can carry across releases signed with the same publisher identity |
| No signature | "Windows protected your PC"; user must click Run anyway; enterprise policy can block | Must rebuild for every new file hash |
| Self-signed | Same as no signature | None |
| Azure Artifact Signing | Same as OV/EV: warning until reputation accumulates; no instant trust | Builds over time |

- **EV no longer bypasses SmartScreen** (behavior removed in 2024; Microsoft removed EV-specific OIDs from Trusted Root Program requirements). EV is still useful for driver signing (Microsoft Hardware Dev Center) and sometimes enterprise procurement; it is not worth paying for SmartScreen.
- Microsoft says reputation typically takes "several weeks and hundreds of clean installs from a wide audience"; there is no published threshold and no consumer submission form. Enterprise admins can submit files via the Microsoft Security Intelligence portal for managed deployments.
- Signing every release with the **same publisher identity** is the important lever; changing certificate subject/identity resets the signal. Decide publisher identity (personal name vs PT Perorangan) before buying.

## 1.3 Signing options and current prices

Exchange rates used for IDR: USD 1 ≈ Rp18,400, EUR 1 ≈ Rp19,750 (2026-12-17 reference; actual card/FX charges differ). All prices exclude VAT/PPN and shipping.

| Option | Eligibility for Indonesian solo dev | Official/listed price (checked 2026-12-18) | Key storage / CI | Approx. IDR | Verdict |
| --- | --- | --- | --- | --- | --- |
| **Azure Artifact Signing** (formerly Trusted Signing) | **Not eligible.** Individuals: USA/Canada only. Public Trust organizations: Microsoft Learn pages differ slightly (code-signing options says USA/Canada/EU/UK; quickstart/FAQ 2026 lists USA, Canada, EU, UK, Australia, NZ, Japan, South Korea, Singapore, Switzerland, Norway, Israel). **Indonesia is not listed.** Requires paid Azure subscription. | Basic $9.99/mo (5,000 signatures/mo); Premium $99.99/mo (100,000); $0.005/signature over quota; not prorated. | Microsoft-managed HSM; `Trusted Signing` GitHub Actions / signtool | ~$119.88/yr ≈ Rp2.21M | Cheapest if eligible, but not for Indonesia. Revisit only if entity/individual becomes eligible. |
| **SSL.com IV Code Signing** (individual) or **OV** (organization) + **eSigner cloud** | Individuals: IV, no business registration; government ID validation. Organizations: OV (use PT Perorangan name). No country restriction found; confirm during validation. | Cert IV or OV **$129/yr** (multi-year discounts up to $96.75/yr at 5 yr, reissued annually); YubiKey FIPS token $379 one-time; **eSigner Tier 1 annual $180** (240 signings/yr, 1 credential; $20/mo monthly; 30-day free trial). Total **$309/yr ≈ Rp5.69M** with eSigner; $508 year one with token. | Cloud HSM via eSigner; official API/CodeSignTool/CKA; GitHub Actions guides. No PFX. | Rp5.69M/yr (eSigner) | **Recommended default.** Lowest friction for GitHub-hosted runners; IV lets you start before incorporation, OV under PT Perorangan. |
| **Certum Standard Code Signing** | Individuals and companies accepted ("Standard: individual or company"). | Cloud (SimplySign) **from €209/yr**; set (cert + cryptoCertum card & reader) **from €169**; electronic code €139 if you already own card/reader. (~Rp4.13M / Rp3.34M / Rp2.75M) | Private key in Certum cloud HSM (SimplySign) or card. Cloud login uses SimplySign Desktop + mobile app/TOTP; **no official headless API documented**; community GitHub Actions automate it (learn-more/certum-signing, dismine/windows-app-signing-setup-action). | ~Rp4.13M/yr cloud | **Cheapest commercial route.** Slightly more fragile CI automation than SSL.com eSigner; good if cost matters more than official CI support. |
| **Certum Open Source** | Individuals with public OSS project only; **non-commercial only** (Certum revokes if used for commercial distribution). | Cloud from €49; set €69; code €25. | SimplySign cloud/card | ~Rp0.97M/yr | Not usable for Sembery once paid/commercial. |
| **GlobalSign OV** | Registered organizations only (explicitly "legally registered organization only"; not individuals). | **$529/yr** with token (own HSM $289/yr) | Token or own HSM/cloud HSM; one-year certs only (max ~460 days). | ~Rp9.73M/yr | More expensive; no SmartScreen advantage. |
| **Sectigo Code Signing (OV/EV)** | Organization validation; token included. (Resellers advertise individual/IV options; confirm before buying.) | Official FAQ: "starts at $536.25/year when customers choose the five-year option"; shorter terms higher; EV higher. Max validity 459 days (since 2026-02-23); new token each year on multi-year plans. | Token shipped yearly or own HSM | ~Rp9.87M/yr at 5-yr rate | Premium over SSL.com/Certum; no benefit for a solo dev. |
| **DigiCert OV/EV** | Organization validation (individual not stated on buy page). | OV: $696/yr (own token/HSM), **$840/yr** (DigiCert token); $996 KeyLocker — **KeyLocker end-of-sale for new customers (2026), retiring 2027**. EV: $972–$1,272/yr. | Token/own HSM (KeyLocker legacy) | ~Rp15.46M/yr (token) | Overkill for Sembery. |
| **EV certificates** | Mostly organizations; SSL.com EV Sole Proprietor $359/yr; SSL.com EV $349/yr; Certum EV cloud €379/yr; GlobalSign EV $669; Sectigo EV higher; DigiCert EV $972+. | See above | Hardware/cloud | ~Rp6.9–23.4M/yr | **Not recommended** for SmartScreen; only if a driver/enterprise contract requires it. |
| **SignPath Foundation** | Free for eligible OSS: OSI-approved license **without commercial dual-licensing**, no proprietary components, maintained, already released, manual approval every release, MFA, published code-signing policy. | Free | SignPath.io HSM; publisher shown as **SignPath Foundation** | Rp0 | Only if Sembery stays purely OSS (no paid proprietary builds). Also changes who users see as publisher. |
| **Microsoft Store (MSIX)** | Free individual or company developer account via `storedeveloper.microsoft.com` (individual $19 and company $99 onboarding fees waived in new 2026 flow). Free accounts are for non-business/hobby; a paid business should use a **Company account**. | Free account; Microsoft commerce fee 15% for apps / 12% games; non-gaming PC apps may use own commerce platform (0% Store fee, still certified). | Store re-signs MSIX; no cert needed | Rp0 upfront | Best end-user experience (no SmartScreen warning), but requires MSIX build without the gate (see §1.5). |

Notes:

- Certificate validity: CA/B Forum tightened code-signing cert lifetimes in 2026 (Sectigo says max 459 days since 2026-02-23; SSL.com says cap 458 days as of 2026-03-01; GlobalSign issues 366-day certs). Multi-year purchases are multi-year **service plans** with annual reissue, not one long-lived cert. Always sign with an RFC 3161 timestamp so already-signed binaries stay valid after expiry.
- Hardware tokens (YubiKey etc.) are impractical on GitHub-hosted ephemeral runners. Token routes need manual signing or a self-hosted runner with the token attached. Cloud signing (eSigner / SimplySign / Azure) is the practical CI route.

## 1.4 Recommendation

1. **If PT Perorangan will exist before paid launch (likely):** form the entity first, then buy **SSL.com OV + eSigner Tier 1 annual (~$309/yr / Rp5.7M)** so the publisher shown is the company name. Alternative: **Certum Standard cloud (€209 / Rp4.13M)** if you accept community-maintained SimplySign CI automation.
2. **If launching paid before incorporating:** buy **SSL.com IV + eSigner** now under your personal name; accept that moving to an OV under the PT later will start a new publisher reputation.
3. **Skip EV, skip DigiCert/Sectigo/GlobalSign, skip Azure (ineligible).** Do not use SignPath unless you commit to keeping Sembery fully open source without commercial dual licensing and accept "SignPath Foundation" as publisher.
4. **Microsoft Store is the long-term answer for SmartScreen-free downloads** but is a separate packaging project, not a signing shortcut for the current installer.

## 1.5 Microsoft Store route: what it would take

Facts from Microsoft Learn (Store policies 7.20 effective 2026-10-22; MSIX/MSI requirements; Store readiness checklist; get-started pages 2026; payout/tax pages):

- **Accounts:** free individual or company onboarding at `storedeveloper.microsoft.com` (2026). Individual accounts are described for independent/hobby/non-business distribution; businesses, freelancers, teams should pick **Company account**. Company onboarding uses work email/domain and business verification; changing Individual → Company later is **not supported** (you would create a new account). Indonesia is supported for payouts (Microsoft Store column = Yes; PayPal = Yes), payment threshold **$50**, monthly payouts, bank account in the same country or PayPal; US tax form W-8 (W-8BEN for individuals / W-8BEN-E for entities), default 30% withholding on **US sales only** unless treaty benefits are claimed (Indonesia–US treaty exists; DJP lists royalty cap 10% and business profits exempt absent a PE — classification of app-store proceeds needs a tax adviser).
- **Fees:** using Microsoft's commerce engine: **15% for apps** (12% games). Non-game Windows apps may use a third-party commerce engine (own payments) and keep 100% with no Store fee, but still pass certification and must disclose in the product description that in-app purchase functionality is available and note the commerce provider during submission (App Developer Agreement 8.11 §5(d)–(e) and Store Policy 10.8; confirm current policy text during submission).
- **Two packaging paths:**
  - **MSIX (recommended):** Store re-signs the package free; Store-managed updates; requires MSIX packaging (Desktop Bridge / MSIX Packaging Tool / partner installers) and Store certification. No CA certificate needed. Privacy policy URL required for Win32/Desktop Bridge apps even if no personal data is collected; age rating questionnaire; real screenshots; testable app (if login/activation needed, supply demo credentials in "Notes for certification" and a working server).
  - **MSI/EXE:** allowed since 2021, but you must host a versioned HTTPS URL to a **standalone offline installer** (no downloader stub), silent install required, and the installer + PE files must be **signed** with a CA cert chaining to the Microsoft Trusted Root Program. Store does **not** re-sign MSI/EXE. No Store-managed updates. **Sembery's current gated Inno installer fails this path** because it is interactive, asks for an invite key, and downloads the encrypted pack at install time; it would need a signed offline installer build (without the downloader gate) or the MSIX path.
- **Store build implications for Sembery:** the invite gate and Ed25519 keyring are irrelevant in the Store build (Store handles acquisition/licensing); the in-app GitHub updater should be disabled for the Store build to avoid fighting Store updates; privacy policy must match actual behavior (no telemetry is easy to describe). The Store route does not fit "invite-gated paid app" — it fits a public general-availability release.
- **Testability:** the cert team must be able to exercise the app; an invite-gated build without a demo key would fail policy 10.3.

## 1.6 Exact steps to add signing to Sembery's release pipeline (when ready)

These are implementation instructions for a future code session; nothing here was executed. The workflow's current PFX hook (`WINDOWS_PFX_BASE64` / `WINDOWS_PFX_PASSWORD`) will not work with SSL.com/Certum because keys cannot be exported as PFX.

### Option A — SSL.com IV/OV + eSigner (recommended)

1. **Finalize publisher identity and buy:** on `ssl.com`, order **IV Code Signing** (individual) or **OV Code Signing** (PT Perorangan) — 1-year list $129 — and select **eSigner Cloud Signing** (Tier 1 annual $180; 240 signings/yr; 30-day free trial available). Complete validation (SSL.com standard 3–5 business days per product page; have government ID + name/address consistent with your bank/identity; for OV, company registration documents matching the certificate subject).
2. **Enroll the certificate in eSigner** and enable the TOTP authenticator; record:
   - `CREDENTIAL_ID` (eSigner credential ID; optional only if account has exactly one code-signing cert),
   - eSigner username and password (use a dedicated automation account if practical),
   - the **TOTP secret** (`ES_TOTP_SECRET`) from eSigner Authenticator setup.
3. **Add GitHub secrets** (repository or, better, a protected `signing` environment):
   - `ES_USERNAME`, `ES_PASSWORD`, `CREDENTIAL_ID`, `ES_TOTP_SECRET`.
   - Remove the PFX hook or leave it unused; never commit secrets.
4. **Protect the signing path:** require manual approval on the `signing` environment, restrict who can push tags, use MFA on GitHub, rotate the TOTP secret/password if exposed, and sign only on `v*` tags (not on PRs/forks).
5. **Update `.github/workflows/release.yml`** (future code session):
   - Build `sembery.exe`, `sembery-gui.exe`, `sembery-gate.exe` as today.
   - Replace the optional `signtool sign /f pfx ...` block with SSL.com's eSigner CodeSignTool or eSigner CKA step (official GitHub Actions guide: `sslcom/actions-codesigner`; CodeSignTool Docker/CLI; CKA for Windows signtool-style flows). Sign **after build and before zipping/encrypting the payload and before compiling the installer**, in this order:
     1. `target/release/sembery.exe`
     2. `target/release/sembery-gui.exe`
     3. `target/release/sembery-gate.exe`
   - Then zip → `sembery-gate pack` (encrypt) → `sembery-gate keyring` → compile Inno Setup installer → **sign `dist/sembery-v<version>-windows-x86_64-setup.exe`** using the same eSigner step.
   - Use SHA-256 digest and RFC 3161 timestamp (SSL.com CodeSignTool timestamps; signtool: `/fd SHA256 /tr <timestamp URL> /td SHA256`; eSigner handles timestamping via its service — confirm in tool options).
   - Add a **verification gate** before publish: download/verify each signed PE with `signtool verify /pa /v` (or `Get-AuthenticodeSignature`) and fail the job if any executable/installer lacks a valid signature or timestamp.
   - Keep the encrypted pack `.enc`, `keyring.json` and `SHA256SUMS.txt` as data (not Authenticode-signed), as today.
6. **Dry run with the 30-day eSigner trial/sandbox** before a real tag: sign one exe and the setup exe, verify locally with `signtool verify /pa /v` and `Get-AuthenticodeSignature`, check the certificate subject matches the intended publisher, check timestamp. Only then enable on a release.
7. **After release:** download assets, verify against `SHA256SUMS.txt`, verify signatures on installed/decrypted `sembery.exe`, `sembery-gui.exe`, `sembery-gate.exe`, and the setup exe. Expect SmartScreen first-download warnings to persist initially even when signed, now showing the verified publisher name; keep the certificate identity consistent across releases. Update `docs/CODE_SIGNING.md`/`docs/RELEASING.md` (existing docs) only when the pipeline actually changes.
8. **Renew/reissue** annually (cert expires in ~458–460 days max; eSigner renews separately). Multi-year plan reissues certs yearly.

### Option B — Certum Standard in the cloud (cheaper)

1. Buy **Certum Standard Code Signing in the Cloud** (from €209/yr list; individual or company) via `shop.certum.eu`; complete identity/organization verification and activate SimplySign (Certum mobile app).
2. Store secrets: `CERTUM_USERNAME`, `CERTUM_OTP_URI` (TOTP otpauth URI; SimplySign uses TOTP), and variable `CERTUM_CERTIFICATE_SHA1` (certificate thumbprint).
3. On the Windows GitHub runner, install **SimplySign Desktop** (pinned version + SHA-256 check), log in with TOTP via a community action, then sign with `signtool sign /sha1 <thumbprint> /tr http://time.certum.pl /td sha256 /fd sha256 <files>`; sign order is the same as Option A (three exes before packaging, setup exe after ISCC); verify with `signtool verify /pa /all /tw`.
4. Risk: no official headless API; relies on GUI automation/community action; keep a manual fallback on a local Windows machine with SimplySign Desktop if CI login breaks.

### Option C — token on a self-hosted runner or manual signing

Buy SSL.com IV/OV on YubiKey ($379) or Certum set (€169), plug into a self-hosted Windows runner or sign manually, run the existing signtool command with `/sha1` or certificate store selection. Works but breaks fully hosted CI and requires custody of the token.

### Option D — Microsoft Store only (no independent signing)

Build MSIX, submit via Partner Center (Company account), let Store re-sign; drop the gate and disable in-app updater for the Store build; publish privacy policy URL; complete age rating and Store listing; choose Microsoft commerce (15%) or own commerce (0%, comply with policy 10.8). This is the only route with **no SmartScreen warning for downloads**.

## 1.7 Open questions

- Does SSL.com accept an Indonesian individual/PT Perorangan with normal identity/company documents, and what proof of name/address does it require? (Confirm during ordering.)
- Does Microsoft Store Company onboarding accept a PT Perorangan and its NIB/SABH certificate? (New 2026 flow; confirm in Partner Center.)
- Is the Store MSIX build planned (requires packaging and a public-release product decision)? If not, the certificate route is required.
- Should SignPath Foundation be considered now while the repo is still MIT/Apache? (Only worthwhile if the project will stay purely OSS; applying then going proprietary wastes effort and changes publisher identity.)
