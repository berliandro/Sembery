# 0001. Five-workspace monorepo layout

- Status: Accepted 2026-12-16; pushed to public `master` the same day
- Date: 2026-12-16
- Deciders: Patrick Norman Berliandro (owner); proposal prepared by the project-organization session

## Context

Sembery is turning from a single Rust project into a service business run by two people (owner + friend). The local folder mixed the app with its example data and internal docs, had no git repository, and the only GitHub repository named `Sembery` was a public marketing website served by GitHub Pages. Three needs had to be met at once: clean separation between people, room for a future website, and a Rust app that can be released on GitHub on its own without exposing internal notes or client data.

## Decision

One repository (public on GitHub since 2026-12-16; only ciphertext and public keys for client data) with five top-level workspaces:

- `apps/sembery/` — the Rust application as a self-contained Cargo workspace (virtual manifest, `crates/pls-core`, `pls-io`, `pls-cli`, `pls-gui`, `examples/corporate_reputation/`, `screenshots/`, licences).
- `operations/` — owner + friend working space (intake, SOPs, templates, notes, shared docs).
- `website/` — future marketing/service site.
- `foundation/` — product, design, parity/porting docs, research, ideas, ADRs.
- `data/` — encrypted client data plus scripts; plaintext and keys stay out of git.

Repo-level material that does not belong to a workspace lives in `docs/`, `.github/workflows/`, `.githooks/` and the root `README.md`. CI and release workflows run with `working-directory: apps/sembery`, so the app can later be split into its own repository by moving one folder.

## Consequences

- Cargo commands run from `apps/sembery/`; root-level scripts and docs point there.
- The app's example dataset moved from root `data/` and `projects/` to `apps/sembery/examples/corporate_reputation/`. Root `data/` is reserved for real client data only.
- The target directory moved to `apps/sembery/target/` and stays ignored.
- The website stays separate for now: the existing public `berliandro/Sembery` repository was not touched.

## Alternatives considered

- **Keep a flat repo with a root Cargo workspace** — rejected because it keeps app build files mixed with business workspaces and makes a later split harder.
- **Separate repositories per workspace** — rejected for now: a 2-person team would carry five remotes and cross-repo coordination for documents that are still taking shape. The layout keeps that split cheap later (especially `data/`).
- **Put the app in the existing public `Sembery` repository** — rejected: that repo is a public website; internal operations and client data must not live there.

## Evidence

See [`docs/REORG-PROPOSAL.md`](../../docs/REORG-PROPOSAL.md) sections "Monorepo layout" and "Sources".
