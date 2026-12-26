# Foundation workspace

Shared thinking behind Sembery: product, design, engineering notes, research and decisions. Nothing here is client data; real client data belongs in [`../data/`](../data/) and day-to-day operations in [`../operations/`](../operations/).

## Map

| Folder | What lives here |
| --- | --- |
| [`adr/`](adr/) | Architecture and business decisions that were hard to reverse, one numbered record each. Start with [ADR 0001](adr/0001-workspace-layout.md) (workspace layout) and [ADR 0002](adr/0002-client-data-encryption.md) (client-data encryption). |
| [`product/`](product/) | [`PRODUCT.md`](product/PRODUCT.md): who uses Sembery, core jobs, voice, platform assumptions. |
| [`design/`](design/) | [`DESIGN.md`](design/DESIGN.md): Material 3 design system for the GUI (colours, type, spacing). |
| [`engineering/`](engineering/) | [`FEATURE_PARITY.md`](engineering/FEATURE_PARITY.md): SmartPLS 4 feature mapping and honest scope notes. [`PORTING.md`](engineering/PORTING.md): algorithm mapping and approximations. |
| [`research/`](research/) | Research artifacts, including the clean-room study material in [`research/craft-anything/smartpls.cany/`](research/craft-anything/smartpls.cany/). Treat vendor material as reference only; do not copy proprietary code or assets into the app. |
| [`ideas/`](ideas/) | Unpromoted ideas and backlog seeds. Promote a settled idea into product docs or an ADR. |
| [`review-queue/`](review-queue/) | Owner-parked items for the Sembery agent to review/answer on its next run (not for immediate implementation until confirmed). |

## Rules of thumb

- Product/design/engineering docs describe the app in `apps/sembery/`; update them there or here, but keep one copy.
- Decisions with trade-offs get an ADR (`adr/NNNN-short-title.md`, status Proposed / Accepted / Superseded).
- Never paste real client data, client names or keys into foundation docs.
