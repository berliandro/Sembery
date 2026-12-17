# Invite-gated distribution (Phase 1)

Phase 1 ships Sembery to an invite-only group (Patrick, Jeremy and a few others). Public release assets no longer contain a runnable app without a valid invite key. Paid public release, EULA and legal terms are Phase 2.

## What is in a Phase 1 release

Each `v1.5.0+` GitHub Release publishes exactly these assets:

- `sembery-v<version>-windows-x86_64-setup.exe` — a small per-user Inno Setup installer. It contains **no app binaries**; only `sembery-gate.exe` (activation/decryption helper) and the wizard script.
- `sembery-pack-v<version>-windows-x86_64.enc` — the app payload (executables, docs, example project) encrypted with ChaCha20-Poly1305.
- `keyring.json` — a public, Ed25519-signed file containing the version, encrypted pack file name/SHA-256, and one X25519 key envelope per active recipient.
- `SHA256SUMS.txt` — checksums for the three files above.

There is **no plain zip, no plain installer payload and no standalone exe**. The public repository still contains source code under its existing open-source licence (`MIT OR Apache-2.0`); this mechanism gates ready-to-run release artifacts, not source builds. Source/legal restrictions belong to Phase 2.

Historical v1.0.0–v1.4.0 plain release assets were removed from GitHub Releases (kept in a private backup outside the repo) so the public releases page no longer offers usable binaries.

## How activation works

1. The user runs the installer. The **Activation** wizard page asks for an invite key (format `SMBR-XXXX-XXXX-...`, 160 bits of entropy).
2. The installer runs `sembery-gate check`, which downloads `keyring.json` from `https://github.com/berliandro/Sembery/releases/latest/download/keyring.json`, verifies its Ed25519 signature with the public key embedded in the binary (`distribution/keyring_public.txt`), derives the recipient's X25519 public key/id from the invite key, finds its envelope, and unwraps the per-version pack key (X25519 ECDH + HKDF-SHA256 + ChaCha20-Poly1305).
3. On Install, `sembery-gate unlock` repeats verification, downloads the `.enc` pack from the same latest-release base, checks its SHA-256 against the **signed** keyring value, decrypts the zip in memory and extracts it into `{app}` (`%LOCALAPPDATA%\Programs\Sembery` by default, `PrivilegesRequired=lowest`, no admin/UAC).
4. The invite key is stored DPAPI-protected for the current Windows user in `%APPDATA%\Sembery\invite.dat` so the in-app updater can unlock future gated packs. The installer deletes temporary key files.
5. Invalid, unknown or revoked keys fail with a message and abort before installing anything. To test silently, pass `/KEYFILE=<path>` or `/KEY=<invite-key>` to setup.

The in-app updater works the same way for future releases: it reads the latest release's `keyring.json` asset URL, verifies the keyring, unwraps the pack key with the saved invite key, downloads the `.enc` asset, verifies SHA-256 against the signed keyring, decrypts and stages it, then swaps/relaunches on one click. If a key has been revoked, updates fail with "This copy is not authorized for updates".

## Honest threat model and limits

- **Revocation**: removing a recipient from `distribution/recipients.json` and replacing `keyring.json` on the latest release prevents new installs/unlocks and future in-app updates immediately. An already-installed copy is not remotely killed and keeps running offline; it has no phone-home kill switch. If stronger remote disable is required, add a signed online check in Phase 2.
- **One key can be shared**: any holder of a valid invite key can install on other PCs and could share the key. Keys are per-person for revocation/accounting, not DRM.
- **Source code is public**: a developer can clone the public repository and build from source (the existing licence permits it). True source protection/licensing is Phase 2.
- **Keyring freshness**: the installer/updater always fetches the live keyring from the latest GitHub Release, so revocation/issuance updates take effect without rebuilding the installer. There is no embedded offline keyring fallback; activation requires internet access.
- **Compromise of the master secret**: the master derives the signing key and per-version pack keys. If leaked, an attacker could sign a fake keyring or decrypt packs. Keep the local copy and GitHub secret safe; if compromised, generate a new master, update the embedded public key, publish a new release and reissue all keys (old keys cannot be revoked from old packs since old packs remain public assets).
- **Old plain installs**: v1.4.0 and older builds have no keyring/crypto code and cannot self-update to v1.5.0. Users need one manual install with the new gated installer and a key.

