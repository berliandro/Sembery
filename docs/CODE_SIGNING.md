# Windows signing and SmartScreen guidance

Status (2026-12-16): Sembery's release binaries and installer are **not Authenticode-signed** yet. No code-signing certificate is present on the build machine and no `WINDOWS_PFX_BASE64` repository secret is configured, so the release workflow publishes unsigned assets and prints a notice in the Actions log. The optional signing hook in `.github/workflows/release.yml` is ready for a certificate.

## What happens for users now

The release publishes two unsigned assets and a checksum file:

- `sembery-vX.Y.Z-windows-x86_64-setup.exe` — per-user Inno Setup installer (recommended; no admin/UAC).
- `sembery-vX.Y.Z-windows-x86_64.zip` — portable folder.
- `SHA256SUMS.txt` — SHA-256 for both assets.

When a browser downloads an unsigned `.exe` or `.zip`, Windows attaches a **Mark of the Web** (`Zone.Identifier` alternate data stream). Microsoft Defender SmartScreen checks the file's hash and publisher reputation before running it, so the first users will likely see "Windows protected your PC" / "Microsoft Defender SmartScreen prevented an unrecognized app from starting". Choosing **More info → Run anyway** proceeds. Extracting a zip may or may not keep the mark depending on the extraction tool; opening files from the zip can still be checked by SmartScreen. `Unblock-File` in PowerShell or Properties → Unblock only removes the mark on that one machine; it is not a fix for other users.

Installing with the Inno Setup installer does not make the download itself trusted, but it gives users a single per-user install under `%LOCALAPPDATA%\Programs\Sembery`, Start Menu shortcut, uninstaller, and no administrator prompt. Because the installer extracts local files, the installed executables normally do not carry Mark of the Web; SmartScreen can still evaluate an unsigned executable on launch, and reputation remains tied to the file hash.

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
5. **Unsigned releases + reputation** — what v1.4.0 ships by default. The per-user installer removes admin friction; users click "More info → Run anyway" until reputation builds (or install via a channel that strips the mark and trust policies allowed by their environment). The in-app updater then keeps existing installs current without users re-downloading the installer.

## Signing hook already in the release workflow

`.github/workflows/release.yml` contains two optional steps guarded by a job-level boolean environment variable (`HAS_WINDOWS_SIGNING_CERT: ${{ secrets.WINDOWS_PFX_BASE64 != '' }}`; step condition `if: env.HAS_WINDOWS_SIGNING_CERT == 'true'`, because GitHub Actions does not allow the `secrets` context directly in step `if` expressions):

- **Sign executables**: signs `target/release/sembery.exe` and `target/release/sembery-gui.exe` before they are zipped or fed to the installer.
- **Sign installer**: signs `dist/sembery-vX.Y.Z-windows-x86_64-setup.exe` after Inno Setup compiles it.

Both steps use the Windows SDK `signtool.exe` with `SHA-256` file digest and a DigiCert RFC 3161 timestamp. To enable them:

1. Obtain a code-signing certificate (PFX) whose subject matches the publisher identity you want users to see.
2. Add repository secrets:
   - `WINDOWS_PFX_BASE64`: base64 text of the `.pfx` file (`[Convert]::ToBase64String([IO.File]::ReadAllBytes("cert.pfx"))`).
   - `WINDOWS_PFX_PASSWORD`: the PFX password (may be empty for a passwordless export).
3. Push a release tag and watch the **Release** workflow. The signing step fails the build if `signtool` fails; the unsigned-notice step is skipped automatically.
4. After downloading the assets, verify locally:
   ```powershell
   signtool verify /pa /v sembery-vX.Y.Z-windows-x86_64-setup.exe
   signtool verify /pa /v sembery-vX.Y.Z-windows-x86_64.zip  # expected to fail: zip itself is not signed
   ```
   Verify the signed files inside the zip after extracting, or run `Get-AuthenticodeSignature` on the installed `sembery.exe` and `sembery-gui.exe`.

The PFX and password are only used during the workflow run and the temporary PFX is deleted after signing. Never commit a PFX or password to the repository. For SignPath Foundation, replace the optional PFX steps with SignPath's GitHub Action and signing policy once approved; the rest of the packaging steps (zip, installer, checksums) stay the same.

## Mark-of-the-Web notes

- MOTW is an NTFS alternate data stream named `Zone.Identifier`; browsers add it to downloads. It is not embedded in the file bytes, so copying to non-NTFS media can drop it, and SHA-256 checksums still match the same bytes.
- Signing a file does not remove MOTW; SmartScreen can still warn on signed files with unknown file/publisher reputation, but signed apps show the verified publisher name.
- Microsoft Store installs are not subject to SmartScreen download warnings because Store packages are re-signed and carry Store trust.
- Enterprise environments may block "Run anyway" or distribute from trusted intranet locations; signing with a trusted certificate also makes allow-listing and policy management easier for them.

## What remains for Patrick

- Decide which signing path to pursue: SignPath Foundation application (free if approved; Foundation becomes publisher), a commercial OV certificate (add the two GitHub secrets to enable signing with no code change), Azure Artifact Signing (if eligible), or Microsoft Store submission.
- Until a trusted signature exists, expect first-download SmartScreen prompts for the unsigned installer/zip; this is a reputation/identity limitation, not an installer or code bug. The installer is per-user and UAC-free, and the in-app updater performs future updates from inside the app without re-downloading the installer.

## Sources checked (2026-12-16)

- Microsoft Learn — SmartScreen reputation for Windows app developers: <https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation>
- Microsoft Learn — Current status of Windows app distribution features: <https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/distribution-feature-status>
- SignPath Foundation — conditions for free open-source signing: <https://signpath.org/terms.html> and <https://signpath.org/>
- Inno Setup — downloads (7.1.1, October 2026) and command-line setup parameters: <https://jrsoftware.org/isdl.php>, <https://jrsoftware.org/inno-setup/documentation/topic_setupcmdline.htm>
