# SOP 02 — Data handoff and storage

**Goal:** get the client's files onto the shared encrypted workspace with as little exposure as possible.

1. **Receive** the files in whatever form the client sends (Google Sheets export, Excel, CSV, SPSS `.sav`). Save them directly into `data/plaintext/C-YYYY-NNN/` — never into `operations/`, the repo root or Desktop folders that sync to a public service.
2. **Rename clearly:** `raw-<source>-<YYYYMMDD>.<ext>` for untouched originals, `working.<ext>` for cleaned data. Keep the original raw file unchanged.
3. **Strip identifiers** if the client agreed: delete columns with names, student IDs, phone numbers, emails. If the client wants matching codes for follow-up, agree in writing who holds the key file and keep it out of the analysis dataset.
4. **Record what arrived** in the client's processing notes ([template](../templates/processing-notes.md)): file name, n rows, n columns, format, known missing values.
5. **Encrypt** from the repo root — double-click `encrypt.bat` (or run `./data/scripts/encrypt-data.ps1`). It encrypts to both public keys in `data/keys/` and writes `data/clients/C-YYYY-NNN/<file>.age` for every file in the folder.
6. **Check before committing** that only `.age` files are new:

   ```sh
   git status --short data/
   ```

   Only `.age` files should be new under `data/clients/`; plaintext under `data/plaintext/` must never appear. The pre-commit hook also blocks it.
7. **Commit and push** the encrypted files and the updated processing notes:

   ```sh
   git add data/clients/C-YYYY-NNN operations/notes/C-YYYY-NNN.md operations/intake/pipeline.md
   git commit -m "data(C-YYYY-NNN): add encrypted intake files"
   git push
   ```

8. **On another machine (friend or owner):** `git pull`, then double-click `decrypt.bat` (the wrapper silently uses `%USERPROFILE%\.config\sembery\age.key`; command line: `./data/scripts/decrypt-data.ps1`). Plaintext lands in `data/plaintext/C-YYYY-NNN/` and is ignored by git.
9. Update the pipeline row to **data received**.

**Never:** email a private key; paste an age private key (`AGE-SECRET-KEY-...`) into chat, issues or docs; put anything other than public `*.pub` keys in `data/keys/`; put client files in `operations/`; commit `data/plaintext/`; disable the pre-commit hook. If plaintext is ever committed by mistake, treat the data as disclosed, rotate the client-facing plan with the owner, and see the history note in [`../../data/README.md`](../../data/README.md).
