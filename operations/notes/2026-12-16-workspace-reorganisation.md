# 2026-12-16 — Workspace reorganisation

- The project folder was reorganised into five workspaces: `apps/sembery`, `operations`, `website`, `foundation`, `data`. Full rationale and evidence: [`docs/REORG-PROPOSAL.md`](../../docs/REORG-PROPOSAL.md).
- Client data encryption uses age v1.4.0 keypair mode with post-quantum keys: public keys in `data/keys/patrick.pub` and `data/keys/friend.pub`, private keys outside the repo, and one-click root wrappers `encrypt.bat` / `decrypt.bat`. The friend's private key handoff copy is at `~/.config/sembery/friend-handoff/age.key` on Patrick's machine until handed over.
- The old public `berliandro/Sembery` repository is the marketing website and was not changed. The new workspace repository name and visibility, the website import and the friend handoff/key placement are waiting for the owner.
