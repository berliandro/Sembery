# Releasing the Sembery app

The application workspace (`apps/sembery/`) is set up to ship prebuilt Windows binaries through GitHub Releases. Nothing has been pushed or released yet; these are the steps once the owner has chosen the GitHub repository.

## What is already in place

- `apps/sembery/LICENSE-MIT` and `apps/sembery/LICENSE-APACHE` (dual licence, matching `license = "MIT OR Apache-2.0"` in the Cargo manifests).
- `.github/workflows/ci.yml`: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` on `windows-latest`.
- `.github/workflows/release.yml`: triggered by a `v*` tag. It builds `cargo build --release --locked -p pls-cli -p pls-gui`, zips `sembery.exe`, `sembery-gui.exe`, the README and licences, writes `SHA256SUMS.txt` and publishes a GitHub Release with generated notes.

## Cutting a release

1. Make sure CI is green on the commit you want to release.
2. Update the version in `apps/sembery/Cargo.toml` (`[workspace.package] version`) if needed; the crates inherit it.
3. Commit, then tag and push the tag:

   ```sh
   git tag v0.1.0
   git push origin v0.1.0
   ```

4. Watch the **Release** workflow. The release page gets `sembery-v0.1.0-windows-x86_64.zip` and `SHA256SUMS.txt`.
5. Download the zip yourself, check the SHA-256 hash, and run both executables from a clean folder before telling the friend.

The workflow file has not run on GitHub yet (there is no remote for this workspace at the time of writing), so treat the first tag as a dry run.

## GitHub limits and visibility caveats (verified 2026-12-16)

- Each release asset must be under **2 GiB**; a release can have up to **1000 assets**; there is no limit on total release size or bandwidth ([GitHub Docs: About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases)).
- Anyone with **read access** to a repository can view its releases; only people with **write access** can manage them ([About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases)). Releases of a **private** repository are therefore visible only to people with access to that repository.
- Creating a release from a workflow needs `permissions: contents: write` ([GitHub Docs: Workflow syntax, permissions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#permissions)).
- GitHub blocks files of **100 MiB or more** in a normal git push; release assets are the place for large binaries, not the repository ([GitHub Docs: About large files on GitHub](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github)).
- The main workspace repository stays private because it also contains operations notes and encrypted client data. To give the friend (or the public) downloadable binaries, either publish the app from a separate **public** app repository (for example `sembery-app`, or a restored public `Sembery` repo once the website's place is decided) or make this workspace public only after stripping `operations/`, `data/` and internal docs. That choice belongs to the owner; see the proposal.
