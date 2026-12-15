# Operations workspace (owner + friend)

Internal working space for running the Sembery service: taking a client in, guiding them through data handoff, processing their data with the Sembery app, and delivering the report. It is shared by the owner and the friend and is **not** for raw client data.

## Internal flow (team only, not customer-facing)

1. **Client intake** -> [`sops/01-client-intake.md`](sops/01-client-intake.md), [`intake/client-intake-form.md`](intake/client-intake-form.md), [`intake/pipeline.md`](intake/pipeline.md)
2. **Data handoff, encrypted with age** -> [`sops/02-data-handoff-and-storage.md`](sops/02-data-handoff-and-storage.md), [`../data/README.md`](../data/README.md)
3. **Processing in the Sembery app** -> [`sops/03-processing-with-sembery.md`](sops/03-processing-with-sembery.md), [`../apps/sembery/README.md`](../apps/sembery/README.md)
4. **Report** -> results and exports checked against the client's processing notes
5. **Delivery** -> [`sops/04-report-delivery-and-offboarding.md`](sops/04-report-delivery-and-offboarding.md)

Keep this internal: the public website describes the service in customer language and never exposes SOPs, client codes or data paths.

## Where things live

| Folder | Use it for |
| --- | --- |
| [`intake/`](intake/) | Intake form, checklist and the active-client pipeline table. |
| [`sops/`](sops/) | Step-by-step standard operating procedures from first message to project close. |
| [`templates/`](templates/) | Copy-paste message templates (Indonesian + English), data request checklist, processing notes template. |
| [`notes/`](notes/) | Dated internal notes: decisions, client-specific processing notes without raw data, lessons learned. |
| [`shared/`](shared/) | Who does what, tool access, glossary of terms clients use. |

## Hard rules

1. **No raw client data here.** Datasets, questionnaire exports, SPSS/Excel files and client results belong in [`../data/`](../data/), encrypted with the scripts there before they enter git.
2. **No private keys, passwords or account recovery codes here** or anywhere else in the repository.
3. **Keep client personal details minimal.** In tracker tables use a short client code (for example `C-2026-001`) plus initials or first name; the full contact sheet lives in the encrypted data folder for that client.
4. **Client-facing promises go through the owner** until the friend is explicitly allowed to quote prices or deadlines.
5. **One client, one folder** in `data/plaintext/<client-code>/`, mirrored by `data/clients/<client-code>/*.age`.

## Getting started as the friend

1. Install Rust, git and age v1.4.0 (see [`../apps/sembery/README.md`](../apps/sembery/README.md) and [`../data/README.md`](../data/README.md)).
2. Install age v1.4.0+ (`winget install FiloSottile.age`). Your private key belongs at `%USERPROFILE%\.config\sembery\age.key` and never goes in the repo. The owner gives you the handoff key file privately (or you generate your own with `age-keygen -o ~/.config/sembery/age.key` and send only the public key to the owner to put in `data/keys/`).
3. Clone the repository from https://github.com/berliandro/Sembery, run `git config core.hooksPath .githooks`, and read the SOPs in [`sops/`](sops/). Note: this repository is public, so operations notes here are visible to anyone; keep client personal details in the encrypted data folder only.
4. Day to day you only need to double-click `decrypt.bat` (get files into `data\plaintext\`) and `encrypt.bat` (turn `data\plaintext\` back into `.age` files in `data\clients\`). Full detail: [`data/README.md`](../data/README.md).
