# Releasing the Sembery app

The application workspace (`apps/sembery/`) ships prebuilt Windows binaries and a per-user installer through GitHub Releases. v1.0.0, v1.1.0, v1.2.0 and v1.3.0 have been released through the tag-triggered workflow. Current workspace version: 1.4.0 (`apps/sembery/Cargo.toml`, `[workspace.package] version`; the crates inherit it), with release notes for 1.4.0, 1.3.0, 1.2.0, 1.1.0 and 1.0.0 in `apps/sembery/CHANGELOG.md`. v1.4.0 is the current release target, to be tagged after the v1.4.0 docs and final gates (fmt, clippy, tests, refreshed screenshots) are in place.

## What is already in place

- `apps/sembery/LICENSE-MIT` and `apps/sembery/LICENSE-APACHE` (dual licence, matching `license = "MIT OR Apache-2.0"` in the Cargo manifests).
- `.github/workflows/ci.yml`: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` on `windows-latest`.
- `.github/workflows/release.yml`: triggered by a `v*` tag. It builds `cargo build --release --locked -p pls-cli -p pls-gui`, optionally signs the executables, and packages `sembery-<tag>-windows-x86_64.zip` containing:
  - `sembery.exe` and `sembery-gui.exe`
  - `README.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE`
  - `SOUND-CREDITS.md` (the GUI sound credits, copied from `crates/pls-gui/assets/sounds/CREDITS.md`)
  - `examples/corporate_reputation/`

  It then downloads the pinned Inno Setup 7.1.1 installer from the official jrsoftware GitHub release (`https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe`), verifies its SHA-256 (`8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0`), silently installs it into a runner temp folder (`inno7`), and compiles `apps/sembery/installer/sembery.iss` with `/DAppVersion=<tag without v>` to produce `dist/sembery-v<version>-windows-x86_64-setup.exe`. The installer is per-user (`PrivilegesRequired=lowest`, `%LOCALAPPDATA%\Programs\Sembery`, no admin/UAC) with Start Menu shortcut, uninstaller and optional unchecked desktop shortcut, and includes both exes, `README.md`, `CHANGELOG.md`, both licences, `SOUND-CREDITS.md` and the full `examples/corporate_reputation` folder. The workflow optionally signs the setup exe, writes `SHA256SUMS.txt` with lower-case SHA-256 hashes for both the zip and the setup exe, and publishes the zip, setup exe and `SHA256SUMS.txt` to the GitHub Release with generated notes. The zip contents are unchanged from v1.2.0/v1.3.0 (the packaged `SOUND-CREDITS.md` is the 32-clip credits file).
- Optional Authenticode signing: two steps in `release.yml` are guarded by the job-level boolean `HAS_WINDOWS_SIGNING_CERT: ${{ secrets.WINDOWS_PFX_BASE64 != '' }}` with step condition `if: env.HAS_WINDOWS_SIGNING_CERT == 'true'` (GitHub Actions does not allow `secrets` directly in step `if` expressions), and use repository secrets `WINDOWS_PFX_BASE64` (base64-encoded `.pfx`) and `WINDOWS_PFX_PASSWORD`. Windows SDK `signtool.exe` signs `target/release/sembery.exe` and `target/release/sembery-gui.exe` before zipping/installer packaging, and `dist/*-setup.exe` afterward, using `/fd SHA256 /f pfx /p pwd /tr http://timestamp.digicert.com /td SHA256`; the temporary PFX is deleted. If the secret is absent, a notice step logs `WINDOWS_PFX_BASE64 is not configured; publishing unsigned binaries. See docs/CODE_SIGNING.md`. No certificate exists locally or in CI currently; no code changes are needed when an OV/EV PFX secret is added. Signing status, SmartScreen/Mark-of-the-Web behavior and signing-path options are documented in [`CODE_SIGNING.md`](CODE_SIGNING.md).

## Cutting a release (v1.4.0)

1. Make sure CI is green on the commit you want to release.
2. Confirm the version in `apps/sembery/Cargo.toml` (`[workspace.package] version`) is `1.4.0` and `apps/sembery/CHANGELOG.md` has the 1.4.0 notes.
3. Commit, then tag and push the tag:

   ```sh
   git tag v1.4.0
   git push origin v1.4.0
   ```

4. Watch the **Release** workflow. If `WINDOWS_PFX_BASE64` is not configured, confirm the unsigned-notice step logged its message. The release page gets `sembery-v1.4.0-windows-x86_64.zip`, `sembery-v1.4.0-windows-x86_64-setup.exe` and `SHA256SUMS.txt`.
5. Verify the release before announcing it:
   - Download both assets and `SHA256SUMS.txt` to a clean folder and check each SHA-256 against the file (`Get-FileHash -Algorithm SHA256 sembery-v1.4.0-windows-x86_64.zip` and `Get-FileHash -Algorithm SHA256 sembery-v1.4.0-windows-x86_64-setup.exe` in PowerShell; compare the lower-case hashes).
   - Confirm the zip contains both executables, `CHANGELOG.md`, `SOUND-CREDITS.md`, `README.md`, both licences and the example (unchanged from v1.2.0/v1.3.0). Run `sembery.exe --help`, `sembery-gui.exe --version` and `sembery-gui.exe --help`, then launch the GUI on the bundled example and check version 1.4.0 in Settings > About & updates (Auto-update checkbox, interval dropdown, Check now) and that no console window appears.
   - Run a silent install/uninstall check of the setup exe (≈8.98 MB) in a temp folder: `sembery-v1.4.0-windows-x86_64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=<temp>`. Confirm no admin/UAC prompt, the files (both exes, README, CHANGELOG, licences, SOUND-CREDITS.md, example) are installed, `sembery.exe --version` and `sembery-gui.exe --version` report 1.4.0, the HKCU uninstall entry shows DisplayName Sembery / DisplayVersion 1.4.0 / Publisher Sembery / InstallLocation, and the uninstaller (silently) removes the folder.
   - If signed: `signtool verify /pa /v sembery-v1.4.0-windows-x86_64-setup.exe` and verify the extracted/installed `sembery.exe` and `sembery-gui.exe` (also `Get-AuthenticodeSignature`); the zip itself is not signed and `signtool verify` on the zip is expected to fail. If unsigned (current default), expect SmartScreen prompts for first-time downloaders; see [`CODE_SIGNING.md`](CODE_SIGNING.md).

Workflow status: the release workflow has run successfully for v1.0.0, v1.1.0, v1.2.0 and v1.3.0. Since v1.4.0 it also compiles and publishes the per-user setup exe and writes checksums for both assets. v1.4.0 is the current target.

## GitHub limits and visibility caveats (verified 2026-12-16)

- Each release asset must be under **2 GiB**; a release can have up to **1000 assets**; there is no limit on total release size or bandwidth ([GitHub Docs: About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases)).
- Anyone with **read access** to a repository can view its releases; only people with **write access** can manage them ([About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases)). Releases of a **private** repository are therefore visible only to people with access to that repository.
- Creating a release from a workflow needs `permissions: contents: write` ([GitHub Docs: Workflow syntax, permissions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#permissions)).
- GitHub blocks files of **100 MiB or more** in a normal git push; release assets are the place for large binaries, not the repository ([GitHub Docs: About large files on GitHub](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github)).
- The main workspace repository stays private because it also contains operations notes and encrypted client data. Releases published from a private repository are only downloadable by people with read access; to give a wider audience downloadable binaries, publish the app from a separate **public** app repository (for example `sembery-app`, or a restored public `Sembery` repo once the website's place is decided) or make this workspace public only after stripping `operations/`, `data/` and internal docs. That choice belongs to the owner; see the proposal.
- The in-app update check and self-updater read `https://api.github.com/repos/berliandro/Sembery/releases/latest`, so new releases (including v1.4.0) must be published there (or the URL in `apps/sembery/crates/pls-gui/src/update.rs` updated) for the check to see them; verify the update check points at this repository before announcing a release.
- The in-app updater relies on release asset names: the Windows zip asset must start with `sembery-` and end with `-windows-x86_64.zip`, and the checksum file must be `SHA256SUMS.txt` with one hash line per asset. Keep those names in the workflow. Self-update starts from v1.4.0 onward; users of older versions need one manual v1.4.0 install (the portable zip or the per-user setup exe). Because release assets are unsigned by default, first downloads may show a SmartScreen prompt until signed and/or reputation builds; this is a distribution/reputation matter, not a workflow failure (see [`CODE_SIGNING.md`](CODE_SIGNING.md)).
