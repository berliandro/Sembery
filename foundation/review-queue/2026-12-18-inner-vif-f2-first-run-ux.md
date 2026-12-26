# Review: Inner VIF & f² missing? + first-time data-processing UX

- Date: 2026-12-18 (answered 2026-12-22)
- Source: Patrick (owner)
- Status: **IMPLEMENTED (2026-12-22)** — answers and evidence retained below; owner approved the full plan and implementation landed with tests/verification (see "Implementation status" at the end).
- App version reviewed: v1.10.1 (verified: `apps/sembery/Cargo.toml` line 14 `version = "1.10.1"`, clean-worktree HEAD `c65fd47`; unrelated dirty example files left untouched).

## Short answer

1. **Inner VIF and f² are NOT missing from the engine, but they are hidden in the GUI, report, and CLI.** `pls-core` computes and serializes `inner_vif`, `outer_vif` and `f2`; `results.json` contains them. The dedicated PLS result view and report renderer ignore them (and also omit `outer_vif`). So the owner's ChatGPT was right about what he could see in the app, but wrong that the app cannot calculate them.
2. **This is a parity gap, not intentional.** SmartPLS 4 reports VIF (inner model list/matrix and outer model list) and f-square as standard PLS-SEM algorithm results with published color thresholds. Sembery should present them under PLS-SEM algorithm results / quality criteria.
3. **Recommendation:** expose existing `inner_vif`, `outer_vif`, `f2` in Results, Report preview/export and CLI `run` output, with SmartPLS labels/thresholds; add formula tests and resolve one method question (whether SmartPLS f² re-estimates the model or uses fixed construct scores — currently our f² uses fixed scores). Also add R² adjusted (missing entirely) and address first-run workflow separately.
4. **First-run UX:** the owner likely stopped where SmartPLS 4 lets users pick indicators first and drag them onto the canvas to create a construct, while Sembery starts a new empty model and requires creating a construct first, then adding indicators one at a time from an inspector combo box. There is no step guidance, no post-import next-step action, no data setup dialog, no in-app tutorial, and the Data table is a dead end for model building.

## Evidence

### Q1 — Are Inner VIF and f² present, hidden, missing, or intentionally absent?

**Present in core and saved JSON:**
- `apps/sembery/crates/pls-core/src/algorithm.rs:39-44` defines `EffectSize { from, to, f2 }`.
- `apps/sembery/crates/pls-core/src/algorithm.rs:57-63` puts `outer_vif: Vec<Vec<f64>>`, `inner_vif: Vec<Vec<f64>>` and `f2: Vec<EffectSize>` on `PlsResult`.
- `outer_vif` computed at `algorithm.rs:316`; `inner_vif` at `algorithm.rs:351`; `effect_sizes` (f²) at `algorithm.rs:389`; all called in `estimate` at `algorithm.rs:582-584` and stored in the result at `algorithm.rs:661-667`.
- `apps/sembery/examples/corporate_reputation/results.json:71` contains `"f2"` (5 rows), `:162` contains `"inner_vif"` (4 construct rows); `outer_vif` is also in the same file (search `"outer_vif"`).
- Weighted PLS also computes them: `pls-core/src/weighted.rs:525-604, 737-743` (WPLS VIF/f²).
- `apps/sembery/README.md:9` advertises "VIF, f2, SRMR" as PLS-SEM features.

