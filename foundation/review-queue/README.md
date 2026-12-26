# Review queue (owner → Sembery agent)

Items the owner has **parked for review**, not for immediate implementation. The Sembery agent should read new entries here on its next run, investigate/answer them, and update the `Status:` line when reviewed. Do not change app behavior from an entry until the owner confirms the recommendation.

- Naming: `YYYY-MM-DD-short-title.md`
- Status values: `TO-BE-REVIEWED` → `ANSWERED` / `PLANNED` / `DECLINED` / `IMPLEMENTED`

| Date | Item | Status |
| --- | --- | --- |
| 2026-12-18 | [Inner VIF & f² missing? + first-time data-processing UX](2026-12-18-inner-vif-f2-first-run-ux.md) | IMPLEMENTED (2026-12-22) |
| 2026-12-18 | [SmartPLS 4 training videos (private recordings) → feature-parity gaps](2026-12-18-smartpls4-training-videos-feature-parity.md) | ANSWERED (2026-12-22) — report: [parity gaps](2026-12-22-smartpls4-training-videos-parity-gaps.md) |
