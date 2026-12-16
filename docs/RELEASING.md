# Releasing the Sembery app

The application workspace (`apps/sembery/`) ships prebuilt Windows binaries through GitHub Releases. v1.0.0, v1.1.0 and v1.2.0 have been released through the tag-triggered workflow. Current workspace version: 1.3.0 (`apps/sembery/Cargo.toml`, `[workspace.package] version`; the crates inherit it), with release notes for 1.3.0, 1.2.0, 1.1.0 and 1.0.0 in `apps/sembery/CHANGELOG.md`. v1.3.0 is the current release target, to be tagged after the v1.3.0 docs and final gates (fmt, clippy, tests, refreshed screenshots) are in place.

## What is already in place

- `apps/sembery/LICENSE-MIT` and `apps/sembery/LICENSE-APACHE` (dual licence, matching `license = "MIT OR Apache-2.0"` in the Cargo manifests).
- `.github/workflows/ci.yml`: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` on `windows-latest`.
- `.github/workflows/release.yml`: triggered by a `v*` tag. It builds `cargo build --release --locked -p pls-cli -p pls-gui` and packages `sembery-<tag>-windows-x86_64.zip` containing:
  - `sembery.exe` and `sembery-gui.exe`
  - `README.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE`
  - `SOUND-CREDITS.md` (the GUI sound credits, copied from `crates/pls-gui/assets/sounds/CREDITS.md`)
  - `examples/corporate_reputation/`

  It also writes `SHA256SUMS.txt` and publishes a GitHub Release with generated notes. The zip contents are unchanged from v1.2.0 (the packaged `SOUND-CREDITS.md` is the v1.3.0 32-clip credits file).

## Cutting a release (v1.3.0)

1. Make sure CI is green on the commit you want to release.
2. Confirm the version in `apps/sembery/Cargo.toml` (`[workspace.package] version`) is `1.3.0` and `apps/sembery/CHANGELOG.md` has the 1.3.0 notes.
3. Commit, then tag and push the tag:

   ```sh
   git tag v1.3.0
   git push origin v1.3.0
   ```

4. Watch the **Release** workflow. The release page gets `sembery-v1.3.0-windows-x86_64.zip` and `SHA256SUMS.txt`.
5. Verify the release before announcing it: download the zip to a clean folder and check its SHA-256 against `SHA256SUMS.txt` (for example `Get-FileHash -Algorithm SHA256 sembery-v1.3.0-windows-x86_64.zip` in PowerShell; compare the lower-case hash). Confirm the zip contains both executables, `CHANGELOG.md`, `SOUND-CREDITS.md`, `README.md`, both licences and the example (unchanged from v1.2.0). Run `sembery.exe --help`, `sembery-gui.exe --version` and `sembery-gui.exe --help`, then launch the GUI on the bundled example and check version 1.3.0 in Settings > About & updates and that no console window appears.

Workflow status: the release workflow has run successfully for v1.0.0, v1.1.0 and v1.2.0. Since v1.2.0 the workflow also packages `CHANGELOG.md` and `SOUND-CREDITS.md` in the zip. v1.3.0 is the current target; its zip contents are unchanged from v1.2.0.

## GitHub limits and visibility caveats (verified 2026-12-16)

- Each release asset must be under **2 GiB**; a release can have up to **1000 assets**; there is no limit on total release size or bandwidth ([GitHub Docs: About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases)).
- Anyone with **read access** to a repository can view its releases; only people with **write access** can manage them ([About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases)). Releases of a **private** repository are therefore visible only to people with access to that repository.
- Creating a release from a workflow needs `permissions: contents: write` ([GitHub Docs: Workflow syntax, permissions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#permissions)).
- GitHub blocks files of **100 MiB or more** in a normal git push; release assets are the place for large binaries, not the repository ([GitHub Docs: About large files on GitHub](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github)).
- The main workspace repository stays private because it also contains operations notes and encrypted client data. Releases published from a private repository are only downloadable by people with read access; to give a wider audience downloadable binaries, publish the app from a separate **public** app repository (for example `sembery-app`, or a restored public `Sembery` repo once the website's place is decided) or make this workspace public only after stripping `operations/`, `data/` and internal docs. That choice belongs to the owner; see the proposal.
- The in-app update check reads `https://api.github.com/repos/berliandro/Sembery/releases/latest`, so new releases (including v1.3.0) must be published there (or the URL in `apps/sembery/crates/pls-gui/src/update.rs` updated) for the check to see them; verify the update check points at this repository before announcing a release.
