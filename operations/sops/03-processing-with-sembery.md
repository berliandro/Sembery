# SOP 03 — Processing with Sembery

**Goal:** produce a reproducible analysis and report from the client's encrypted files, with a second person able to re-run it.

1. Work from the decrypted copy in `data/plaintext/C-YYYY-NNN/`. Build an analysis project folder there (for example `data/plaintext/C-YYYY-NNN/project/`) with `project.json` pointing at the working dataset and your `ModelSpec` (constructs, indicators, modes, paths).
2. Keep a copy of every Sembery output you rely on (JSON results and exported report files) inside that same project folder.
3. Run analyses with the CLI from `apps/sembery/` (or the released `sembery.exe`). Example shape:

   ```sh
   sembery run --project <path to project.json>
   sembery bootstrap --project <path to project.json> --samples 5000
   sembery report --project <path to project.json> --format all
   ```

   See [`apps/sembery/README.md`](../../apps/sembery/README.md) for the full command list.
4. Record every model decision and command in the client's processing notes ([template](../templates/processing-notes.md)): missing-value strategy, weighting scheme, bootstrap samples, seed if set, constructs dropped or added and why.
5. Check results against the checklist in the template: convergence, n, missing data, loadings/AVE/reliability interpretation, path significance, and whether the client's hypotheses are actually answered. Flag anything surprising to the owner before it reaches the client.
6. When the analysis is stable, re-encrypt the whole project folder (including project.json, results and reports) with `encrypt.bat` or `./data/scripts/encrypt-data.ps1` and commit the updated `.age` files with the processing notes.
7. Move the pipeline row to **in analysis**, then **report draft** once the outputs are ready.

**Rule:** results that cannot be reproduced from the committed project files do not go to the client. The GUI and CLI share the same project and results formats, so either can be used to verify the other.
