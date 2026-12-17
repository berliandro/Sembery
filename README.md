# Sembery workspace

Sembery is a service business that processes questionnaire and statistics data for college students using the Sembery app (PLS-SEM / CB-SEM in Rust) and the landing site at **https://berliandro.github.io/Sembery/**.

This repository (public: https://github.com/berliandro/Sembery) is the workspace for the business. It is split into five clearly separated workspaces so the owner and the friend can work side by side without stepping on each other, and so the application can be released on GitHub.

**This repository is public.** Never commit plaintext client data, private keys or `.env` files. Client data is stored only as encrypted `.age` files; see [Client data in one minute](#client-data-in-one-minute).

## Workspaces

| Workspace | Folder | For whom / what it holds |
| --- | --- | --- |
| Application | [`apps/sembery/`](apps/sembery/) | The Rust app: `pls-core`, `pls-io`, `pls-cli` (binary `sembery`) and `pls-gui` (binary `sembery-gui`). Self-contained Cargo workspace with its own README, licences, example project and screenshots. |
| Operations | [`operations/`](operations/) | Owner + friend internal working space: client intake, SOPs, processing notes, message/processing templates, shared docs. |
| Website | [`website/`](website/) | Landing site source (`website/site/`), publish script and content plan. Published to GitHub Pages from the repository root. |
| Foundation | [`foundation/`](foundation/) | Ideas, research, product/design/parity/porting docs and architecture decision records (ADRs). |
| Data | [`data/`](data/) | Real client data in age keypair mode. Public keys in `data/keys/*.pub` and encrypted `.age` files in `data/clients/` are committed; plaintext (`data/plaintext/`) and private keys stay out of git. |

Repo-level documents live in [`docs/`](docs/); start with the [reorganisation proposal](docs/REORG-PROPOSAL.md) and the [releasing guide](docs/RELEASING.md).

## Quick start (app)

Run Cargo inside the application workspace:

```sh
cd apps/sembery
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p pls-cli -- run --project examples/corporate_reputation/project.json
```

CI runs those checks on pushes and pull requests ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)). Releases are cut by pushing a `v*` tag ([`.github/workflows/release.yml`](.github/workflows/release.yml)); see [docs/RELEASING.md](docs/RELEASING.md).

## Client data in one minute

- Never commit plaintext client data or private keys. `data/plaintext/` and `*.key` are git-ignored, and `.githooks/pre-commit` blocks accidents.
- age **keypair mode** with two recipients: one key pair for Patrick (`data/keys/patrick.pub`), one for the friend (`data/keys/friend.pub`). Public keys are committed; private keys live at `~/.config/sembery/age.key` on each person's computer and never enter git.
- Encrypt with `data/scripts/encrypt-data.ps1` (or double-click `encrypt.bat`), then commit only the resulting `data/clients/**/*.age`. Decrypt locally with `data/scripts/decrypt-data.ps1` (or double-click `decrypt.bat`) using your own private key.
- Non-technical use: double-click **`encrypt.bat`** or **`decrypt.bat`** in the repository root. `decrypt.bat` supplies the private-key path silently.
- Enable the commit guard once per clone: `git config core.hooksPath .githooks`. Full runbook: [`data/README.md`](data/README.md).

**Because this repository is public:** encrypted `.age` files under `data/clients/` are visible as ciphertext (safe without keys, but file paths and client codes are public metadata), public keys under `data/keys/` are meant to be visible, and plaintext or private keys must never be committed. The pre-commit hook blocks accidents.

## Team / internal flow (not customer-facing)

This is how the business runs a job behind the scenes; it is documented in [`operations/`](operations/) and is deliberately not shown as-is on the public landing page.

1. **Client intake** — first contact, scope, quote and client code (`C-YYYY-NNN`): [`operations/sops/01-client-intake.md`](operations/sops/01-client-intake.md), [`operations/intake/`](operations/intake/).
2. **Data handoff, encrypted with age** — client files go into local-only `data/plaintext/<client-code>/`, are encrypted to both public keys in `data/keys/` with `encrypt.bat` / `data/scripts/encrypt-data.ps1`, and only the resulting `.age` files under `data/clients/` are committed: [`operations/sops/02-data-handoff-and-storage.md`](operations/sops/02-data-handoff-and-storage.md), [`data/README.md`](data/README.md).
3. **Processing in the Sembery app** — the analyst builds the project (`project.json`), runs estimates, bootstrap and reports with the CLI or GUI from `apps/sembery/`, and records every decision in the client's processing notes: [`operations/sops/03-processing-with-sembery.md`](operations/sops/03-processing-with-sembery.md).
4. **Report** — results and exported report files (Word, Excel, HTML, Markdown) are checked against the processing notes and re-encrypted with the project folder.
5. **Delivery** — report delivered, payment settled, retention choice recorded and the pipeline row closed: [`operations/sops/04-report-delivery-and-offboarding.md`](operations/sops/04-report-delivery-and-offboarding.md).

## Website

The landing site lives in [`website/site/`](website/site/) (plain HTML/CSS/JS, no external dependencies). Run `./website/publish.ps1` to copy the built files to the repository root, where GitHub Pages serves them from `master /` at **https://berliandro.github.io/Sembery/**. The previous pre-reorg multi-page site was replaced and removed.

## Repository status (2026-12-18)

- Reorganised on branch `reorg/workspace-layout` and pushed to `master` on https://github.com/berliandro/Sembery.
- Application release: initial public release **v1.0.0** (historical plain releases v1.0.0–v1.4.0 removed from GitHub Releases in Phase 1); current invite-gated release **v1.10.1**, https://github.com/berliandro/Sembery/releases/tag/v1.10.1 (requires an invite key; see `docs/INVITE_DISTRIBUTION.md`; project/recovery/canvas notes in `docs/PROJECTS_AND_CANVAS.md`, toolbar research in `docs/TOOLBARS.md`, interaction map in `docs/INTERACTIONS.md`).
- Live website: **https://berliandro.github.io/Sembery/**.
- Remaining owner decisions are listed in [`docs/REORG-PROPOSAL.md`](docs/REORG-PROPOSAL.md).

## Licence

The application in `apps/sembery/` is dual-licensed under MIT or Apache-2.0 (see `apps/sembery/LICENSE-MIT` and `apps/sembery/LICENSE-APACHE`). Internal business documents and client data are not licensed for redistribution.