**Hidden from user-facing outputs:**
- `apps/sembery/crates/pls-io/src/report.rs:449-578` `sections_from_pls` builds only: Model fit (SRMR/converged/iterations), Validity and reliability (alpha, rho_A, rho_C, AVE, R2), Path coefficients, Fornell-Larcker, HTMT, Outer weights and loadings. Return at line 577 excludes VIF and f².
- `apps/sembery/crates/pls-gui/src/views.rs:1216-1224` renders `results.json` through `report::sections_from_pls`; therefore the Results view never shows Inner VIF, Outer VIF or f² for the main PLS result.
- `apps/sembery/crates/pls-gui/src/main.rs:6804` report view and `pls-gui/src/analysis.rs:1187-1202` `collect_report_sections` use `sections_from_pls` for `results.json`; exports (HTML/MD/CSV/XLSX/DOCX) omit them for the main result.
- `apps/sembery/crates/pls-cli/src/main.rs:462` `print_result` prints only Converged/iterations, alpha/rho_A/rho_C/AVE/R2, path direct/total, SRMR. `run` calls it; no VIF/f² output.
- The Model inspector shows only alpha, rho_A, rho_C, AVE and R² (`pls-gui/src/views.rs:692-708`), no VIF/f².
- Side effect: other analyses whose results use generic `sections_from_json` (e.g. OrdPLS/WPLS in reports) do display "Inner Vif"/"F2" generically, e.g. `apps/sembery/examples/corporate_reputation/report.md:755,783`, but the core PLS report does not.
- Tests: no unit test asserts numeric values of `inner_vif`, `outer_vif` or `f2`; only `weighted.rs:868` checks `weighted.f2` is finite. Report test fixture has empty vectors (`report.rs:1203-1204, 1209`). So the calculations are unverified numerically.

### Q2 — Intentional or parity gap? Where does each belong in SmartPLS 4?

Verified against current official SmartPLS 4 sources, accessed 2026-12-22:
- **Import/setup:** SmartPLS import opens a data setup dialog to set scale types, min/max, missing values, delimiter, escape character and locale, and can be revisited to rename/remove indicators; supports raw data plus covariance/correlation matrices (`#mean`, `#stddev`, `#cases`, AMOS). Source: https://smartpls.com/documentation/tutorials/import-datafiles (accessed 2026-12-22); https://www.smartpls.com/faq/smartpls4/different-results (accessed 2026-12-22).
- **VIF:** SmartPLS glossary defines VIF = 1 / (1 − R_i²), where R_i² is the R² from regressing indicator i (or construct i for structural model) on all other indicators/constructs in the same set; exact source: https://www.smartpls.com/documentation/literature/glossary (accessed 2026-12-22). SmartPLS results report has **Collinearity statistics (VIF) → Inner model - List / Inner model - Matrix / Outer model - List** (SmartPLS threshold docs and tutorials, accessed 2026-12-22).
- **f²:** SmartPLS reports **f-square** for each exogenous→endogenous relationship, formula from the PLS-SEM primer: f² = (R²_included − R²_excluded) / (1 − R²_included); Cohen (1988) benchmarks 0.02 small / 0.15 medium / 0.35 large. Source: https://smartpls.com/documentation/functionalities/thresholds (accessed 2026-12-22); Hair et al. primer excerpt retrieved via search 2026-12-22.
- **Thresholds used by SmartPLS reports:** VIF green ≤ 3.00, black > 3.00 and ≤ 5.00, red > 5.00; f² green ≥ 0.15, black ≥ 0.02 and < 0.15, red < 0.02 (SmartPLS thresholds page, accessed 2026-12-22; Hair et al. 2027; Cohen 1988).
- **Where they belong in Sembery:** under PLS-SEM algorithm results as quality criteria, matching SmartPLS concepts:
  - "Collinearity statistics (VIF)" with Inner model (list: predictor → endogenous construct → VIF; matrix optional) and Outer model (indicator → VIF) tabs/tables.
  - "f-square" table: predictor → endogenous construct → f² with threshold coloring.
  - Also in Report preview/exports and CLI `run`.

Conclusion: **accidental omission/incomplete UI, parity gap vs SmartPLS 4.** Not intentionally absent (FEATURE_PARITY row 8 already claims VIF/f² for WPLS and README claims them for PLS-SEM; the engine already computes them).

### Q3 — What would implementation take?

