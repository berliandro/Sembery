# 0002. Client-data encryption with age v1.4.0 keypair mode

- Status: Accepted 2026-12-16; updated per owner decision (two key pairs under `data/keys/` + one-click `.bat` wrappers); repository pushed public 2026-12-16
- Date: 2026-12-16
- Deciders: Patrick Norman Berliandro (owner); friend to be onboarded

## Context

Client datasets (questionnaire exports, spreadsheets, SPSS files, derived results) are confidential. They need to be stored in git so both owner and friend can work from any machine, without putting plaintext into git history or GitHub. Only two people need access today. The tool must work on Windows, handle arbitrary binary files, allow adding or removing a person later, and be usable by a non-technical friend.

## Decision

Use **age v1.4.0 or newer in keypair mode directly** for whole-file encryption, with **two recipients (one key pair for Patrick, one for the friend)**:

- Public keys are committed under `data/keys/`: `patrick.pub` and `friend.pub` (one `age1pq1...` key per file). Each `.age` file under `data/clients/` is encrypted to **all** `*.pub` keys in `data/keys/`.
- Private keys never enter the repository. Each person's private key lives outside the repo at `~/.config/sembery/age.key`. Patrick's key was generated 2026-12-16; the friend's key pair was generated the same day as an offline handoff copy at `%USERPROFILE%\.config\sembery\friend-handoff\age.key` on the owner's computer, to be delivered privately to the friend, placed at `%USERPROFILE%\.config\sembery\age.key` on the friend's computer, and deleted from the owner's computer afterwards.
- `data/scripts/encrypt-data.ps1` reads every `data/keys/*.pub` and encrypts each file in `data/plaintext/` to all of them, writing `data/clients/<same relative path>.age`. Plaintext working files live in `data/plaintext/` (git-ignored). Only `.age` files are committed.
- `data/scripts/decrypt-data.ps1` restores plaintext locally with the user's private key (override with `-IdentityFile` or `SEMBERY_AGE_KEY`).
- **One-click wrappers** in the repository root: `encrypt.bat` and `decrypt.bat`. They keep their console window open with a clear result line, and `decrypt.bat` supplies the private-key path silently (default `%USERPROFILE%\.config\sembery\age.key`, overridable with `SEMBERY_KEY`), so the friend only double-clicks.
- `data/scripts/rotate-recipients.ps1` re-encrypts every `.age` file to the current `data/keys/*.pub` set after a key is added, replaced or removed.
- age v1.4.0 defaults to post-quantum keys (`age1pq1...`, `mlkem768x25519`). Everyone on the team must use age v1.4.0 or newer; scripts refuse older versions.
- `.githooks/pre-commit` blocks plaintext under `data/plaintext/`, non-`.age` files in `data/clients/`, anything other than valid single-line public `*.pub` keys (and the README) in `data/keys/`, key files such as `*.key`, and any staged text containing an age private-key prefix.

## Consequences

- Both recipients can decrypt immediately with their own private key; neither needs the other's private key.
- Replacing or adding a key requires editing `data/keys/*.pub` and one run of `rotate-recipients.ps1`.
- Removing someone works by deleting their `.pub` file and rotating; old git history and any copies they already decrypted remain readable to them, so a compromised key also means assessing disclosure.
- Whole-file encryption means every change stores a new encrypted blob; keep source files reasonably small (GitHub blocks files of 100 MiB or more in normal pushes).
- The repository was pushed to the **public** GitHub repo `berliandro/Sembery` on 2026-12-16, so encrypted `.age` blobs and public keys are publicly visible (ciphertext only; paths/client codes are public metadata). Plaintext and private keys still never enter git. Moving `data/` to its own private repository later would also hide metadata and only changes where the folder lives; the age workflow stays the same.

## Alternatives considered

- **git-crypt** — transparent git filters with one shared symmetric key; no supported key rotation or revocation, does not encrypt file names/metadata, and its own README says it is not the best tool for encrypting most or all of a repository.
- **git-secret** — GPG-based bash tool; last release v0.5.0 in June 2022 and requires GPG keyring management on Windows.
- **SOPS + age** — strong for structured config/secrets with partial value encryption, cloud KMS integration and `updatekeys`/`rotate`. For arbitrary client binaries it adds a file-format layer without a benefit the two-person team needs; it remains an option if the business later stores API credentials in git.
- **Single-recipient / recipients.txt file** — the first scaffold used one recipient list file and only the owner key; superseded by this decision (two key pairs in `data/keys/` plus wrappers).
- **Separate private data repository immediately** — cleaner access separation and hides public metadata, but an extra remote to manage; kept as the documented option if the business wants non-public storage or more collaborators.

## Evidence

See [`docs/REORG-PROPOSAL.md`](../../docs/REORG-PROPOSAL.md) sections "Encrypted git options", the 2026-12-16 addendum and "Sources", and the runbook in [`data/README.md`](../../data/README.md).
