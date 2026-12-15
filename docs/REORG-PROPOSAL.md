# Sembery reorganisation proposal and record

- Date: 2026-12-16
- Author: project-organization + product session (for Patrick Norman Berliandro)
- Status: **implemented and deployed 2026-12-16** to the public repo `berliandro/Sembery` (`master`), release `v1.0.0`, live website `https://berliandro.github.io/Sembery/`. This document keeps the original research and the two owner-decision addenda (§10 keypair mode + wrappers, §11 public deployment and new website).
- Branch: `main` = pre-reorganisation baseline (`2f116e8`); work branch `reorg/workspace-layout`

## 1. Short version

Sembery is now one **private** workspace repository with five top-level areas:

| Area | Folder | Why |
| --- | --- | --- |
| Application | `apps/sembery/` | The Rust app as its own Cargo workspace, ready to build, test and release on GitHub. |
| Operations | `operations/` | Owner + friend working space: intake, SOPs, templates, notes, shared reference. |
| Website | `website/` | Future marketing/service site, kept apart from the private workspace content. |
| Foundation | `foundation/` | Product, design, parity/porting docs, research, ideas and ADRs. |
| Data | `data/` | Real client data: encrypted `.age` files tracked in git, plaintext ignored, private keys outside the repo. |

Client data uses **age v1.4.0 keypair mode** (post-quantum keys): two recipients with one key pair each — public keys committed under `data/keys/` (`patrick.pub`, `friend.pub`), private keys never committed, a rotate script for changing recipients, and one-click `encrypt.bat` / `decrypt.bat` wrappers at the repo root for the non-technical friend. Full runbook: [`data/README.md`](../data/README.md).

## 2. Starting state found on disk

- The project folder was **not a git repository** (`git rev-parse` failed), so there was no branch or history to move. A baseline commit was created first, then the work branch.
- Top level held the Rust workspace (`Cargo.toml`, `crates/`), example data (`data/` with two CSVs of the public SmartPLS corporate-reputation dataset), saved example outputs (`projects/corporate_reputation/`), GUI verification screenshots (`screenshots/`), `craft-anything/smartpls.cany` research artifacts, four root docs and a 9.8 GB `target/`.
- GitHub already has a **public** repository `berliandro/Sembery` (default branch `master`, GitHub Pages at `https://berliandro.github.io/Sembery/`, last push 2026-12-08). It contains the Indonesian statistics-consulting marketing site (`build.mjs`, 18 static pages), not this Rust workspace. It was **not modified**.
- No client data and no private keys existed in the folder.
- Toolchain verified locally: git 2.55.0, cargo/rustc 1.100.0, Node v24.19.0, GitHub CLI authenticated as `berliandro`; age 1.4.0 installed via winget during this work.

## 3. Research and evidence (checked 2026-12-16)

### 3.1 Monorepo folder layout

What credible sources say:

- **Separate deployable apps from reusable packages and keep shared tooling at the root.** Nx's folder-structure guide describes flat vs grouped layouts (`apps/` for deployables, `packages/`/`libs/` for reusable pieces) and says the structure should follow ownership boundaries. Turborepo's "Structuring a repository" uses the same `apps/` + `packages/` convention. Sources: [Nx — Monorepo folder structure](https://nx.dev/docs/kb/folder-structure), [Nx — Folder structure decision](https://nx.dev/docs/concepts/decisions/folder-structure), [Turborepo — Structuring a repository](https://turborepo.dev/docs/crafting-your-repository/structuring-a-repository).
- **Rust: one virtual Cargo workspace, crates as siblings, one lockfile and one target directory at the workspace root.** The Cargo Book documents `[workspace] members` (including globs) and the shared target directory. Microsoft's Pragmatic Rust Guidelines M-CARGO-WORKSPACE says shared settings belong in the workspace `Cargo.toml`, inherited by member crates. A common large-workspace layout puts executables in `cmd/` or `apps/` and libraries in `crates/`. Sources: [The Cargo Book — Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), [Microsoft Pragmatic Rust Guidelines — Project](https://microsoft.github.io/rust-guidelines/guidelines/project), [Sylvain Kerkour — How to organize large Rust codebases](https://kerkour.com/rust-how-to-organize-large-workspaces).
- **Both of those conventions agree on the important part for Sembery:** the application should be a self-contained build unit, and non-code business material should not be mixed into it.

**Decision:** `apps/sembery/` is the self-contained Cargo workspace (virtual manifest, `crates/pls-core`, `pls-io`, `pls-cli`, `pls-gui`, `examples/`, `screenshots/`, README, licences). The other four business areas are top-level workspaces (`operations/`, `website/`, `foundation/`, `data/`). GitHub workflows stay at the repository root (`.github/workflows/`, the only place GitHub reads them) and run with `working-directory: apps/sembery`; the app can later be split into its own repository by moving one folder.

Why not one flat repo with the Cargo manifest at the root: it would keep app build files tangled with business folders, and moving the app out later would touch every path again. Why not five repositories right now: for two people, five remotes add coordination cost; the layout keeps a later split (especially for `data/`) cheap.

### 3.2 Encrypted git: git-crypt vs git-secret vs SOPS vs age

| Tool (latest verified release) | How it protects files | Key / access model | Rotation & removal | Windows fit | Fit for Sembery data |
| --- | --- | --- | --- | --- | --- |
| **git-crypt** (v0.8.0, 2025-09-24) | Transparent git clean/smudge filters; AES-256-CTR with synthetic IV; content encrypted in place while repo stays normal | One repository key; shared via GPG-added users or an exported symmetric key | README: **no support for revoking access or rotating the key**; no `del-gpg-user`; no symmetric rotation | Needs git-crypt binary; README warns unreliable with some GUIs (SourceTree, GitHub for Mac) | Weak: shared symmetric key, no rotation, and README itself says it is **not the best tool for encrypting most or all files in a repository** |
| **git-secret** (v0.5.0, 2022-06-05) | Bash tool; encrypts files to permitted users' PGP public keys | Each user's GPG key pair; keyring stored in repo | Remove person + re-encrypt; leak requires changing actual secrets | Requires bash + GPG on Windows; last release 2022 | Workable but stale and heavy on Windows (GPG keyring ops) |
| **SOPS** (v3.13.3, 2026-07-23) + age | Encrypts **values** in YAML/JSON/ENV/INI (and BINARY format); leaves keys readable for reviewable diffs; age/KMS/PGP backends | age recipients or cloud KMS; `.sops.yaml` creation rules | `updatekeys` (re-wrap data key) and `rotate` (new data key) commands | Single Go binary | Strong for config/secrets; for arbitrary client binaries (CSV/XLSX/SAV/DOCX) partial encryption gives no diff benefit and adds a format layer |
| **age** (v1.4.0, 2026-12-01) | Whole-file encryption to one or more recipient public keys; explicit keys, no config | Each person has their own key pair; public keys from `data/keys/*.pub`; private keys stay on each machine | Re-encrypt files to the new recipient list; per-file key wrapping | Single Go binary, `winget install FiloSottile.age` | **Best fit and chosen**: simplest two-person model, own keys, arbitrary files, scriptable rotation |

Details checked in primary sources:

- **git-crypt README** ([github.com/AGWA/git-crypt](https://github.com/AGWA/git-crypt)): Limitations section — does not encrypt file names, commit messages or lengths; does not hide whether files changed or are identical; no revoking previously granted access in either GPG or symmetric mode; files not compressible/delta-friendly; not best for encrypting most/all of a repository. Latest release from the GitHub API: 0.8.0 (2025-09-24).
- **git-secret README** ([github.com/sobolevn/git-secret](https://github.com/sobolevn/git-secret)): "bash tool which stores private data inside a git repo", PGP-based, `removeperson` + re-encrypt; latest release v0.5.0 (2022-06-05).
- **SOPS docs**: [age identities](https://getsops.io/docs/usage/identities/age/) (multiple recipients, key file locations), [key management](https://getsops.io/docs/usage/key-management/) (`updatekeys`, `rotate`), [README](https://github.com/getsops/sops) (formats incl. BINARY; CNCF project). Post-quantum age identity support was added in 2026 ([PR #2033](https://github.com/getsops/sops/pull/2033), [issue #2057](https://github.com/getsops/sops/issues/2057)), so SOPS was not rejected on PQ grounds; it lost on fit.
- **age README** ([github.com/FiloSottile/age](https://github.com/FiloSottile/age)): explicit keys, multiple recipients, no config options, Windows install `winget install FiloSottile.age`. **age v1.4.0** (released 2026-12-01, [release](https://github.com/FiloSottile/age/releases/tag/v1.4.0)) defaults `age-keygen` to **post-quantum keys** (`age1pq1...` recipients, post-quantum secret keys with the `AGE-SECRET-KEY-PQ-` prefix, header `mlkem768x25519`); v1.4.0 warns about legacy X25519 keys and future versions will block them. See [age and post-quantum cryptography](https://age-encryption.org/pq-warning). Verified locally with age 1.4.0: generated key prefix `age1pq1`, ciphertext header `age-encryption.org/v1 -> mlkem768x25519 ...`, round-trip encrypt/decrypt OK.

**Chosen: age v1.4.0 keypair mode directly, with two recipients (one key pair for Patrick, one for the friend) and whole-file encryption.**

- Each recipient has their own key pair. Private keys never enter the repository; public keys are committed as single-line files under `data/keys/` (`patrick.pub`, `friend.pub`).
- Every `.age` file is encrypted to every `data/keys/*.pub` at once, so either person decrypts with their own private key. Adding or replacing a recipient means adding/replacing a `.pub` file and running `data/scripts/rotate-recipients.ps1`. Removing them means deleting their `.pub` file and rotating again. (Rotation needs a private key that can still decrypt the old files — normally the owner's.)
- Non-technical use: root-level `encrypt.bat` and `decrypt.bat` wrappers. `decrypt.bat` supplies the private-key path silently (`%USERPROFILE%\.config\sembery\age.key`, overridable with `SEMBERY_KEY`), so the friend only double-clicks.
- Trade-offs accepted: no transparent git filter (scripts wrap `age`), whole file is re-encrypted on every change (fine for questionnaire-sized files), and **both people must run age ≥ 1.4.0** because the PQ recipient type is new. Scripts refuse older versions with an upgrade message.
- Why not git-crypt: one shared symmetric key shared out-of-band, no supported rotation/revocation, and its own README says it is unsuitable for encrypting most of a repository. Why not git-secret: GPG + bash dependency and no release since 2022. Why not SOPS: excellent for structured secrets, but the team has no structured config secret to version today; encrypting client binaries would just use its binary mode through a heavier tool. SOPS + age remains an option later for API keys in git.

#### Same private repo vs separate private data repo

| Option | Pros | Cons |
| --- | --- | --- |
| **Encrypted `data/` inside this private workspace (chosen now)** | One clone, one access list (owner + friend), scripts and ops docs next to the data, encrypted blobs are already safe if a repo is accidentally exposed | Every collaborator with repo access can clone the encrypted blobs (harmless without keys, but still ciphertext copies); repo grows with data; app releases and data share one repo |
| Separate private `sembery-data` repository | Stricter access split (only data workers get it), app workspace can be shared or opened more easily, easy to archive/hand over | One more remote to pull/push and administer; still needs the same age setup |

Keeping `data/` encrypted in the same private repo is the right starting point for two people. If more collaborators join or the client list grows, moving `data/` to its own private repository is a directory move; the age workflow and scripts are unchanged.

### 3.3 GitHub Releases as the desktop binary channel

Verified in [GitHub Docs — About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases) and [About large files on GitHub](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github):

- Up to **1000 release assets** per release; **each file under 2 GiB**; **no total release size or bandwidth limit**.
- **Anyone with read access** to a repository can view and download its releases; only people with write access can manage releases. So releases of a **private** repository are visible only to collaborators; for the friend and future users to download without repo access, the releases must live on a **public** repository.
- Normal git pushes are blocked for files **100 MiB or larger** (warning above 50 MiB). Binaries belong in Releases or a package registry, not in git history.
- Workflows need `permissions: contents: write` to create releases ([Workflow syntax — permissions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#permissions)).

Implication for Sembery: the Sembery GUI and CLI are small native executables, ideal release assets. This workspace must stay private (operations notes + client data), so public distribution needs a **public app repository** (recommended: a dedicated `sembery-app` repo, or the public `Sembery` name if the website moves) that carries `apps/sembery/`. Publishing releases from the private monorepo only helps the friend if the friend is a repo collaborator; it cannot serve the public. The added `.github/workflows/release.yml` builds a Windows zip plus `SHA256SUMS.txt` on `v*` tags, and `.github/workflows/ci.yml` runs fmt/clippy/test. Neither workflow has run on GitHub yet.

### 3.4 Sensitive client-data handling basics (applied)

- Plaintext is git-ignored (`data/plaintext/`, `data/tmp/`, `*.key`) and excluded by a tracked pre-commit guard (`.githooks/pre-commit`): blocks `data/plaintext/*`, non-`.age` files under `data/clients/`, anything other than single-line public `*.pub` keys (plus the README) in `data/keys/`, key-like files, `.env`, and any staged text containing an age private-key prefix.
- Private keys live only outside the repo at `~/.config/sembery/age.key` (owner key created and ACL-restricted on 2026-12-16; friend's bootstrap key waits in a handoff folder outside the repo until delivered privately). Backups must be offline; losing all recipient keys makes data unrecoverable.
- Only public keys are committed (`data/keys/*.pub`).
- Repository must be private and limited to owner + friend; client data is never pasted into `operations/` notes or issues.
- Removing a person or key stops future decryption only; they may still hold old clones, git history or decrypted copies. Git history persists — as git-crypt's README and SOPS' key-management docs both stress, rotation handles future files while exposure of a compromised key is a disclosure decision.
- CI does not need data keys: tests use only the public bundled example dataset; no client data in CI artifacts or logs.

## 4. Target tree (implemented)

```text
sembery/
├─ .github/workflows/
│  ├─ ci.yml                      # fmt, clippy, test in apps/sembery (Windows)
│  └─ release.yml                 # v* tag -> Windows zip + SHA256SUMS.txt -> GitHub Release
├─ .githooks/pre-commit           # blocks plaintext client data and private keys
├─ .gitattributes                 # *.age and binaries kept byte-exact
├─ .gitignore                     # target, data/plaintext, private keys, env, OS noise
├─ encrypt.bat                    # one-click wrapper: encrypt data/plaintext -> data/clients (*.age)
├─ decrypt.bat                    # one-click wrapper: decrypt with silent private-key path
├─ README.md                      # workspace map and quick start
├─ docs/
│  ├─ REORG-PROPOSAL.md           # this document
│  └─ RELEASING.md                # maintainer release steps and visibility caveats
├─ apps/
│  └─ sembery/                    # APPLICATION WORKSPACE (self-contained Cargo workspace)
│     ├─ Cargo.toml, Cargo.lock
│     ├─ README.md, LICENSE-MIT, LICENSE-APACHE
│     ├─ crates/ (pls-core, pls-io, pls-cli, pls-gui)
│     ├─ examples/corporate_reputation/   # public SmartPLS example: project.json, data/, saved outputs
│     ├─ screenshots/             # GUI verification captures
│     └─ target/                  # build cache, ignored by git (moved here from the old root)
├─ operations/                    # OWNER + FRIEND WORKING SPACE
│  ├─ intake/ (client-intake-form.md, pipeline.md)
│  ├─ sops/ (01-client-intake .. 04-report-delivery-and-offboarding)
│  ├─ templates/ (messages.md [ID/EN], data-request-checklist.md, processing-notes.md)
│  ├─ notes/ (dated internal notes)
│  └─ shared/ (roles-and-access.md, glossary.md)
├─ website/                       # WEBSITE WORKSPACE
│  ├─ README.md, content-plan.md
│  └─ site/                       # future site source (empty placeholder for now)
├─ foundation/                    # FOUNDATION WORKSPACE
│  ├─ product/PRODUCT.md
│  ├─ design/DESIGN.md
│  ├─ engineering/FEATURE_PARITY.md, PORTING.md
│  ├─ research/craft-anything/smartpls.cany/   # moved from craft-anything/smartpls.cany
│  ├─ adr/ (0000-template, 0001-workspace-layout, 0002-client-data-encryption)
│  └─ ideas/
└─ data/                          # CLIENT DATA WORKSPACE
   ├─ README.md                   # runbook: keypairs, encrypt/decrypt, wrappers, rotation, limits
   ├─ keys/                       # PUBLIC keys only (committed): patrick.pub, friend.pub, README.md
   ├─ clients/                    # committed encrypted files only (**/*.age)
   ├─ plaintext/                  # local-only working copies (git-ignored, created on demand)
   ├─ scripts/ (_common.ps1, encrypt-data.ps1, decrypt-data.ps1, rotate-recipients.ps1)
   └─ templates/README.md         # per-client folder convention (C-YYYY-NNN/{raw,working,project,report})
```

## 5. Migration performed

1. Wrote root `.gitignore` and initialised git (`main`), committing the untouched pre-reorganisation tree as baseline `2f116e8` (103 files; `target/` ignored).
2. Created branch `reorg/workspace-layout`.
3. Moved tracked files with `git mv` (so git records renames):
   - `crates/*`, `Cargo.toml`, `Cargo.lock`, `README.md`, `screenshots/` → `apps/sembery/`
   - `data/corporate_reputation*.csv`, `projects/corporate_reputation/*` → `apps/sembery/examples/corporate_reputation/` (data CSVs under its `data/`; generated outputs now live beside `project.json`)
   - `PRODUCT.md` → `foundation/product/`, `DESIGN.md` → `foundation/design/`, `FEATURE_PARITY.md` and `PORTING.md` → `foundation/engineering/`
   - `craft-anything/smartpls.cany/` → `foundation/research/craft-anything/smartpls.cany/`
   - Moved untracked `target/` (9.8 GB, ignored) → `apps/sembery/target/` so Cargo reuses the build cache.
4. Updated path references:
   - `apps/sembery/examples/corporate_reputation/project.json`: data path `../../data/corporate_reputation_smartpls.csv` → `data/corporate_reputation_smartpls.csv`.
   - `apps/sembery/crates/pls-cli/tests/reference.rs`: example path now `examples/corporate_reputation/project.json`.
   - `apps/sembery/README.md`: example paths, links to foundation docs, new install/release section, licence and example-data sections.
   - `foundation/engineering/PORTING.md` and `FEATURE_PARITY.md`: doc links, example paths (with "run from `apps/sembery/`"), screenshot and crate references.
5. Added application release scaffolding: `LICENSE-MIT`, `LICENSE-APACHE`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`.
6. Added the five-areas scaffolds: monorepo `README.md`, `operations/` (4 SOPs, intake form, pipeline, templates, roles/access, glossary), `website/` (README, content plan, placeholder), `foundation/` (README, ADRs 0001/0002, ideas, research README).
7. Installed age 1.4.0 and added the encryption/decryption/rotation scripts plus the pre-commit hook.
8. Committed the first reorganisation commit on `reorg/workspace-layout`. Nothing was pushed; no remote was added.
9. Applied the owner's decision (see Addendum §10): generated separate key pairs for Patrick and the friend, replaced `data/recipients.txt` with `data/keys/patrick.pub` + `data/keys/friend.pub` + README, updated scripts to read every `data/keys/*.pub`, added root `encrypt.bat` / `decrypt.bat`, updated hook, docs and tests, and committed a second commit on the same branch.

## 6. Verification

Run after the move, from `apps/sembery/`:

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | pass (exit 0) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass (exit 0) |
| `cargo test --workspace --locked` | pass: 62 `pls-core` unit tests, 15 `pls-io` tests, 1 reference integration test (published corporate-reputation values), 0 failures |
| `cargo run -p pls-cli --locked -- run --project examples/corporate_reputation/project.json` | pass; resolves example data via new relative path and reports SRMR 0.074 |

Encryption and guard tests:

| Check | Result |
| --- | --- |
| `encrypt-data.ps1` → `decrypt-data.ps1` round-trip on CSV and binary data | pass (byte-identical) |
| Keypair mode with both committed recipients (`patrick.pub` + `friend.pub`); owner key decrypts and friend handoff key decrypts | pass |
| `rotate-recipients.ps1`: remove friend key → rotate → friend key rejected, owner key still decrypts; add friend key back → rotate → friend decrypts again | pass |
| `encrypt.bat` and `decrypt.bat` double-click simulation (stdin closed): encrypt to 2 recipients, decrypt via default silent key path, decrypt with `SEMBERY_KEY` override (friend key), friendly error when key missing | pass |
| Default repo paths: `data/plaintext/` ignored by git, `data/keys/*.pub` tracked, only `data/clients/**/*.age` tracked; round-trip | pass |
| Guards: `.pub` file containing a private-key line rejected; keys dir with only `.key` file or no `.pub` files rejected; missing private key gives clear error | pass |
| `.githooks/pre-commit`: allows valid `data/keys/*.pub` + README + `.age`; blocks secret-bearing/bad `.pub`, `.key` file, plaintext file in `data/clients/`, text containing an age private-key prefix | pass |
| Private key locations (outside repository, never committed) | Patrick: `%USERPROFILE%\.config\sembery\age.key`; friend handoff: `%USERPROFILE%\.config\sembery\friend-handoff\age.key` (to deliver privately, then delete from Patrick's PC) |

Cleanup: all self-test files were created under the system temp folder or temporary `data/plaintext/_selftest` / `data/clients/_selftest` folders and deleted afterwards; no dummy or client data remains in `data/`.

Not verified here: GitHub Actions workflows have not executed on GitHub (no remote); the first tag push should be treated as a dry run.

## 7. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| New age PQ keys (`age1pq1...`) are unsupported by age < 1.4.0; friend might install an older package | Scripts check the version and refuse < 1.4.0 with upgrade instructions; data README states the requirement; pin "age v1.4.0 or newer" in friend onboarding. |
| Plaintext or a private key is committed by mistake | `.gitignore` plus `.githooks/pre-commit`; each clone must run `git config core.hooksPath .githooks` once. If pushed anyway: treat as disclosed, rotate keys, rewrite history — deleting in a later commit does not remove history. |
| A recipient loses their private key | Back up keys offline now; both recipients already exist, so either private key decrypts everything that was encrypted to both. If the friend's key is lost, replace `friend.pub` with a new key and rotate; Patrick's key still decrypts the old files. |
| Friend's bootstrap private key sits on Patrick's PC until handed over | Hand over privately, place at `%USERPROFILE%\.config\sembery\age.key` on the friend's PC, delete the handoff copy; optionally friend regenerates own key and replaces `friend.pub` + rotate. |
| Removing the friend/contractor does not recall old copies | Access removal = delete key + rotate; acknowledge history/copies; if a key leaked, rotate with a fresh key pair and assess disclosure. |
| Repository accidentally made public | Keep this workspace private; only the app goes to a public repo; root README and data README repeat the warning; release workflow is the only public-facing artefact. |
| GitHub 100 MiB file block on large client datasets | Keep per-file sizes small; split exports per client folder before encrypting; release assets are not for client data. |
| Workflows untested on GitHub | Add remote, push branch, confirm CI on first push, run a dry-run tag before telling the friend. |
| Existing public website repo confusion | Documented in `website/README.md` and here; `berliandro/Sembery` untouched; owner decides import vs separate. |

## 8. Needs owner confirmation

1. **GitHub repository for this workspace:** name and visibility. Recommendation: new **private** repo (for example `berliandro/sembery-workspace`) and add the friend as collaborator. Do **not** push this tree to the existing public `berliandro/Sembery` (website, Pages from `master` root).
2. **App release channel:** where the app code lives publicly. Recommendation: move/sync `apps/sembery/` into a dedicated public app repo (for example `berliandro/sembery-app` or reclaim the `Sembery` name once the website moves) so GitHub Releases are publicly downloadable by the friend and future users. The private workspace keeps a single source of truth until then.
3. **Website:** import the existing public site source into `website/site/` (keeping it public via its own repo/Actions), or keep it entirely in `berliandro/Sembery` and use `website/` only for the future rebuild? `website/` currently holds only a README, content plan and empty `site/` placeholder.
4. **Licence:** Cargo already declared `MIT OR Apache-2.0`; I added the two licence files with "Copyright (c) 2026 Patrick Norman Berliandro". Confirm the name/year and dual licence (or switch to MIT only).
5. **Friend onboarding / key handoff:** both public keys are already in `data/keys/`. Deliver the handoff private key at `%USERPROFILE%\.config\sembery\friend-handoff\age.key` to the friend privately; they install age ≥ 1.4.0 and save it as `%USERPROFILE%\.config\sembery\age.key` on their PC; then delete the handoff copy from Patrick's PC and confirm GitHub username for collaborator access. Optional for stronger separation: friend generates their own key, replaces `data/keys/friend.pub`, and Patrick runs `rotate-recipients.ps1`.
6. **Key backup:** owner should back up `%USERPROFILE%\.config\sembery\age.key` offline (password manager secure note / encrypted USB) before any real client data is encrypted.
7. **Data retention & consent wording:** how long to keep client data after delivery, and whether to use the consent wording in `operations/intake/client-intake-form.md`. Confirm whether to split `data/` into its own private repo before the first real client.
8. **Merge:** review branch `reorg/workspace-layout` and merge into `main` (or ask for changes).
9. **Service catalogue/prices:** operations templates use placeholders; website content plan assumes services (descriptive, PLS-SEM, CB-SEM, regression/PROCESS, report). Owner to confirm packages, prices and deposit terms.

## 9. Sources (all accessed 2026-12-16)

- Nx — Monorepo folder structure: https://nx.dev/docs/kb/folder-structure
- Nx — Folder structure decision: https://nx.dev/docs/concepts/decisions/folder-structure
- Turborepo — Structuring a repository: https://turborepo.dev/docs/crafting-your-repository/structuring-a-repository
- The Cargo Book — Workspaces: https://doc.rust-lang.org/cargo/reference/workspaces.html
- Microsoft Pragmatic Rust Guidelines — Project: https://microsoft.github.io/rust-guidelines/guidelines/project
- Sylvain Kerkour — How to organize large Rust codebases: https://kerkour.com/rust-how-to-organize-large-workspaces
- git-crypt README (Limitations, Security, Current Status): https://github.com/AGWA/git-crypt
- git-secret README: https://github.com/sobolevn/git-secret
- SOPS README: https://github.com/getsops/sops ; age identities: https://getsops.io/docs/usage/identities/age/ ; key management: https://getsops.io/docs/usage/key-management/
- SOPS post-quantum age support: https://github.com/getsops/sops/pull/2033 , https://github.com/getsops/sops/issues/2057
- age README: https://github.com/FiloSottile/age ; release v1.4.0: https://github.com/FiloSottile/age/releases/tag/v1.4.0 ; post-quantum note: https://age-encryption.org/pq-warning
- GitHub Docs — About releases: https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases
- GitHub Docs — About large files on GitHub: https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github
- GitHub Docs — Workflow syntax, permissions: https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#permissions
- GitHub Actions used (specific release tags checked via GitHub API): actions/checkout v7.0.1, actions-rust-lang/setup-rust-toolchain v2.0.1, softprops/action-gh-release v3.0.6
- Existing website repository: https://github.com/berliandro/Sembery (public, Pages at https://berliandro.github.io/Sembery/)


## 10. Addendum — owner decision 2026-12-16: two key pairs under `data/keys/` + one-click wrappers

After the first reorganisation commit, Patrick (relayed by THEPA) chose the stronger keypair setup with two recipients and simple Windows wrappers. Implemented on the same branch:

### 10.1 What changed

- **Two key pairs, two recipients.** Patrick's key pair stays at `%USERPROFILE%\.config\sembery\age.key`. A separate key pair for the friend was generated and placed outside the repo at `%USERPROFILE%\.config\sembery\friend-handoff\age.key` (ACL restricted to Patrick's account). Private keys are never committed; both are `age1pq1...` post-quantum keys from age v1.4.0.
- **Public keys moved to `data/keys/`.** `data/keys/patrick.pub` and `data/keys/friend.pub` each hold one public key; `data/keys/README.md` explains ownership, rules and rotation. `data/recipients.txt` was removed. `.gitignore` now allows `data/keys/*.pub` and ignores private/local files there (`data/keys/*.key`, `*.txt`, `private*`), plus `key-path.txt`.
- **Scripts read `data/keys/*.pub`.** `encrypt-data.ps1` and `rotate-recipients.ps1` pass every public key to age with repeated `-r` flags, so every `.age` file is encrypted to both recipients at once. `decrypt-data.ps1` needs only the local private key (default `~/.config/sembery/age.key`, or `-IdentityFile` / `SEMBERY_AGE_KEY`). Any malformed `.pub` (for example a file containing a private-key line) is rejected with a clear error.
- **One-click wrappers.** Repository-root `encrypt.bat` encrypts `data\plaintext\` to `data\clients\*.age` (creating `data\plaintext\` if missing); `decrypt.bat` decrypts `data\clients\*.age` into `data\plaintext\`, finding the key silently at `%USERPROFILE%\.config\sembery\age.key` (override with the `SEMBERY_KEY` environment variable). Both keep the console open with a clear Done/Failed line, so the friend only double-clicks after `git pull`.
- **Pre-commit hook updated.** Blocks anything in `data/keys/` other than `*.pub` (validated as exactly one `age1...` public key line) and the README; still blocks `data/plaintext/*`, non-`.age` files in `data/clients/`, key-like files and any staged text containing an age private-key prefix.
- **Docs and SOPs updated** across root `README.md`, `data/README.md`, `data/keys/README.md`, `foundation/adr/0002-client-data-encryption.md`, `operations/README.md`, `operations/shared/roles-and-access.md`, `operations/notes/2026-12-16-workspace-reorganisation.md` and SOPs 02–04.

### 10.2 Verification of the keypair mode and wrappers

| Check | Result |
| --- | --- |
| Encrypt with `-KeysDir data/keys` (both recipient keys) | pass — "2 file(s) encrypted with age 1.4.0 to 2 recipient(s)" |
| Decrypt using Patrick's private key | pass — CSV and binary byte-identical |
| Decrypt using the friend handoff private key | pass — binary byte-identical |
| Rotate to owner-only keys (friend removed); friend key decrypts | pass — friend rejected, owner still decrypts |
| Rotate back to both keys; friend key decrypts again | pass |
| Malformed `.pub` containing a private key / keys dir without `.pub` | pass — both rejected before running age |
| `encrypt.bat` simulated double-click (stdin closed) | pass — creates `.age` for 2 recipients, exit 0, "Done" line shown |
| `decrypt.bat` simulated double-click with default key | pass — round-trip identical, exit 0 |
| `decrypt.bat` with `SEMBERY_KEY` pointing at friend handoff key | pass — round-trip identical, exit 0 |
| `decrypt.bat` with missing key file | pass — friendly message with expected key path, exit 1, no plaintext written |
| Pre-commit hook on `data/keys/*.pub`, bad `.pub`, `.key` in `data/keys/`, plaintext in `data/clients/`, valid `.age` | pass — allows only valid keys/README/.age, blocks the rest |

All test files were created in temp dirs or temporary `data/plaintext/_selftest` / `data/clients/_selftest` folders and deleted afterwards; the tree contains no client data and no private keys.

### 10.3 Still needs owner action after this decision

- Hand the friend's private key file (`%USERPROFILE%\.config\sembery\friend-handoff\age.key`) to the friend privately, have them place it at `%USERPROFILE%\.config\sembery\age.key` on their computer along with installing age v1.4.0+ (`winget install FiloSottile.age`), then delete the handoff copy from Patrick's PC. (Optional: the friend can generate a fresh key on their own machine; replace `data/keys/friend.pub` with the new public key and run `data/scripts/rotate-recipients.ps1`.)
- Back up both private keys offline (Patrick's own key at minimum; the friend is responsible for their copy after handoff).
- Earlier open items (repository name/visibility, app release channel, website placement, licence confirmation, retention policy, merge) are unchanged.


## 11. Final deployment 2026-12-16: public repository, v1.0.0 release, new live website

After the keypair/wrapper addendum, the owner confirmed the existing public repository `berliandro/Sembery` should be used directly (no new private repository) and that the old pre-reorg multi-page website (the weak-model generated 18-page site) should be removed, not preserved. Final state:

- **Repository:** https://github.com/berliandro/Sembery (public, `master`). The reorganised five-workspace tree replaced the old website on `master`; the old site files/history were intentionally discarded per owner instruction. Nothing from the old site remains in the tree.
- **New website:** designed from scratch under `website/site/` (`index.html`, `styles.css`, `script.js`, `favicon.svg`, `404.html`, self-hosted `fonts/` Onest fetched fresh with Impeccable's font tool). Plain static HTML/CSS/JS, no external CDN or trackers, responsive, Indonesian copy, Material 3 palette from `foundation/design/DESIGN.md`. A full Impeccable pass removed kicker eyebrows, icon-tile card grids and decorative gradients, reworked services into editorial rows and steps into a connected sequence, added self-hosted Onest typography, themed selection/focus/scrollbars and a single hero-diagram draw animation; the Impeccable detector returns no findings. Nothing from the removed old website (copy, layout, styling, fonts or assets) was reused; consultation links currently go to GitHub Issues until the owner confirms a public email/WhatsApp channel. `website/publish.ps1` copies the built files to the repository root and adds `.nojekyll`; GitHub Pages (legacy build from `master /`) serves it at **https://berliandro.github.io/Sembery/**.
- **Application release:** workspace version bumped from 0.1.0 to **1.0.0** (`sembery --version` reports `sembery 1.0.0`); annotated tag `v1.0.0` pushed; GitHub Actions Release workflow builds the Windows CLI + GUI, packages the zip with README, licences and example project, writes `SHA256SUMS.txt` and publishes the GitHub Release at **https://github.com/berliandro/Sembery/releases/tag/v1.0.0**.
- **CI:** `.github/workflows/ci.yml` runs fmt, clippy and tests on `master` and pull requests.
- **Public-repository safety review before pushing:** tracked files contain no `data/plaintext/` files, no private keys (age private-key prefix scan), no `.env` files, no target/build output, and no real client data; `data/clients/` holds only `.gitkeep`, `data/keys/` holds only `patrick.pub`, `friend.pub` and README. The full git history was scanned the same way. Because the repo is public, docs were updated: encrypted `.age` blobs are safe ciphertext but file paths/client codes are public metadata, internal operations docs and research notes are now publicly visible, and private keys never appear.
- **Owner decisions still open after the push:** deliver the friend's handoff private key and delete the handoff copy; back up Patrick's private key offline; decide whether internal `operations/` and `foundation/research/` should stay public or move to a separate private repository; confirm licence holder/year; complete service catalogue/prices.