Existing building blocks:
- `algorithm.rs:316-347` `outer_vif`: per construct block, regress each indicator on the other indicators of the same block via `linalg::ols`, VIF = 1/(1 − R²), 1.0 for single-indicator blocks.
- `algorithm.rs:351-387` `inner_vif`: for each target construct with >1 predecessors, for each predecessor regress its construct scores on the other predecessors' scores, VIF = 1/(1 − R²), 1.0 when ≤1 predecessor; stores values in predecessor order (index positions).
- `algorithm.rs:389-437` `effect_sizes`: for each target and predecessor, uses `full = r2[target]`, fits reduced OLS of target scores on remaining predecessor scores, f² = (full − reduced)/(1 − full), 0.0 when full ≥ 1. Uses fixed final construct scores.
- `pls-io/src/report.rs::sections_from_pls` needs mapper-aware new sections; `pls-core` `PlsResult` `inner_vif` is index-based so presentation must map predecessor order to construct names (e.g. derive from `ModelSpec.paths` order). SmartPLS lists predictor/endogenous pairs; consider adding labeled structs or helper to `PlsResult` while keeping JSON backward compatible.
- Labels/thresholds: use SmartPLS concepts/terminology ("Collinearity statistics (VIF)", "Inner model", "Outer model", "f-square"/f², predictor/endogenous construct, indicator/construct) with VIF ≤3 green / >3–5 black / >5 red and f² ≥0.15 green / 0.02–<0.15 black / <0.02 red. Cite Cohen (1988), Hair et al. (2027) / SmartPLS threshold page in UI tooltips/help/notes (not copied proprietary text).
- Edge cases: single-indicator construct (outer VIF = 1.0; SmartPLS likely lists 1.0 or n/a — verify against a reference project), endogenous with one predictor (inner VIF = 1.0), R² = 1 (infinite VIF; avoid non-finite JSON serialization issues), collinear/perfect predictors, formative vs reflective blocks (VIF meaningful for both; SmartPLS gives outer VIF even for reflective as documented), missing values already imputed before scoring.
- **Method verification needed before calling Implemented:** SmartPLS's f² may recompute R² after removing the predictor construct from the model (re-estimating the model) rather than reusing fixed construct scores. Public docs state the formula but not the exact engine procedure; treat this as **UNVERIFIED** and resolve with a controlled fixture/reference SmartPLS output (or published SmartPLS corporate reputation values; a quick search found primer text "LIKE medium effect 0.159 on CUSA and 0.138 on CUSL; COMP no effect", while our bundled example gives LIKE ~0.149/0.136 and COMP ~0.022 — not directly comparable without confirming dataset/model version). Similarly no numeric tests currently validate VIF/f².
- Docs/parity rows to update when implemented: `FEATURE_PARITY.md` row 1/row 47 (or add explicit quality-criteria row), optionally row 8 for WPLS presentation; `README.md` line 9; `PORTING.md` PLS outputs; `foundation/design/DESIGN.md` if UI components/threshold colors documented; refresh `results.png`/`report.png` screenshots; `CHANGELOG.md`.
- Rough scope: small-to-medium. Core already done; presentation in `pls-io/report.rs`, Results/Report (`pls-gui`), CLI (`pls-cli`), labels/i18n (~6–10 strings), threshold color helper, unit tests for section building and numeric VIF/f² fixtures, golden report/CLI checks. Estimate ~0.5–1.5 days once f² procedure is settled. Risk: f² procedure mismatch, index→name mapping, non-finite serialization, threshold-color UX consistency with other metrics (currently no color thresholds anywhere in Sembery reports — separate gap).

### Q4 — First-run UX: why get stuck around "step 3 of data processing"?