## Cryptographic design

Implemented in `apps/sembery/crates/pls-dist`:

- Master secret: 32 random bytes, base64 or hex. Stored outside the repo (`C:\Users\nberl\.sembery-distribution\master.key` locally) and in the GitHub Actions secret `SEMBERY_PACK_MASTER`.
- HKDF-SHA256 (salt `sembery-v1`) derives:
  - `keyring-signing-ed25519` → Ed25519 signing seed; verifying key embedded in `pls-dist` and committed at `distribution/keyring_public.txt`.
  - `pack-v1:<version>` → per-version 32-byte pack key.
- Invite key: 20 random bytes encoded in Crockford base32 as 8 groups of 4 (`SMBR-...`). Normalization accepts lowercase, spaces/hyphens, and maps I/L→1, O→0. The X25519 secret is HKDF-SHA256(seed, salt `sembery-invite-v1`, info `x25519-secret`); recipient id is the first 8 bytes of SHA-256(public key) as 16 hex chars.
- Keyring envelope (per active recipient): random ephemeral X25519 keypair; `wrap_key = HKDF-SHA256(ikm=ECDH(ephemeral_secret, recipient_public), salt=recipient_public, info=pack-key-wrap-v1|<version>|<id>)`; pack key encrypted with ChaCha20-Poly1305 (12-byte nonce, AAD `sembery-pack-key-v1|<version>|<id>`); entry stores `id`, `ephemeral_public_key`, `nonce`, `wrapped_key` (all base64).
- Keyring signature: Ed25519 over canonical JSON of `{format, version, pack_asset, pack_sha256, entries}`; signature stored base64. Verification always happens before unwrapping; the pack SHA-256 is covered by the signature.
- App pack: `SEMBERY-PACK-V1` magic + 12-byte nonce + ChaCha20-Poly1305 ciphertext of the payload zip, AAD `sembery-pack-v1|<version>`. Extraction uses `enclosed_name`/normal-components-only path checks, 350 MB cap, and requires `sembery.exe`/`sembery-gui.exe`.
- Invite key storage: Windows DPAPI (`CryptProtectData`, current-user scope, UI forbidden) at `%APPDATA%\Sembery\invite.dat`.

## Maintainer files (do not commit secrets)

- Local master key: `C:\Users\nberl\.sembery-distribution\master.key` (32 bytes base64). Also set as GitHub Actions secret `SEMBERY_PACK_MASTER` (already configured). Back it up somewhere safe; without it you cannot build keyrings or packs.
- Local invite key ledger: `C:\Users\nberl\.sembery-distribution\invite-keys.json` (issued labels, ids, plaintext invite keys). Never commit this or send keys in public channels; send each key privately.
- Public recipient list: `apps/sembery/distribution/recipients.json` (labels, ids, public keys; safe to commit/public).
- Embedded public key: `apps/sembery/distribution/keyring_public.txt` (safe to commit; changing it requires updating `pls-dist` and shipping a new release).

Initial recipients already issued in this pass: `patrick` (`ba4446fd8f8d34be`), `jeremy` (`04d906295c857edf`), `guest-1` (`eb8267e0721155f5`). Their invite keys are in the local private ledger above, not in the repository or release assets.

## Issuing and revoking keys

Build the tool once:

```powershell
cd apps\sembery
cargo build --release -p sembery-gate
$gate = "target\release\sembery-gate.exe"
$private = "C:\Users\nberl\.sembery-distribution\invite-keys.json"
$master = "C:\Users\nberl\.sembery-distribution\master.key"
```

### Issue a new key

```powershell
& $gate issue --label alice --recipients distribution\recipients.json --private-file $private
```

