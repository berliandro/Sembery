# Sembery

Sembery is a Rust application for partial least squares structural equation modeling (PLS-SEM) and covariance-based SEM, built as a clean-room SmartPLS 4 reimplementation. The workspace separates the estimation engine (`pls-core`), file/report IO (`pls-io`), a command-line front end (`pls-cli`, binary `sembery`) and a Material 3 desktop GUI (`pls-gui`, binary `sembery-gui`).

Current version: 1.1.0 (micro-parity and cosmetics pass: themes, Preferences, EN/ID localization, animations, optional bundled CC0 UI sounds, validation markers, graph PNG/SVG export, data filter/groups and file-conflict check).

## Capabilities

- **PLS-SEM**: Mode A and Mode B, path/factor/PCA weighting, standardised or raw indicators, configurable tolerance and iteration limit; weights, loadings, scores, paths, total effects, R2, alpha, rho_A, rho_C, AVE, Fornell-Larcker, HTMT, cross-loadings, VIF, f2, SRMR.
- **Weighted PLS (WPLS)** with sampling weights; **OrdPLS** with polychoric/polyserial correlations and ordinal bootstrap.
- **Resampling & prediction**: bootstrap (paths, indirect/total effects, weights, loadings, reliability, HTMT, R2), blindfolding (communality and redundancy Q2), PLSpredict, CVPAT and CVPAT model comparison (AIC/BIC/Akaike weights).
- **Advanced PLS**: IPMA (construct and indicator performance, theoretical or observed scale), MGA (parametric, permutation, bootstrap), MICOM, PLSc (+ bootstrap), moderation, mediation, two-stage higher-order constructs, CTA-PLS, FIMIX-PLS, PLS-POS.
- **Regression family**: OLS regression (+ bootstrap), logistic regression, PROCESS path analysis with control variables and bootstrapped indirect effects, NCA (CE-FDH, CR-FDH, CR-LP), Gaussian copula correction for regression and PLS-SEM.
- **Component & factor models**: GSCA (+ bootstrap), CB-SEM maximum-likelihood estimation, CFA, CB-SEM bootstrap, CB-SEM MGA, CB-SEM measurement invariance (configural/metric/scalar/strict) and CB-SEM model comparison (likelihood ratio, AIC, BIC).
- **Utilities**: PCA, inverse-square-root minimum sample size.
- **Data**: CSV/TXT (delimiter auto-detection), Excel/ODS (calamine) and SPSS .sav/.zsav (ambers); mean replacement or casewise deletion.
- **Reporting**: HTML, Markdown, CSV, Excel workbook and Word document exports.
- **GUI (v1.1.0)**: Material 3 / Material You desktop app with Overview dashboard (PLS settings, recent projects, saved analyses), paged Data table (sorting, column summary stats, substring filter across visible columns, Columns menu to hide/show columns, Data groups toolbar generating a deterministic balanced `data_group` column for 2-6 groups, CSV export, import), interactive Model canvas (drag/group-drag constructs, rubber-band box selection, wheel zoom, Space/middle-drag pan, Fit, arrow-key nudge, click-to-connect, reverse/delete paths, context menus, hover tooltips, double-click add/rename, undo/redo, copy/paste, align selected, hide indicators, optional Snap 30px grid and dot-grid toggle, auto layout, auto-recalc, live validation Problems strip with red/amber markers, graph export dialog with Copy PNG to clipboard / Save PNG / Save SVG plus plain-white background override and hide-indicators options, cycle check, saved layout), Results browser for every saved analysis, an Analysis launcher covering 32 analyses, Report export view (HTML, Markdown, CSV, XLSX, DOCX), F1 keyboard-shortcuts window, Ctrl+, Preferences window (8 theme sets incl. procedural matte grain, ColorblindDark, own Aurora/Sage; EN/ID language; UI scale 0.75-1.5, font scale 0.8-1.4, high contrast; animations toggle; bundled CC0 UI sound notifications (tap/success/notify/error) default off; persisted to `%APPDATA%/Sembery/preferences.json`), file-changed-on-disk dialog on save/autosave, autosave, drag-and-drop import, status bar, and legacy light/dark themes mapping to Classic/Nightfall.