Observed in code/docs (v1.10.1):
1. **No guided flow or steps exist in Sembery.** Welcome/Overview offers only "Open project" and "Import data file" (`pls-gui/src/main.rs:5178-5245`). There is no wizard/stepper/tutorial/user guide; README is developer-oriented; in-app help is only F1 shortcuts. A ChatGPT-generated "step 1/2/3" script cannot match Sembery's actual flow.
2. **Import lands on a read-only Data view with no next action.** `import_data_file` (`main.rs:1718-1790`) reads the file, hardcodes `MissingStrategy::MeanReplacement` (`main.rs:1733`), creates a project with empty constructs/paths, switches to Data view, and only puts a one-line status message ("Add constructs in Model, then Save"). Data view offers search/sort/columns/group/CSV export/import—no construct/model actions, no "next step: build model" button (`main.rs:5776+`). If `dataset` is missing, the Data empty state has no import button (`main.rs:5777-5787`).
3. **Model-building order is inverted vs SmartPLS 4.** SmartPLS tutorial (accessed 2026-12-22): model editor shows the Indicators list on the left; pick indicators, drag onto canvas, a text field names the new construct, Enter; then Connect tool; Calculate → PLS-SEM algorithm → report. Sembery model view opens an empty canvas and requires: type construct name in inspector → Add construct (`views.rs:696-750`), select it, then add indicators one at a time via ComboBox (`views.rs:655-690`); available columns only appear after a construct is selected. There is no always-visible indicator list, no multi-select, no drag-indicators-to-create-construct, and no indicator descriptors. This matches the parked note "selecting indicators before any constructs exist."
4. **No data setup/validation dialog.** SmartPLS import dialog lets the user describe the data (scale types, min/max, missing values, delimiter, escape, locale, rename/remove indicators, revisit). Sembery auto-detects only; all columns must be numeric (`pls-io/src/formats.rs` non-numeric error); missing-value treatment cannot be chosen or revisited in GUI (only displayed in Data view at `main.rs:5800-5802,6072`); CSV with text IDs/empty columns/comma decimal ambiguity can fail with only a status-bar message.
5. **Validation is late/subtle.** `is_ready()` only checks project + dataset (`main.rs:1500`), so "Run PLS" is enabled with an empty model; validation problems appear on the Model canvas/Problems popover (`validation.rs:26-48`: "The model has no constructs...", "X has no indicators"), not as an onboarding gate on Data/Overview.
6. **Terminology differs from SmartPLS:** "Run PLS" vs "Calculate", "Add path" vs "Connect", "Formative (Mode B)" vs "Invert measurement model", "Analysis" launcher with 32 kinds vs SmartPLS Calculate list. Not wrong, but less familiar for SmartPLS-trained users and ChatGPT advice.

Minimal concrete clarity fixes (separate from Inner VIF/f²; not implemented, awaiting confirmation):
- **First-run stepper/banner after import:** "1 Import data ✓ → 2 Build model → 3 Calculate → 4 Review results" with a primary "Build model" button switching to Model; show the same next-step hint on Data and an empty Model state (3 bullets: add construct / add indicators / connect).
- **Indicator-first model building:** always-visible Indicators panel (dataset columns, search, multi-select, basic stats), drag selected indicators onto canvas or "Create construct from selection" prompt-for-name, and "Add selected indicators" in inspector; keep existing single-construct flow as fallback.
- **Data setup dialog** on import/revisit: detected delimiter/decimal, column list with scale/missing counts, missing-value choice (None / Mean replacement / Casewise deletion / Pairwise deletion), allow rename/remove/exclude columns; persistent inline import error instead of only transient status.
- **Validation visibility:** surface model Problems count on the Model/Overview tabs and prevent/explain invalid "Run PLS"; label the button "Calculate" or open a Calculate menu with "PLS-SEM algorithm" / "Bootstrapping" to match SmartPLS.
- **Quick-start help:** in-app "Getting started" (welcome button + F1 help tab) with the 4-step Corporate Reputation walkthrough, or auto-open bundled example; add user-facing docs distinct from developer README.

