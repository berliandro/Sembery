# Reviewed: analyze SmartPLS 4 training videos (private Zoom recordings) → feature-parity gaps

- Date parked: 2026-12-18
- Date analyzed: 2026-12-22 (auto-start after OpenDesign weekly reset)
- Source: Patrick (owner)
- Status: **ANSWERED (2026-12-22)** — analysis complete, no app behavior/code changed. Full report: [`2026-12-22-smartpls4-training-videos-parity-gaps.md`](2026-12-22-smartpls4-training-videos-parity-gaps.md).

## Files analyzed (private; kept local, no uploads/publishing)
- `C:\Users\nberl\Videos\Captures\Zoom Meeting 2026-12-18 20-36-47.mp4` (31.8 min)
- `C:\Users\nberl\Videos\Captures\Zoom Meeting 2026-12-18 21-08-40.mp4` (53.3 min; screen share runs 0:00-30:25, later part is audio-only)

Derived scratch (raw frames, local Whisper transcripts, WAVs) is outside the repo in `C:\Users\nberl\AppData\Local\Temp\opencode\sembery-smartpls-videos\`.

## Outcomes (summary)
- Full audio transcription (Indonesian, faster-whisper `small`, timestamps) + screen-share frame reading across both recordings.
- 89-item SmartPLS 4 (4.1.1.2) inventory mapped to Sembery v1.10.1 + current working-tree parity pass: **16 Implemented, 46 Different, 21 Missing, 6 Unclear**.
- Executive summary, exhaustive gap table with video timestamps + repo evidence, prioritized P0/P1/P2 gaps for zero-gap/SmartPLS-user familiarity, owner decisions and privacy/limits are in the report.
- Also answered/updated: `2026-12-18-inner-vif-f2-first-run-ux.md` (its 2026-12-22 implementation notes were taken into account; the remaining gaps are mostly Results/Model/Data/Import UX shape and missing post-PLS output views/dialogs, not the core VIF/f² math).
- Repo state note: uncommitted 2026-12-22 parity-pass changes were left untouched; the executable Builder's dirty/untracked files were not reverted; no commits made.
