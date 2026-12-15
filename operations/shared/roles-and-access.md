# Roles and access

| Responsibility | Owner (Patrick) | Friend |
| --- | --- | --- |
| Client first contact and quoting | decides / primary | only after owner agrees |
| Intake form and pipeline row | yes | yes |
| Data handling and encryption | yes | yes |
| Analysis and report | yes | yes |
| Second check before delivery | yes | yes |
| GitHub repository admin | yes | collaborator (repository is public; never commit client plaintext or keys) |
| Client-data age public key | added | to add (public key only) |
| Price changes / service scope | decides | suggests |

## Accounts and access checklist

- [x] Public GitHub repository `berliandro/Sembery` used; both people added as collaborators.
- [ ] Owner age key at `~/.config/sembery/age.key` (done 2026-12-16) and backed up somewhere safe offline.
- [x] Public keys committed under `data/keys/` (`patrick.pub`, `friend.pub`); scripts and `encrypt.bat` / `decrypt.bat` encrypt to both.
- [ ] Friend received the private-key handoff file (`~/.config/sembery/friend-handoff/age.key` on Patrick's PC) privately, saved it as `%USERPROFILE%\.config\sembery\age.key` on their own computer, and Patrick deleted the handoff copy. (Optional: friend regenerates their own key later, replaces `data/keys/friend.pub`, and `rotate-recipients.ps1` is run.)
- [ ] `data/scripts/rotate-recipients.ps1` run once after any key change, encrypted files committed.
- [ ] Friend installed Rust toolchain (for source runs) or downloaded the released Windows binaries.
- [ ] Both ran `git config core.hooksPath .githooks` in their clone.
- [ ] Shared place for business documents/credentials agreed (not in this repository).

## Safety

- Never share a private age key, GitHub token or password through chat, email or the repository. Share public keys (`age1pq1...`) in the open; share nothing secret.
- If a laptop is lost or a private key may have leaked, tell the other person immediately so the matching `data/keys/*.pub` can be replaced, `data/scripts/rotate-recipients.ps1` run with a key that still decrypts the old files, and all affected data treated as disclosed.
