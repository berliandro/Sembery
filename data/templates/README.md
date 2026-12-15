# Client folder convention

Inside `data/plaintext/<client-code>/` (local, git-ignored) and `data/clients/<client-code>/` (encrypted, committed), keep the same structure:

```text
<client-code>/
├─ raw/            originals exactly as received from the client
├─ working/        cleaned datasets actually fed to Sembery
├─ project/        project.json, model specs and Sembery JSON results
└─ report/         exported Word/Excel/HTML/Markdown deliverables
```

- Client codes are `C-YYYY-NNN`; the same code appears in `operations/intake/pipeline.md`.
- Never rename files only on the encrypted side; rename in plaintext and re-run `encrypt-data.ps1` so both sides match.
- Do not put private keys, passwords or `.env` files in a client folder.
- Example (not real data): `data/plaintext/C-2026-001/raw/questionnaire-export.xlsx` -> `data/clients/C-2026-001/raw/questionnaire-export.xlsx.age`.
