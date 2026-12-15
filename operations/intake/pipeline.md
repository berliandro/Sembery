# Client pipeline

Update the status column as work moves. Use only the client code, initials and the workspace status here; contact details and files live in the encrypted client folder. See `../sops/01-client-intake.md` for definitions.

| Code | Client (initials) | Service | Deadline | Amount (Rp) | Paid | Data folder | Assigned | Status | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| _example only — delete row_ | | | | | | `data/clients/C-2026-000/` | | enquiry | |

## Status meanings

- **enquiry** — first message received, intake form not complete.
- **quoted** — scope and price sent, waiting for client confirmation.
- **awaiting data** — client accepted, data not yet received.
- **data received** — data decrypted locally, checked against the data request checklist.
- **in analysis** — model estimated, processing notes being filled.
- **report draft** — outputs generated, being checked against the processing notes.
- **delivered** — files sent and payment settled.
- **closed** — retention/delete choice recorded, no open tasks.

## Archive

Move rows here when status is **closed**; keep them for 12 months for follow-up questions.