This adds Alice's public key to `distribution/recipients.json`, saves the private invite key to `$private`, and prints the invite key once. Send it privately (it is also stored in `$private`).

Then rotate the live keyring for the current release so the new recipient can install immediately:

```powershell
# Use the pack asset name and hash from the latest release
$version = "1.10.1"
$asset = "sembery-pack-v$version-windows-x86_64.enc"
$sha = (gh release download "v$version" --repo berliandro/Sembery --pattern SHA256SUMS.txt --dir $env:TEMP --clobber; (Get-Content "$env:TEMP\SHA256SUMS.txt" | Where-Object { $_ -match [regex]::Escape($asset) }) -split '\s+')[0]
& $gate keyring --version $version --pack-asset $asset --pack-sha256 $sha --recipients distribution\recipients.json --out distribution\keyring.json --master-file $master
gh release upload "v$version" distribution\keyring.json --repo berliandro/Sembery --clobber
git add distribution/recipients.json distribution/keyring.json; git commit -m "distribution: add invite for alice"; git push
```

The installed app's update check and any installer fetch the latest release's `keyring.json`, so no new installer build is needed.

### Revoke a key

```powershell
& $gate revoke --label alice --recipients distribution\recipients.json --private-file $private
```

Removes Alice's entry from `recipients.json` and the local ledger. Regenerate and upload `keyring.json` with the same commands above (without the new key step) and commit/push. Revoked keys fail `check`, `unlock` and in-app updates from then on. (Already-installed copies keep running offline.)

### Check who can activate

`distribution/recipients.json` is the public allow-list. `distribution/keyring.json` is the signed live artifact; upload it with `--clobber` after every issue/revoke. The GitHub Actions release workflow regenerates both the encrypted pack and keyring from `recipients.json` on each new tag.

## Releasing a new gated version

1. Bump `version` in `apps/sembery/Cargo.toml`, update `CHANGELOG.md`, docs and tests.
2. Ensure the `SEMBERY_PACK_MASTER` secret exists in GitHub (it does for this repo).
3. Commit/push master, tag `vX.Y.Z`, push the tag. The Release workflow:
   - builds `sembery`, `sembery-gui` and `sembery-gate`;
   - optionally signs all executables if `WINDOWS_PFX_BASE64` is configured (see `CODE_SIGNING.md`);
   - zips the payload in `dist/` (not published), encrypts it with `sembery-gate pack`, signs `keyring.json` with `sembery-gate keyring` using current `recipients.json`;
   - builds the gated Inno Setup installer containing only `sembery-gate.exe` and the wizard script;
   - publishes the setup exe, encrypted pack, `keyring.json` and `SHA256SUMS.txt` (never the plain payload zip).
4. Verify assets and hash as described in `RELEASING.md`, then test with one invite key.

## Rotating the master secret

If the master leaks: generate a new 32-byte random master, update `C:\Users\nberl\.sembery-distribution\master.key` and the `SEMBERY_PACK_MASTER` GitHub secret, derive the new public key (the gate's `keyring` command embeds a compile-time public key in `pls-dist/src/lib.rs` via `distribution/keyring_public.txt`; update that file, rebuild/release, and reissue all invite keys with `issue`). Old encrypted packs cannot be revoked because they remain public assets, so treat the master as the root of trust.

## Quick local test commands

```powershell
# Build gate, then check a key against a local keyring/pack without GitHub
$env:SEMBERY_KEYRING_URL = "file:///C:/path/to/keyring.json"
$env:SEMBERY_RELEASE_BASE = "file:///C:/path/to"
& $gate check --key-file C:\path\to\invite.txt
& $gate unlock --key-file C:\path\to\invite.txt --target C:\Temp\sembery-test
```

Silent installer test (uses env overrides if you want local files):

```powershell
.\dist\sembery-v1.10.1-windows-x86_64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /KEYFILE=C:\path\to\invite.txt /DIR=C:\Temp\sembery-install
```
