# Sembery

Sembery is a Rust application for partial least squares structural equation modeling (PLS-SEM) and covariance-based SEM, built as a clean-room SmartPLS 4 reimplementation. The workspace separates the estimation engine (`pls-core`), file/report IO (`pls-io`), a command-line front end (`pls-cli`, binary `sembery`) and a Material 3 desktop GUI (`pls-gui`, binary `sembery-gui`).

Current version: 1.2.0 (desktop completeness pass: DPI/display-scaling fix and interface zoom, categorized Settings, five-level motion system with Exaggerated flip-tile theme transition, window geometry persistence and unsaved-close prompt, diagnostics/log/crash flag, GitHub Releases update check, accessibility labels, expanded EN/ID localization, procedural app icon and release polish). See [`CHANGELOG.md`](CHANGELOG.md) for 1.2.0, 1.1.0 and 1.0.0 notes.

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
- **GUI (v1.2.0)**: Material 3 / Material You desktop app with Overview dashboard (PLS settings, recent projects, saved analyses), paged Data table (sorting, column summary stats, substring filter across visible columns, Columns menu to hide/show columns, Data groups toolbar generating a deterministic balanced `data_group` column for 2-6 groups, CSV export, import), interactive Model canvas (drag/group-drag constructs, rubber-band box selection, wheel zoom, Space/middle-drag pan, Fit, arrow-key nudge, click-to-connect, reverse/delete paths, context menus, hover tooltips, double-click add/rename, undo/redo, copy/paste, align selected, hide indicators, optional Snap 30px grid and dot-grid toggle, auto layout, auto-recalc, live validation Problems strip with red/amber markers, graph export dialog with Copy PNG to clipboard / Save PNG / Save SVG plus plain-white background override and hide-indicators options, cycle check, saved layout), Results browser for every saved analysis, an Analysis launcher covering 32 analyses, Report export view (HTML, Markdown, CSV, XLSX, DOCX), F1 keyboard-shortcuts modal, categorized Settings modal, 8 theme sets incl. procedural matte grain, ColorblindDark, own Aurora/Sage; EN/ID localization (492 dictionary entries) with English fallback; DPI-correct interface zoom 75%-175%, five motion levels with Intensity/Speed and Exaggerated flip-tile theme transition, persisted window geometry with monitor validation, unsaved-changes close prompt, atomic preferences, rotating diagnostics log and crash banner, opt-out GitHub Releases update check, AccessKit labels/keyboard sliders, procedural app icon, file-changed-on-disk dialog, autosave, drag-and-drop import and status bar; legacy light/dark themes map to Classic/Nightfall.

See [`FEATURE_PARITY.md`](../../foundation/engineering/FEATURE_PARITY.md) for the row-by-row SmartPLS 4 mapping and honest scope notes, [`PORTING.md`](../../foundation/engineering/PORTING.md) for the algorithm mapping, and [`PRODUCT.md`](../../foundation/product/PRODUCT.md) / [`DESIGN.md`](../../foundation/design/DESIGN.md) for the GUI product and design context.

## Settings, motion and desktop features (v1.2.0)

### Display scaling and interface zoom

- The GUI follows the Windows per-monitor display scale (winit Per-Monitor V2) instead of forcing 1.0 physical px per point; `ctx.set_zoom_factor` makes interface zoom a multiplier on top of the display scale.
- Interface zoom: 75%-175% in 5% steps via a custom slider in Settings > Appearance and Reset zoom; global Ctrl+= / Ctrl+- / Ctrl+0 shortcuts (10% steps); status-bar "UI N%" readout with tooltip. Settings shows Windows display scale, interface zoom and effective scale.
- Legacy preference files migrate automatically: old absolute `ui_scale` resets to 100% relative zoom; old boolean `animations = false` maps to animation level Off.

### Settings

Preferences became a modal **Settings** dialog (`animated_modal`, left category rail + scrollable pane) that applies instantly, auto-saves, and closes via Done, the close button or Escape. Its footer offers **Reset all settings** with an inline second-click confirmation within 4 seconds. Opening and closing are animated.

- **Appearance**: theme dropdown with palette swatch beside the selected theme and every option (Light/Dark label, check for selected); high contrast; interface zoom 75-175%; text size 80-140%; reset buttons; effective-scale readout; shortcut hint.
- **Motion**: five animation level chips with descriptions and all-level table; Intensity 50-150% and Speed 50-150% sliders (disabled when Off); Reset motion; note when the Exaggerated flip-tile transition is active.
- **Sound**: Enable sound notifications checkbox (default off); Preview sounds rows Tap / Success / Notify / Error whose Play buttons work even when notifications are off; Kenney Interface Sounds CC0 1.0 credit line.
- **Language**: English / Bahasa Indonesia chips, English fallback note, and note that statistical notation stays standard.
- **Editor & data**: snap to grid, show canvas dot grid, rows per page (25 / 50 / 100).
- **Workspace**: restore window size & position, autosave toggle, reopen most recent project, recent project count and Clear recent projects.
- **Shortcuts**: grouped keyboard reference inline (General and Model canvas; same widget as the F1 modal).
- **About & updates**: app identity, version and licence; update status with auto-check checkbox, Check now, Open release page, Last checked UTC; GitHub repository and Report an issue buttons; diagnostics summary, Copy diagnostics (header + last 40 log lines), Open log file, Open config folder and recent log tail; credits/licence line.

