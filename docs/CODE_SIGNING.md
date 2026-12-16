# Windows signing and SmartScreen guidance

Status (2026-12-16): Sembery's release binaries and gated installer are **not Authenticode-signed** yet. No code-signing certificate is present on the build machine and no `WINDOWS_PFX_BASE64` repository secret is configured, so the release workflow publishes unsigned assets and prints a notice in the Actions log. The optional signing hook in `.github/workflows/release.yml` is ready for a certificate. Since v1.5.0 (Phase 1 invite-gated distribution) the release publishes only gated assets; the encrypted app pack and signed keyring are **data**, not Authenticode-signed binaries — their integrity comes from the Ed25519-signed keyring (which covers the pack SHA-256), ChaCha20-Poly1305 encryption and `SHA256SUMS.txt`.

## What happens for users now

A v1.5.0+ release publishes four assets:

- `sembery-vX.Y.Z-windows-x86_64-setup.exe` — a small per-user Inno Setup installer (no admin/UAC; contains no app binaries, only the activation helper `sembery-gate.exe` and the wizard; asks for an invite key on its Activation page and downloads/decrypts the app pack at install time).
- `sembery-pack-vX.Y.Z-windows-x86_64.enc` — the ChaCha20-Poly1305 encrypted app payload (roughly 10 MB; data, not signed by Authenticode).
- `keyring.json` — the Ed25519-signed invitation keyring containing the pack file name/SHA-256 and per-recipient X25519 envelopes (data, not signed by Authenticode).
- `SHA256SUMS.txt` — lower-case SHA-256 hashes for those three files.

There is no plain zip, no plain exe and no plain installer payload in v1.5.0+ releases; historical v1.0.0–v1.4.0 plain assets were removed from GitHub Releases and privately backed up outside the repo. Source code remains public under `MIT OR Apache-2.0` (Phase 1 gates ready-to-run artifacts, not source builds; legal/licensing terms are Phase 2).

When a browser downloads an unsigned `.exe` (the setup exe), Windows attaches a **Mark of the Web** (`Zone.Identifier` alternate data stream). Microsoft Defender SmartScreen checks the file's hash and publisher reputation before running it, so the first users will likely see "Windows protected your PC" / "Microsoft Defender SmartScreen prevented an unrecognized app from starting". Choosing **More info → Run anyway** proceeds. The encrypted pack `.enc` is downloaded as data by the installer/helper and never executed directly; `Unblock-File` in PowerShell or Properties → Unblock only removes the mark on that one machine; it is not a fix for other users.

Installing with the gated Inno Setup installer does not make the download itself trusted, but after invite-key activation it installs per-user under `%LOCALAPPDATA%\Programs\Sembery` with a Start Menu shortcut, uninstaller, and no administrator prompt. The gate helper decrypts the payload directly into the install folder, so the installed executables normally do not carry Mark of the Web; SmartScreen can still evaluate an unsigned executable on launch, and reputation remains tied to the file hash.

## What SmartScreen actually rewards (verified against Microsoft Learn, 2026-12-16)

Microsoft's current documentation is explicit that there is no instant bypass for non-Store apps:

| Distribution / signing | First-download SmartScreen behavior |
| --- | --- |
| Microsoft Store | No SmartScreen warning — Microsoft re-signs Store packages and they carry Store reputation. Requires a Store developer account and Store certification. |
| Valid Authenticode certificate (OV or EV) | Can still warn as "unrecognized" on first download; the verified publisher name is shown. Reputation builds from the file hash and the certificate's publisher identity over time/volume. |
| No signature | Warns; reputation must be built separately for every new file hash/version. |
| Self-signed certificate | Same warning behavior as unsigned. Not a fix for public distribution (only useful inside an organization that deploys its own trust root). |
| Azure Artifact Signing (formerly Trusted Signing) | Microsoft's recommended non-Store service; starts at US$9.99/month, requires identity validation, integrates with CI, and reputation still accumulates over time. Eligibility/validation rules apply. |

