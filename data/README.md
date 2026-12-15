# Client data workspace

Real client data lives here, encrypted at rest with **age keypair mode** (age v1.4.0 or newer, post-quantum keys). This folder is tracked by git, but **only the encrypted `.age` files under `clients/` and the public keys under `keys/` are committed**. Plaintext works locally in `plaintext/`, which git ignores; private keys never enter the repository.

> **This repository is public.** Encryption protects the data even though the encrypted blobs are public: without a private key they are not readable. Two things to remember: (1) never commit plaintext or private keys, and (2) file paths and client codes under `data/clients/` are visible publicly, so use client codes (`C-YYYY-NNN`) or initials, never full client names.

## How it works

```text
data/
├─ keys/                   PUBLIC keys of the two recipients (committed, never private keys)
│  ├─ patrick.pub          Patrick's age public key (age1pq1...)
│  ├─ friend.pub           Friend's age public key (age1pq1...)
│  └─ README.md
├─ scripts/
│  ├─ _common.ps1          shared helpers (find age, load *.pub keys, locate private key)
│  ├─ encrypt-data.ps1     plaintext/  ->  clients/**/*.age, encrypted to EVERY keys/*.pub
│  ├─ decrypt-data.ps1     clients/**/*.age  ->  plaintext/ using YOUR private key
│  └─ rotate-recipients.ps1  re-encrypt all clients/*.age to the current keys/*.pub
├─ clients/                encrypted files only, tracked by git: <client-code>/<file>.age
├─ plaintext/              YOUR decrypted working copies, ignored by git (created on demand)
└─ templates/              how to name and organise each client folder

encrypt.bat (repo root)    one-click wrapper around encrypt-data.ps1
decrypt.bat (repo root)    one-click wrapper around decrypt-data.ps1 with the key path supplied silently
```

The same relative path is used on both sides: `data/plaintext/C-2026-001/raw.xlsx` encrypts to `data/clients/C-2026-001/raw.xlsx.age` and decrypts back to the same place.

Every encrypted file is encrypted to **all** public keys in `data/keys/` at once (one key pair for Patrick, one for the friend). Either person can decrypt with their own private key; neither needs the other's private key.

## One-time setup

### 1. Install age v1.4.0 or newer (both people)

```powershell
winget install FiloSottile.age
```

Open a new terminal afterwards so `age` and `age-keygen` are on PATH. The scripts also find the winget install if PATH is stale.

Sembery data uses age's post-quantum key type (`age1pq1...`, `mlkem768x25519`, default since age v1.4.0). Older age versions cannot read these keys, and the scripts refuse to run with anything older than 1.4.0.

### 2. Private keys — one per person, outside the repository

Each recipient's private key lives at:

```text
%USERPROFILE%\.config\sembery\age.key      (Windows)
~/.config/sembery/age.key                   (Linux/macOS)
```

- **Patrick (owner):** key created 2026-12-16 at `%USERPROFILE%\.config\sembery\age.key`, ACL restricted to Patrick's Windows account. Public key committed as `data/keys/patrick.pub`.
- **Friend:** a key pair was generated for the handoff on 2026-12-16 and placed outside the repo at `%USERPROFILE%\.config\sembery\friend-handoff\age.key` on the owner's computer (ACL restricted). Public key committed as `data/keys/friend.pub`. **Hand this file to the friend privately** (in person / encrypted USB, never through git, Telegram or email); the friend saves it as `%USERPROFILE%\.config\sembery\age.key` on their own computer. After handing it over, delete the handoff copy from the owner's computer. If the friend prefers, they can generate their own key later (`age-keygen -o ~/.config/sembery/age.key`), send Patrick the new public key to replace `data/keys/friend.pub`, and Patrick runs `rotate-recipients.ps1`.
- **Back up the private key offline** (password manager secure note, printed paper in a locked drawer, encrypted USB). If all recipient keys are lost, encrypted client data cannot be recovered.
- Never put a private key in `data/keys/`. Only `*.pub` files belong there. Scripts and the pre-commit hook reject anything else.

To create a brand-new key pair for someone:

```powershell
New-Item -ItemType Directory -Force ~/.config/sembery | Out-Null
age-keygen -o ~/.config/sembery/age.key
age-keygen -y ~/.config/sembery/age.key    # public key -> save as data/keys/<name>.pub
```

On Windows, restrict the private key file to your own account:

```powershell
icacls "$HOME\.config\sembery\age.key" /inheritance:r /grant:r "*$(([System.Security.Principal.WindowsIdentity]::GetCurrent()).User.Value):F"
```

### 3. Enable the commit guard (once per clone)

```sh
git config core.hooksPath .githooks
```

The hook rejects commits that contain files under `data/plaintext/`, non-`.age` files in `data/clients/`, anything other than valid `*.pub` keys (plus README) in `data/keys/`, key-like files, or any staged text containing an age private key.

## Daily workflow

### Friend / non-technical use: just double-click

After `git pull` (or unzipping the workspace folder):