## Files / sources checked
- Repo: `apps/sembery/crates/pls-core/src/algorithm.rs`, `weighted.rs`, `resample.rs`; `pls-io/src/report.rs`, `formats.rs`, `lib.rs`; `pls-gui/src/{views.rs,main.rs,analysis.rs,validation.rs}`; `pls-cli/src/main.rs`; `apps/sembery/examples/corporate_reputation/{results.json,report.md}`; `foundation/engineering/FEATURE_PARITY.md` row 8 and row 47; `apps/sembery/README.md`.
- SmartPLS official sources accessed 2026-12-22:
  - https://smartpls.com/documentation/tutorials/import-datafiles
  - https://smartpls.com/documentation/tutorials/first-pls-path-model
  - https://smartpls.com/documentation/functionalities/missing-values
  - https://smartpls.com/documentation/functionalities/thresholds
  - https://www.smartpls.com/documentation/literature/glossary
  - https://smartpls.com/documentation/algorithms-and-techniques/core-algorithm/pls/
  - https://smartpls.com/documentation/algorithms-and-techniques/resampling-and-inference/bootstrapping/
  - https://smartpls.com/documentation/algorithms-and-techniques/validity-and-model-fit/model-fit/
- `FEATURE_PARITY.md` was not edited: no existing factual row was found wrong; rows 8/47 are incomplete rather than false, and adding the missing quality-criteria rows belongs with the implementation.

## Implementation status (2026-12-22)

Owner directed "finish it all, one by one"; implemented together with the zero-gap plan:

- `pls-core/src/algorithm.rs`: `PlsResult` now carries `r2_adjusted`, `inner_vif_predictors` (labels aligned with `inner_vif` rows) and `ModelFitIndices` (`srmr` estimated + saturated, `d_ULS`, `d_G`, `chi_square`, `df`, `nfi`); inner/outer VIF and f² formulas covered by numeric tests (`quality_criteria_and_fit_indices_are_computed`, `pairwise_missing_values_still_estimate_finite_model`).
- `pls-io/src/report.rs`: new sections `Collinearity statistics (VIF) - Inner model`, `Collinearity statistics (VIF) - Outer model`, `f-square`, `Cross-loadings`, `R2 adjusted`, full Model fit fields and SmartPLS threshold tones (VIF ≤3/>3-5/>5, f² ≥.15/.02-.15/<.02, loadings/reliability/AVE/HTMT/P); HTML exports colored tones; `sections_from_bootstrap` renders SmartPLS-style bootstrap tables.
- `pls-gui`: Results view now has left Report navigation + threshold-colored tables; Report view shows all sections with tones; CLI `run` prints R² adjusted, inner/outer VIF, f-square and fit indices; CLI report uses bootstrap sections.
- First-run UX: Data view workflow stepper (1 Import data → 2 Build model → 3 Calculate → 4 Review results), welcome workflow line, indicator-first Model panel (search, multi-select, Create construct, Add to selected), Data setup modal (delimiter, decimal separator, missing treatment None/Mean/Casewise/Pairwise, missing marker, indicator rename/remove; also revisit current project), Calculate popup (PLS-SEM algorithm / Bootstrapping / All analyses), validation gating before Calculate, multi-model picker in Model.
- Verified: cargo fmt --check, clippy -D warnings, full workspace tests (pls-core 67, pls-io 25 unit + 4 hostile, pls-dist 6 + 3, pls-testkit 3, pls-gui 46, pls-cli reference 1); CLI run/report and bootstrap percentile/BCa/studentized fixture checks; GUI screenshots of overview/data/model/results/report/data-setup.

### Second pass implementation note (2026-12-22)

Owner follow-up requested remaining open items. Implemented: covariance/correlation and AMOS matrix import; workspace folder/project browser; indicator drag-to-canvas; clipboard data paste; SmartPLS accessibility keyboard shortcuts; default alignment audit across MGA/MICOM/NCA/GSCA/CB-SEM/logistic/PROCESS/FIMIX/POS; published SmartPLS reference test for extended Corporate Reputation paths/R2/f2 (pls-core/tests/reference_reputation.rs). Model-fit and .splsm parity remain explicitly UNVERIFIED/open as recorded in FEATURE_PARITY/ZERO_GAP_PLAN.