Important change: **EV certificates no longer bypass SmartScreen.** Microsoft removed the EV-specific behavior in 2024. EV can still matter for enterprise procurement, but paying extra for EV solely to avoid SmartScreen is no longer justified. Signing every release with the same trusted certificate lets publisher reputation carry across versions; unsigned apps must rebuild reputation for each new version.

Practical consequence: buying a certificate does **not** make the very first download warning-free. It shows a verified publisher name and starts a publisher reputation that can be reused across releases; after enough clean downloads/installs the warning usually stops. Reputation timing is not published; Microsoft says it can take weeks and hundreds of installs from a wide audience. There is no manual consumer submission form.

## Options for removing/minimising the prompt

Ordered roughly from cleanest user experience to cheapest stop-gap:

1. **Microsoft Store (MSIX / Store submission)** — the only option Microsoft says never shows SmartScreen download warnings because Store packages are signed by Microsoft. Requires a Store developer account and packaging/certification; not implemented in this repository.
2. **Azure Artifact Signing (formerly Trusted Signing)** — Microsoft's non-Store recommendation; needs an Azure subscription, identity validation (availability depends on organization type/region), CI integration, and reputation still builds over time. Cost starts at US$9.99/month.
3. **SignPath Foundation (free for eligible open source)** — SignPath Foundation issues a certificate to the Foundation as publisher for qualifying OSS projects and signs builds through SignPath policies. Conditions include an OSI-approved license without commercial dual-licensing, no proprietary components, active maintenance, an existing documented release, and code-signing process rules (see <https://signpath.org/terms.html>). Sembery's MIT OR Apache-2.0 licensing and public repository are a reasonable fit, but acceptance is an application/approval process, and the publisher shown will be SignPath Foundation rather than an individual. Apply at <https://signpath.org/>; their GitHub Action can be added to the release workflow once approved.
4. **Commercial OV code-signing certificate** — a standard Organization Validation certificate exported as PFX works with the signing hook already in this repository. EV works too but no longer gives an instant SmartScreen bypass. Certificates are annual (typically several hundred USD/year, EV more) and require organization validation.
5. **Unsigned releases + reputation** — what v1.5.0 ships by default. The per-user gated installer removes admin friction; users click "More info → Run anyway" until reputation builds (or install via a channel that strips the mark and trust policies allowed by their environment). The gated in-app updater then keeps existing installs current without users re-downloading the installer (installed copies keep the DPAPI-protected invite key).

## Signing hook already in the release workflow

`.github/workflows/release.yml` contains optional Authenticode steps guarded by a job-level boolean environment variable (`HAS_WINDOWS_SIGNING_CERT: ${{ secrets.WINDOWS_PFX_BASE64 != '' }}`; step condition `if: env.HAS_WINDOWS_SIGNING_CERT == 'true'`, because GitHub Actions does not allow the `secrets` context directly in step `if` expressions). Separately, the job requires the `SEMBERY_PACK_MASTER` secret (job env `HAS_PACK_MASTER`) to encrypt the payload and sign the keyring; that is independent of Authenticode signing.

- **Sign executables**: signs `target/release/sembery.exe`, `target/release/sembery-gui.exe` and `target/release/sembery-gate.exe` before the payload is zipped/encrypted and before the installer is compiled.
- **Sign installer**: signs `dist/sembery-vX.Y.Z-windows-x86_64-setup.exe` after Inno Setup compiles it.

Both steps use the Windows SDK `signtool.exe` with `SHA-256` file digest and a DigiCert RFC 3161 timestamp. The encrypted pack `.enc` and `keyring.json` are deliberately not Authenticode-signed: they are data. The keyring is authenticated by its Ed25519 signature (made with the key derived from the master secret, verified against the public key embedded in `pls-dist`/`distribution/keyring_public.txt` and covering `pack_sha256`), the pack by the signed SHA-256 plus ChaCha20-Poly1305, and all assets by `SHA256SUMS.txt`. To enable Authenticode signing:

1. Obtain a code-signing certificate (PFX) whose subject matches the publisher identity you want users to see.
2. Add repository secrets:
   - `WINDOWS_PFX_BASE64`: base64 text of the `.pfx` file (`[Convert]::ToBase64String([IO.File]::ReadAllBytes("cert.pfx"))`).
   - `WINDOWS_PFX_PASSWORD`: the PFX password (may be empty for a passwordless export).
3. Push a release tag and watch the **Release** workflow. The signing step fails the build if `signtool` fails; the unsigned-notice step is skipped automatically.
4. After downloading the assets, verify locally:
   ```powershell
   signtool verify /pa /v sembery-vX.Y.Z-windows-x86_64-setup.exe
   Get-FileHash -Algorithm SHA256 sembery-vX.Y.Z-windows-x86_64-setup.exe
   Get-FileHash -Algorithm SHA256 sembery-pack-vX.Y.Z-windows-x86_64.enc
   Get-FileHash -Algorithm SHA256 keyring.json
   ```
   Compare the hashes with `SHA256SUMS.txt`, and verify the installed/decrypted `sembery.exe`, `sembery-gui.exe` and `sembery-gate.exe` signatures with `Get-AuthenticodeSignature` or `signtool verify`. The `.enc` pack and `keyring.json` are data and are not expected to carry Authenticode signatures; verify the keyring signature/pack SHA-256 via `sembery-gate check` or the in-app updater instead.

The PFX and password are only used during the workflow run and the temporary PFX is deleted after signing. Never commit a PFX or password to the repository. For SignPath Foundation, replace the optional PFX steps with SignPath's GitHub Action and signing policy once approved; the rest of the packaging steps (payload encryption, keyring, gated installer, checksums) stay the same.

## Mark-of-the-Web notes

- MOTW is an NTFS alternate data stream named `Zone.Identifier`; browsers add it to downloads. It is not embedded in the file bytes, so copying to non-NTFS media can drop it, and SHA-256 checksums still match the same bytes.
- Signing a file does not remove MOTW; SmartScreen can still warn on signed files with unknown file/publisher reputation, but signed apps show the verified publisher name.
- Microsoft Store installs are not subject to SmartScreen download warnings because Store packages are re-signed and carry Store trust.
- Enterprise environments may block "Run anyway" or distribute from trusted intranet locations; signing with a trusted certificate also makes allow-listing and policy management easier for them.

## What remains for Patrick

- Decide which signing path to pursue: SignPath Foundation application (free if approved; Foundation becomes publisher), a commercial OV certificate (add the two GitHub secrets to enable signing with no code change), Azure Artifact Signing (if eligible), or Microsoft Store submission.
- Until a trusted signature exists, expect first-download SmartScreen prompts for the unsigned gated installer; this is a reputation/identity limitation, not an installer or code bug. The installer is per-user and UAC-free, and the gated in-app updater performs future updates from inside the app without re-downloading the installer (installed copies keep the DPAPI invite key in `%APPDATA%\Sembery\invite.dat`).
- Keep the distribution master secret backed up safely (`SEMBERY_PACK_MASTER` secret and local `C:\Users\nberl\.sembery-distribution\master.key`) and the private invite ledger outside the repo; key lifecycle, threat model and rotation steps are in [`INVITE_DISTRIBUTION.md`](INVITE_DISTRIBUTION.md).

## Sources checked (2026-12-16)

- Microsoft Learn — SmartScreen reputation for Windows app developers: <https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation>
- Microsoft Learn — Current status of Windows app distribution features: <https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/distribution-feature-status>
- SignPath Foundation — conditions for free open-source signing: <https://signpath.org/terms.html> and <https://signpath.org/>
- Inno Setup — downloads (7.1.1, October 2026) and command-line setup parameters: <https://jrsoftware.org/isdl.php>, <https://jrsoftware.org/inno-setup/documentation/topic_setupcmdline.htm>
- Invite-gated distribution architecture and threat model: [`INVITE_DISTRIBUTION.md`](INVITE_DISTRIBUTION.md)