Entry points: the top-bar labelled tonal **Settings** button with gear icon (the old top-bar theme cycle button was removed), a **Settings** item with gear icon and selection highlight in the navigation rail, and Ctrl+,. The top bar also shows an **Update vX** chip when an update is available (opens Settings > About & updates). New hand-drawn icons: Gear, Palette, Speaker, Globe, Monitor, Keyboard (category icons also use Sparkle, Sliders and Info).

### Motion levels

| Level | Description |
| --- | --- |
| Off | No motion at all. Also honours reduce-motion preferences. |
| Minimal | Quick 50-100 ms fades only; no sliding, scaling or theme sweep. |
| Balanced (default) | The default: short fades and slides for buttons, views and dialogs, opening and closing. |
| Dynamic | Springier feedback, slightly longer transitions and more pronounced dialog motion. |
| Exaggerated | Everything in Dynamic plus stronger feedback and the flipping-tile theme transition. |

- Base timings (widget/style, dialog, view, amplitude, easing): Off 0/0/0 s, 0, linear; Minimal 0.05/0.10/0.08 s, 0.35, linear; Balanced 0.11/0.20/0.16 s, 1.0, cubic_out; Dynamic 0.17/0.28/0.24 s, 1.45, cubic_out; Exaggerated 0.24/0.38/0.34 s, 2.0, exponential_out.
- Intensity (0.5-1.5) scales travel/scale and press offsets; Speed (0.5-1.5) divides durations (higher = faster). Off or screenshot automation uses instant timings.
- Dialogs (Settings, Keyboard shortcuts, Graph export, File changed on disk, Unsaved changes) animate both opening and closing with backdrop fade plus card opacity and slide/scale around screen centre; views fade/slide with view timings; widgets use `motion::tween_bool`.
- Exaggerated theme change: a 0.85 s single-mesh triangle flip sweeps old-palette mosaic tiles from the top-right over the new-theme UI (no textures, one draw call, capped at 46×34×6 vertices, repaint requested while active). Dev flag `--flip-preview <theme>:<progress>` (e.g. `classic:0.38`) paints a fixed preview for screenshots.

### Desktop completeness

- **Window**: size, position and maximized state are saved in `preferences.json` (debounced 0.8 s and on exit); minimum inner size 980×660; size clamped to monitor; saved position restore is validated against monitor work areas with Win32 `EnumDisplayMonitors`/`GetMonitorInfoW`/`GetDpiForSystem` (at least 120×72 logical DIP-equivalent px overlap, otherwise centered; non-Windows passes).
- **Close and title**: dirty projects intercept window close with an animated Unsaved changes modal (Save & close only closes if saving succeeds with no conflict / Discard & close / Cancel). The title shows the project name prefixed by "• " when dirty, else "Sembery · PLS-SEM". Preferences and the log are saved on close.
- **Preferences robustness**: atomic save (temp + rename, copy fallback), corrupt preferences backed up to `preferences.corrupt.json` and logged, UTF-8 BOM stripped, legacy migration, sanitized ranges (zoom 0.75-1.75 step 0.05, text 0.8-1.4, intensity/speed 0.5-1.5, rows 25/50/100, window size >= 600×420).
- **Diagnostics**: rotating local log `%APPDATA%\Sembery\logs\sembery.log` (rotates to `sembery.log.1` above 512 KiB, UTC timestamps); logs start/ready details, display scale changes, open/save/import results, analysis failures, theme changes, update events, save conflicts and close/exit. A panic hook writes `crash.flag` and logs the panic; the next launch removes it and shows a banner pointing to Settings > About & updates.
- **Update check**: background thread invokes system `curl` (windowless on Windows) against the GitHub Releases API (`berliandro/Sembery/releases/latest`), parses `tag_name`/`html_url`/`published_at` and compares numeric semver (prerelease suffix ignored). Auto-check at startup when enabled (default true) and last check is over 24 h old or absent; disabled in screenshot automation. Manual Check now; silent auto failures (shown in Settings); Open release page; no telemetry or account.
- **Accessibility**: AccessKit labels and roles via `Response::widget_info` for custom painted buttons, icon buttons, nav items, chips, sliders (with value), theme dropdown and options; custom slider supports click/drag, Arrow keys and focus ring; focus rings on buttons/nav/dropdown; high contrast palette; standard egui checkboxes; minimum interactive heights preserved. Keyboard: F11 fullscreen, Ctrl+, Settings, Ctrl+= / Ctrl+- / Ctrl+0 zoom, Esc closes dialogs/cancels unless an egui popup is open; F1/Shortcuts reference grouped General and Model canvas. Partial, not a certified screen-reader audit.
- **Icon and release**: procedural 256×256 RGBA app icon (3× supersampled rounded indigo-to-teal tile with three-node path glyph, generated at startup, no raster asset); `windows_subsystem = "windows"` in release builds; `--version`/`-V` and `--help`/`-h`; `CHANGELOG.md`; release zip also includes `CHANGELOG.md` and `SOUND-CREDITS.md`. No new crates were added in v1.2.0.

