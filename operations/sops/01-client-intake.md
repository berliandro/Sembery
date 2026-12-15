# SOP 01 — Client intake

**Goal:** turn a first message into a clear, quoted job with a client code and a place for the data.

1. Reply within one working day using the first-contact template in [`../templates/messages.md`](../templates/messages.md).
2. Assign the next client code `C-YYYY-NNN` and add a row to [`../intake/pipeline.md`](../intake/pipeline.md) with status **enquiry**.
3. Fill [`../intake/client-intake-form.md`](../intake/client-intake-form.md). The minimum needed to quote: research topic, analysis type (PLS-SEM, CB-SEM, regression/PROCESS, other), number of respondents, data format, deadline and output format.
4. Check the request is something Sembery covers well. For SmartPLS parity and limits see [`../../foundation/engineering/FEATURE_PARITY.md`](../../foundation/engineering/FEATURE_PARITY.md). If something is out of scope, say so before quoting.
5. The owner sets or approves the price and deadline. Send the quote using the template, including what is and is not included and that DP is required before analysis starts.
6. When the client accepts, move the row to **quoted**, then create the encrypted client folder:

   ```powershell
   New-Item -ItemType Directory -Force data/plaintext/C-YYYY-NNN | Out-Null
   ```

7. Send the data request checklist from [`../templates/data-request-checklist.md`](../templates/data-request-checklist.md) and ask the client to remove names/IDs unless they specifically need matched follow-up (in that case agree how the key file is handled).

**Done when:** intake form is complete, price and scope are confirmed in writing, and the client is waiting only to send data.
