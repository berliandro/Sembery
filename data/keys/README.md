# Public recipient keys

One file per person who is allowed to decrypt Sembery client data. Each `.pub` file contains exactly ONE line: that person's age **public** key (`age1pq1...`, post-quantum key type from age v1.4.0+).

| File | Person | Private key location (never committed) |
| --- | --- | --- |
| `patrick.pub` | Patrick (owner) | `%USERPROFILE%\.config\sembery\age.key` on Patrick's computer |
| `friend.pub` | Friend | `%USERPROFILE%\.config\sembery\age.key` on the friend's computer (owner's handoff copy: `%USERPROFILE%\.config\sembery\friend-handoff\age.key`, delete after delivery) |

Every file under `data/clients/**/*.age` is encrypted to **all** `.pub` keys in this folder (keypair mode: either person can decrypt with their own private key).

## Rules

- **Public keys only.** This repository is public, so these keys are visible to everyone; they are meant to be. Never put a private key here. A private age key looks like a line starting with `AGE-SECRET-KEY-` and must stay only in its owner's `~/.config/sembery/age.key`.
- Do not rename `.pub` files to `.key`; the repository ignores `*.key` and the pre-commit hook blocks them.
- Replacing or adding a key takes effect for new encryptions immediately. Run `data/scripts/rotate-recipients.ps1` afterwards so existing encrypted files are also readable by the new key set, then commit.
- Removing a `.pub` file stops that person decrypting future versions; run `rotate-recipients.ps1` and commit. Old clones/history remain readable to them (see `data/README.md`).
- To create a new key pair: `age-keygen -o ~/.config/sembery/age.key`, then `age-keygen -y ~/.config/sembery/age.key` prints the public key to save in a new `.pub` file here.