## Install (prebuilt binaries)

Tagged releases publish prebuilt Windows binaries (`sembery.exe` for the CLI and `sembery-gui.exe` for the desktop app) as assets on the repository's GitHub Releases page, alongside a `SHA256SUMS.txt` file. v1.0.0 and v1.1.0 have been released; v1.2.0 is being prepared by the maintainer. The release zip also contains `README.md`, `CHANGELOG.md`, `SOUND-CREDITS.md`, the two licences and the `corporate_reputation` example. See [`docs/RELEASING.md`](../../docs/RELEASING.md) for the maintainer steps and repository-visibility caveats.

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
- Micro-detail parity is tracked in [`foundation/engineering/MICRO_PARITY.md`](../../foundation/engineering/MICRO_PARITY.md): 107 Implemented, 0 Gap, 8 Intentional of 115 items in v1.2.0; see that file for evidence and partial-coverage notes.
- Localization has 492 EN/ID dictionary entries, but dynamic `format!`/error strings, result file display names and `pls_io` report section titles/notes fall back to English; technical statistical notation stays standard.
- Sound notifications are Windows-only (winmm playback, no-op elsewhere) and off by default. The four bundled clips are from Kenney **Interface Sounds** (CC0 1.0, https://kenney.nl/assets/interface-sounds); files and sources are listed in `crates/pls-gui/assets/sounds/CREDITS.md`.
- The update check needs network access and a system `curl` executable on PATH; automatic checks run at most every 24 h and can be disabled in Settings > About & updates.
- Accessibility support is partial: AccessKit labels, focus rings and keyboard-operable sliders are implemented, but there has been no certified screen-reader audit.
- The flipping-tile theme transition plays only at the Exaggerated animation level; Off through Dynamic switch themes without it.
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
cargo run -p pls-gui -- examples/corporate_reputation/project.json   # positional project path also accepted
# main flags: --project <path>, --view overview|data|model|results|analysis|report,
#   --theme classic|ash-grey|matte-carbon|nightfall|meteorite|aurora|sage|colorblind-dark (legacy light|dark map to classic|nightfall),
#   --lang en|id, --ui-scale <0.75-1.75>, --animation-level off|minimal|balanced|dynamic|exaggerated,
#   --settings appearance|motion|sound|language|editor|workspace|keyboard|about,
#   --select CONSTRUCT, --analysis-kind higher-order|cbsem|..., --shortcuts, --preferences,
#   --version / -V, --help / -h
# verification/dev flags: --screenshot screenshots/overview.png (exits after saving), --graph-export,
#   --theme-menu-open, --flip-preview <theme>:<progress> (e.g. classic:0.38)
```

The `--theme` CLI flag remains for launch and screenshot verification; the top-bar theme cycle button was removed in favour of the Settings > Appearance dropdown.

Screenshots captured during verification live in `screenshots/`: overview, welcome, model, data, results, analysis, analysis_higher_order, analysis_cbsem, report, overview_dark, shortcuts, preferences (now Settings > Appearance), graph_export, problems, lang_id, theme_matte_carbon, theme_nightfall, theme_meteorite, theme_colorblind_dark, theme_aurora, theme_ash_grey, theme_sage, theme_picker, theme_flip, settings_motion, settings_sound, settings_workspace, settings_about, settings_language, settings_keyboard, settings_editor, settings_sound_id.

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

- UI sounds: **Interface Sounds** by Kenney (https://kenney.nl/assets/interface-sounds), licensed under CC0 1.0 (https://creativecommons.org/publicdomain/zero/1.0/). Bundled unmodified in `crates/pls-gui/assets/sounds/`: `tap.ogg` (`click_001.ogg`), `success.ogg` (`confirmation_001.ogg`), `notify.ogg` (`pluck_001.ogg`), `error.ogg` (`error_001.ogg`). See `crates/pls-gui/assets/sounds/CREDITS.md`; the Windows release zip includes it as `SOUND-CREDITS.md`. The clips are unchanged in v1.2.0.
