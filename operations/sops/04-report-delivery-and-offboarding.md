# SOP 04 — Report delivery and offboarding

**Goal:** deliver a clean report, get paid, and leave the client's data in the state they agreed to.

1. **Second check.** Before sending, someone other than the main analyst (owner or friend) checks the draft against the processing notes and the client's original questions.
2. **Deliver** the report files the client paid for (Word/Excel/HTML/Markdown) using the delivery template in [`../templates/messages.md`](../templates/messages.md). Raw datasets are not sent back unless the package includes them.
3. **Invoice / settle payment.** Confirm the remaining balance is received. Update the Paid column in [`../intake/pipeline.md`](../intake/pipeline.md).
4. **Close the loop.** Update the pipeline row to **delivered**, archive the intake row when no follow-up is open, and add a short note to `operations/notes/C-YYYY-NNN.md`: what was done, what the client asked for that we could not do, and any recurring request worth turning into a service or template.
5. **Retention.** Ask the client (or follow the intake form): keep the encrypted project for follow-up questions, or delete it. Record the choice in the processing notes.
6. **If deleting:** remove the client's folder from `data/plaintext/` and `data/clients/`, commit the deletion, and tell the client. Remember git history still contains earlier encrypted versions; if they want the history erased too, that requires rewriting history — ask the owner first.
7. **Access review (monthly or when the team changes).** Confirm `data/keys/` lists only active people (`patrick.pub`, `friend.pub`); when someone leaves, remove their `.pub` file, run `./data/scripts/rotate-recipients.ps1` with a key that still decrypts the old files, then commit the re-encrypted files. See [`../../data/README.md`](../../data/README.md).