See [`FEATURE_PARITY.md`](../../foundation/engineering/FEATURE_PARITY.md) for the row-by-row SmartPLS 4 mapping and honest scope notes, [`PORTING.md`](../../foundation/engineering/PORTING.md) for the algorithm mapping, and [`PRODUCT.md`](../../foundation/product/PRODUCT.md) / [`DESIGN.md`](../../foundation/design/DESIGN.md) for the GUI product and design context.

## Install (prebuilt binaries)

Tagged releases publish prebuilt Windows binaries (`sembery.exe` for the CLI and `sembery-gui.exe` for the desktop app) as assets on the repository's GitHub Releases page, alongside a `SHA256SUMS.txt` file. No release has been published yet; see [`docs/RELEASING.md`](../../docs/RELEASING.md) for the maintainer steps and repository-visibility caveats.

Building from source needs a stable Rust toolchain (MSRV 1.85, edition 2024):

```sh
cd apps/sembery
cargo build --release -p pls-cli -p pls-gui
# binaries: target/release/sembery.exe and target/release/sembery-gui.exe
```

## Limitations

- Excel import has a write/read round-trip test; SPSS import has a generated `.sav` fixture round-trip test; CSV/TXT paths are covered by tests (no external SPSS file fixture is bundled).
- CB-SEM covers the ML core, cross-loadings, correlated residuals and its bootstrap/MGA/invariance/comparison workflows; higher-order factors, causal/formative indicator options and FIMIX inside CB-SEM are not modelled.
- Higher-order two-stage constructs are available as a library API (`pls_core::higher_order::two_stage`), CLI command `higher-order --second second_model.json`, and a GUI Analysis launcher form (builder or second-stage ModelSpec JSON).
- NCA CR-LP is a clean-room supporting-line procedure; CE-FDH and CR-FDH follow SmartPLS documentation.
- PLS-POS applies a minimum-group-size safeguard to prevent degenerate tiny groups in the unweighted R2 objective.
- The GUI runs analyses synchronously on the UI thread; large bootstraps briefly block the window.
- Micro-detail parity is tracked in [`foundation/engineering/MICRO_PARITY.md`](../../foundation/engineering/MICRO_PARITY.md): 90 Implemented, 0 Gap, 8 Intentional of 98 items in v1.1.0; see that file for evidence and partial-coverage notes.
- Localization dictionary is partial: EN/ID runtime switch with English fallback for long analysis help/descriptions and some status/error strings.
- Sound notifications are Windows-only (winmm playback, no-op elsewhere) and off by default. The four bundled clips are from Kenney **Interface Sounds** (CC0 1.0, https://kenney.nl/assets/interface-sounds); files and sources are listed in `crates/pls-gui/assets/sounds/CREDITS.md`.
- Graph export background override is plain white only (no raster image background beside it); graph PNG is the cropped current canvas view.
- Live validation covers model problems against the dataset, not statistical diagnostics; the data row filter is substring matching across visible columns.
- Centroid weighting is intentionally absent because SmartPLS 4 dropped it.

## Workspace layout

| Crate | Purpose |
| --- | --- |
| `crates/pls-core` | Estimation engine: PLS core, weighted/ordinal PLS, resampling, advanced analyses, regression/PROCESS, segmentation, copula, GSCA, CTA-PLS, CB-SEM, PCA, power. |
| `crates/pls-io` | Project/data import (CSV, Excel, SPSS), missing-value strategies, report rendering/export. |
| `crates/pls-cli` | Command-line interface, binary `sembery`. |
| `crates/pls-gui` | Material 3 egui desktop app, binary `sembery-gui`. |

## Build and test

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p pls-cli -- --help
```

## CLI quick reference

```sh
# Core PLS workflow on the bundled corporate reputation example
cargo run -p pls-cli -- run --project examples/corporate_reputation/project.json
cargo run -p pls-cli -- bootstrap --project examples/corporate_reputation/project.json --samples 5000
cargo run -p pls-cli -- blindfold --project examples/corporate_reputation/project.json
cargo run -p pls-cli -- ipma --project examples/corporate_reputation/project.json --target CUSL --scale-min 1 --scale-max 5
cargo run -p pls-cli -- report --project examples/corporate_reputation/project.json --format all

# Advanced families (each writes JSON beside the project)
cargo run -p pls-cli -- cbsem --project examples/corporate_reputation/project.json
cargo run -p pls-cli -- gsca --project examples/corporate_reputation/project.json --bootstrap 500
cargo run -p pls-cli -- ordpls --project examples/corporate_reputation/project.json
cargo run -p pls-cli -- fimix --project examples/corporate_reputation/project.json --max-segments 4
cargo run -p pls-cli -- pos --project examples/corporate_reputation/project.json --groups 2
cargo run -p pls-cli -- nca --project examples/corporate_reputation/project.json --cause comp_1 --outcome cusl_1 --ceiling cr-fdh
cargo run -p pls-cli -- mediation --project examples/corporate_reputation/project.json --from COMP --mediator CUSA --to CUSL
cargo run -p pls-cli -- mga --project examples/corporate_reputation/project.json --group servicetype --a 1 --b 2 --bootstrap 500
cargo run -p pls-cli -- plsc --project examples/corporate_reputation/project.json --bootstrap 500
cargo run -p pls-cli -- process --project examples/corporate_reputation/project.json --outcome cusl_1 --predictors comp_1 like_1 --mediators cusa
cargo run -p pls-cli -- copula-pls --project examples/corporate_reputation/project.json --from COMP --to CUSA
```

Run `sembery --help` for the full subcommand list (run, bootstrap, blindfold, predict, cvpat, cvp-compare, ipma, mga, plsc, nca, regression, logistic, moderation, mediation, higher-order, pca, power, cbsem, cfa, cbsem-mga, cbsem-invariance, cbsem-compare, gsca, ordpls, cta, fimix, pos, process, copula-regression, copula-pls, weighted, micom, report).

## GUI

```sh
cargo run -p pls-gui -- --project examples/corporate_reputation/project.json
# optional flags: --view overview|data|model|results|analysis|report, --theme classic|ash-grey|matte-carbon|nightfall|meteorite|aurora|sage|colorblind-dark (legacy light|dark map to classic|nightfall), --lang en|id, --select CONSTRUCT, --analysis-kind higher-order|cbsem|..., --shortcuts (open help window)
# verification screenshots: --screenshot screenshots/overview.png (exits after saving)
```

Screenshots captured during verification live in `screenshots/`: overview, welcome, model, data, results, analysis, analysis_higher_order, analysis_cbsem, report, overview_dark, shortcuts, preferences, graph_export, problems, lang_id, theme_matte_carbon, theme_nightfall, theme_meteorite, theme_colorblind_dark, theme_aurora, theme_ash_grey, theme_sage.

## Reference validation

The corporate reputation model reproduces the published values: alpha 0.776/0.831/0.831, rho_A 0.832/0.836/0.839, rho_C 0.865/0.899/0.899, AVE 0.681/0.747/0.748, paths 0.162/0.424/0.504, R2 0.295/0.562, SRMR 0.074. The integration test is `crates/pls-cli/tests/reference.rs`.

## Licence

Sembery is dual-licensed under either of MIT (`LICENSE-MIT`) or Apache License 2.0 (`LICENSE-APACHE`), at your option, matching `license = "MIT OR Apache-2.0"` in the Cargo manifests. Copyright (c) 2026 Patrick Norman Berliandro.

## Data attribution

The corporate reputation example data comes from the SmartPLS / pls-sem.net example dataset ("Example - Corporate reputation (primer)", `Complete data.txt`): 344 observations, semicolon separated.

## About SmartPLS

SmartPLS is commercial software by SmartPLS GmbH. Sembery is an independent clean-room reimplementation and is not affiliated with, endorsed by or connected to SmartPLS GmbH.

## Example data

The bundled example project lives in [`examples/corporate_reputation/`](examples/corporate_reputation/): `project.json`, the two CSV datasets under `data/`, and the saved analysis/report outputs. The datasets are the public SmartPLS example described above; client datasets never belong in this workspace.

## Credits

- UI sounds: **Interface Sounds** by Kenney (https://kenney.nl/assets/interface-sounds), licensed under CC0 1.0 (https://creativecommons.org/publicdomain/zero/1.0/). Bundled unmodified in `crates/pls-gui/assets/sounds/`: `tap.ogg` (`click_001.ogg`), `success.ogg` (`confirmation_001.ogg`), `notify.ogg` (`pluck_001.ogg`), `error.ogg` (`error_001.ogg`). See `crates/pls-gui/assets/sounds/CREDITS.md`.