- **To decrypt files from the shared workspace:** double-click `decrypt.bat` in the repository root. It silently looks for the private key at `%USERPROFILE%\.config\sembery\age.key` and writes the decrypted files to `data\plaintext\<client-code>\...`. If the key is elsewhere, set the `SEMBERY_KEY` environment variable to its path before running, or pass `-IdentityFile` to the PowerShell script.
- **To encrypt files to send back:** put them in `data\plaintext\<client-code>\...` (the wrapper creates `data\plaintext\` if missing) and double-click `encrypt.bat`. It writes `data\clients\<client-code>\...age`, encrypted to both Patrick's and the friend's public keys. Commit/push the `.age` files, or send them to Patrick to commit.

Both wrappers keep their window open at the end and print PASS/FAIL-style messages in the title bar, so a non-technical user does not need to type any command or key path.

### Command line (owner or advanced use)

Encrypt and share:

1. Put working files in `data/plaintext/<client-code>/` (for example `C-2026-001`).
2. Run from the repo root:

   ```powershell
   ./data/scripts/encrypt-data.ps1
   # or: .\encrypt.bat
   ```

   Every file in `plaintext/` is encrypted to every `*.pub` key in `data/keys/` and written to `clients/<same path>.age`. If a file was updated, its `.age` is replaced.
3. Check what will be committed:

   ```sh
   git status --short data/
   ```

   You should see only `.age` files (and `data/keys/*.pub` if you changed keys). Plaintext files are ignored.
4. Commit and push the encrypted files:

   ```sh
   git add data/clients
   git commit -m "data(C-2026-001): update encrypted dataset"
   git push
   ```

Pull and decrypt:

```powershell
git pull
./data/scripts/decrypt-data.ps1
# or: .\decrypt.bat
```

Files appear under `data/plaintext/<client-code>/`. Useful switches: `-SkipExisting` (keep local plaintext that already exists), `-IdentityFile <path>` (other private key), `-EncryptedDir` / `-PlaintextDir` / `-KeysDir` (other locations), `-AgePath` (age.exe in an unusual place). The encrypt and rotate scripts accept the same path overrides.

### Deleting or finishing a client

- Remove the plaintext folder locally whenever you no longer need it: `Remove-Item -Recurse data\plaintext\<client-code>`.
- To remove a client from shared storage, `git rm -r data/clients/<client-code>`, commit and push, then tell the client. Earlier versions remain in git history (encrypted). Erasing history needs a history rewrite; ask the owner first.

## Adding, removing or rotating a recipient

1. Add, replace or delete a `.pub` file in `data/keys/` (one public key per file, single line).
2. Run:

   ```powershell
   ./data/scripts/rotate-recipients.ps1
   ```

   The script decrypts each `.age` with your own private key, re-encrypts it to the current `keys/*.pub` set, and only then replaces the file. Your private key must be able to decrypt the old files (normally it is one of the old recipients). Commit the updated `.age` files and key folder.

Important limits:

- **Removing a recipient** stops them decrypting future versions, but they may still have old versions in their clone, in git history, or already decrypted. Removing access is not a recall.
- **If a private key is compromised or a laptop is lost:** create a new key pair for the affected person, save its public key as a new/replacement `.pub` file, rotate, remove the old `.pub`, and rotate again. Rotation needs a key that can still decrypt the old files, so keep the old key until the first rotation is done. Treat any data the old key could decrypt as potentially disclosed and agree the client-notification decision with the owner.
- **If one person loses their key** the other recipient can still decrypt everything, so data is not lost as long as at least one private key survives.

## What never goes in git

- Anything under `data/plaintext/`, `data/tmp/` or `data/private/`.
- Private keys (the `AGE-SECRET-KEY-` prefix), `*.key`, `*.pem`, passwords, `.env` files, or anything in `data/keys/` that is not a single public `*.pub` key.
- Client contact sheets or raw data pasted into `operations/` notes or issue/PR descriptions.

The root `.gitignore` and `.githooks/pre-commit` enforce these rules. If plaintext or a key is ever committed and pushed: stop, rotate the affected keys, remove the file and rewrite history, then check whether the repository is private. Deleting it in a later commit is not enough.

## Limits and storage notes

- GitHub blocks files of 100 MiB or more in normal git pushes and warns above 50 MiB. Keep per-client source files under that; split huge exports into parts per client folder before encrypting. Release assets (2 GiB each) are for app binaries, not client data.
- Every change to an encrypted file stores a new blob; avoid repeatedly re-encrypting very large files unnecessarily.
- The workspace repository is public: client data stays there only as encrypted `.age` blobs. File names and client codes are still visible as repository metadata. If you later want non-public storage (hiding the client list, file names and sizes) or stricter access separation, moving `data/` (including keys, scripts and clients) into a separate private repository is a directory move; the age workflow does not change.

## Option: separate private repository for client data

Keeping encrypted data in this public repository works because only ciphertext and public keys are exposed. A separate private `sembery-data` repository would additionally hide metadata (client codes, file names, file sizes), restrict clone access to the two people who need data, and make archiving or handing over the data easier. It costs one more remote to pull and push. Decide before real client data accumulates; moving later is still possible with `git subtree split` or a plain folder move with history.
