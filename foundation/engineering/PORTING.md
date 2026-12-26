# Porting notes

Sembery reimplements SmartPLS 4's PLS-SEM workflow in Rust. This file records
how each algorithm maps to the SmartPLS 4 documentation
(texts/algorithms_en_EN.md in smartpls4.jar and the shipped sample projects),
which choices were made where the documentation is silent, and which
approximations remain.

## Architecture

- **pls-core**: data handling, model resolution, PLS estimation (with WPLS and
  PCA weighting), resampling and prediction, advanced PLS analyses, regression
  and PROCESS analyses, segmentation, copula correction, GSCA, OrdPLS, CTA-PLS,
  CB-SEM/CFA and sample-size utilities. No IO or UI dependencies.
- **pls-io**: project files (JSON), CSV/TXT/Excel/SPSS import with mean
  replacement or casewise deletion, and report rendering/export (HTML,
  Markdown, CSV, Excel, Word). v1.10.1 hardens `write_atomic` with unique
  `.sembery_tmp` staging, Windows transient-rename retry/backoff, Unix folder
  flush and `sweep_temp_files` (ported from craft-libs `craft-atomic`, credited).
- **pls-testkit**: test-only (`publish = false`) internal helper for hostile
  parser sweeps (deterministic mutations/truncations, worker catch_unwind and
  10 s per-case timeout; adapted from craft-libs `craft-testkit::hostile`).
- **pls-cli** (binary `sembery`): command-line analyses and report export.
- **pls-gui** (binary `sembery-gui`): egui desktop app redesigned with Material 3
  / Material You tokens (see [PRODUCT.md](../product/PRODUCT.md) and [DESIGN.md](../design/DESIGN.md)): Overview, Data, Model
  editor, Results browser, Analysis launcher and Report export views. v1.1.0 additions:
  live validation (`validation.rs`), Preferences persistence (`prefs.rs`),
  EN/ID localization (`i18n.rs`), bundled CC0 UI sounds (`sounds.rs` + `assets/sounds/`), 8 theme sets
  with procedural matte grain (`theme.rs`, `widgets.rs`), graph PNG/SVG export
  dialog, data filter/hide-columns and data groups, and a file-change check on
  save/autosave. v1.2.0 additions: DPI-correct interface zoom (75%–175% on top of
  the Windows display scale via `ctx.set_zoom_factor`), categorized modal Settings
  (`main.rs`, `widgets.rs`), motion system and Exaggerated flip-tile theme
  transition (`motion.rs`), window geometry persistence with monitor validation
  (`prefs.rs`, `main.rs`), diagnostics/rotating log/crash flag (`diagnostics.rs`),
  GitHub Releases update check via system `curl` (`update.rs`), app
  icon (`icon.rs`; embedded VectorCraft assets with `.ico`/`.res` since v1.9.0),
  expanded localization (492 keys), AccessKit labels/keyboard
  operation, unsaved-changes close prompt and `--version`/`--help` + new
  verification flags. v1.3.0 additions: per-event selectable UI sounds (4 events
  x None + 8 clips from 32 bundled Kenney CC0 clips; `widgets::dropdown`,
  Settings > Sound per-event rows with preview), non-blocking triangle-flip
  theme transition (`motion.rs`), interface zoom slider with a detached-island
  drag micro-animation (`widgets::zoom_slider`/`ZoomSliderState`,
  `AnimationLevel::zoom_release_seconds`), localization expanded to 526 keys
  and the `--sound-menu-open` verification flag. v1.4.0 additions: in-app
  self-updater in `update.rs`/`main.rs`/`prefs.rs` (release asset parsing,
  `UpdateState` machine, auto-update toggle default on with interval
  1/6/12/24/72/168 h and legacy `check_updates` migration, `stage_async`
  download via system `curl.exe`, pure-Rust `sha256_hex`/`sha256_file` compared
  to `SHA256SUMS.txt`, safe `zip` extraction under
  `%LOCALAPPDATA%\Sembery\updates\v<version>\app`, save-before-restart guard,
  install-dir writability probe, `apply_update_and_restart` +
  `spawn_apply_helper` copying the app to `sembery-updater.exe` and spawning
  `--apply-update --staged <dir> --target <dir> --pid <pid> --version <v>
  [--project <path>]`; helper entry at top of `main()` waits for the PID,
  backs up, replaces files via temp + rename with retries/rollback, keeps
  unrelated user files, cleans staging and relaunches the GUI with the
  project), localization expanded to 548 keys, the per-user Inno Setup script
  `apps/sembery/installer/sembery.iss`, release workflow zip + installer +
  `SHA256SUMS.txt` with pinned Inno Setup 7.1.1 and optional PFX signing hook,
  and `docs/CODE_SIGNING.md` (SmartScreen/signing guidance). v1.5.0 additions:
  Phase 1 invite-gated distribution — `update.rs` parses only the encrypted
  pack (`sembery-pack-*-windows-x86_64.enc`) and `keyring.json` release
  assets (plain zip/SHA256SUMS ignored), fetches the live keyring, requires
  version/pack match, loads the DPAPI-protected invite key, verifies the
  Ed25519 keyring signature and unwraps the per-version pack key, downloads
  the `.enc` pack via system `curl`, verifies SHA-256 against the signed
  keyring, decrypts via `pls-dist` and safely extracts into staging before
  the unchanged swap/relaunch helper; the installer `installer/sembery.iss`
  is gated (contains only `sembery-gate.exe`, Activation wizard page runs
  `check`/`unlock`, decrypts the pack into `{app}`, saves the invite key,
  supports `/KEYFILE=`/`/KEY=`); details in
  [`docs/INVITE_DISTRIBUTION.md`](../../docs/INVITE_DISTRIBUTION.md).
  v1.6.0 additions: interface zoom drag is tracked in physical pixels
  (`start_ppp`, physical track bounds, raw pointer events converted with the
  previous pass points-per-point in `last_ppp`) so live zoom changes no longer
  feed stale logical pointer coordinates back into the value; scale sliders use
  continuous 1% steps and shared minus/value/plus 5% step controls (Interface
  zoom, Text size, and Intensity/Speed via `widgets::slider`); theme changes
  now capture the real outgoing/incoming UI via `ctx.request_screenshot` +
  `load_texture` and draw two-sided textured UI triangles (old base/front
  faces + new back/completed slices in two textured meshes; crossfade at
  Minimal/Balanced, coarse 64 px flip at Dynamic, full fine 32 px flip at
  Exaggerated, instant Off; paint-only Tooltip overlay, input press finishes
  it; `--flip-preview` runs the same capture pipeline frozen at a progress).
  v1.7.0 additions: theme-transition capture now uses pre-cover paint
  callbacks instead of `ctx.request_screenshot` (which executes after the
  next paint and let the new theme show uncovered for one or two frames plus
  readback stall): `CapturingOld` reads the old UI framebuffer at the end of
  the first post-click frame, `CapturingNew` renders the target theme live,
  adds a pre-cover readback callback to capture the incoming UI and paints the
  full-window old-UI cover over it in the same frame on `Order::Debug`
  (always last); `Playing` then starts the textured flip overlay with
  `started` stamped on the capture frame. `push_screen_capture_callback` uses
  `eframe::egui_glow::CallbackFn` + `Painter::read_screen_rgba`; the framebuffer
  never reaches the display uncovered with the new theme. Test `old_ui_cover_is_opaque_header_to_footer_full_window`.
  v1.9.0 additions: embedded VectorCraft brand icon (SVG source + pre-rasterized 256 px PNG decoded with the existing `image` crate for `IconData`/`ColorImage`; multi-size `.ico` and precompiled `.res` with version metadata linked into `sembery-gui.exe` and `sembery.exe` by `build.rs` on MSVC Windows; installer `SetupIconFile`) and a toolbar/view-bar layout pass across every tab and Settings (single 36 px control row, leading context/search, trailing primary/overflow, popovers, collapsible sections, status-bar messages; research cited in `docs/TOOLBARS.md`). No new crates. v1.8.0 additions: click, drag and modifier interaction pass across all tabs (see [`docs/INTERACTIONS.md`](../../docs/INTERACTIONS.md) for the full action/behaviour/tab map and research citations): `canvas.rs` adds empty-canvas drag pan, middle-drag and Space+drag pan, Shift+drag box select with Ctrl+Shift additive, Shift/Ctrl+click multi-select, Ctrl+Shift+click connected selection, Alt+drag ghost duplicate, selection-aware node/path/canvas context menus, hint line and cursor states; `main.rs` adds clickable Sembery logo (home to Overview), clickable stat tiles/chips/status readouts, Shift+click Save as, recent-project menus, Data row/header selection/sorting/copying/context menus, `Ctrl+D` duplicate, `Ctrl+A`/`Esc` in Data and `Ctrl+Enter` current-analysis run, plus helper tests; `views.rs` adds inspector multi-select chips, result chips and analysis descriptions; `widgets.rs` makes `stat_tile` clickable and `render_table` sortable/copyable. Tests `row_selection_single_toggle_and_shift_range` and `duplicate_construct_names_stay_unique` (pls-gui 34 tests).
- **pls-dist** (library): invite-gated distribution primitives for Phase 1.
  Master secret (32 random bytes, outside the repo and in GitHub Actions
  secret `SEMBERY_PACK_MASTER`) derives via HKDF-SHA256 (salt `sembery-v1`)
  an Ed25519 keyring signing key (`keyring-signing-ed25519`; public key
  embedded from `distribution/keyring_public.txt`) and a 32-byte per-version
  pack key (`pack-v1:<version>`). Invite keys are 20 random bytes (160 bits)
  encoded as Crockford base32 in 8 groups of 4 with `SMBR-` prefix
  (normalization accepts lowercase/spaces/hyphens and maps I/L→1, O→0);
  X25519 secret = HKDF-SHA256(seed, salt `sembery-invite-v1`, info
  `x25519-secret`), recipient id = first 16 hex chars of SHA-256(public key).
  Keyring entries `{id, ephemeral_public_key, nonce, wrapped_key}` use a
  random ephemeral X25519 ECDH → HKDF(salt=recipient_public, info
  `pack-key-wrap-v1|<version>|<id>`) → ChaCha20-Poly1305 (AAD
  `sembery-pack-key-v1|<version>|<id>`); the keyring `{format, version,
  pack_asset, pack_sha256, entries, signature}` is signed with Ed25519 over
  canonical JSON of the unsigned fields (pack SHA-256 is covered by the
  signature); packs are `SEMBERY-PACK-V1` + 12-byte nonce +
  ChaCha20-Poly1305 ciphertext (AAD `sembery-pack-v1|<version>`). Includes
  safe zip extraction (`enclosed_name` + `Normal` components only, 350 MB
  cap) and Windows DPAPI (`CryptProtectData`, current-user, UI forbidden)
  invite-key storage at `%APPDATA%\Sembery\invite.dat` (plain fallback
  non-Windows). 6 unit tests (including DPAPI/secret protection roundtrip).
- **sembery-gate** (binary `sembery-gate.exe`): installer helper + maintainer
  key tool. Installer commands `check` (exit 0 valid, 1 invalid/revoked, 2
  network/other) and `unlock` (fetch keyring, verify/unwrap, download `.enc`
  via system curl, verify SHA-256 vs signed keyring, decrypt, extract to
  target, require both exes, save DPAPI invite key; env overrides
  `SEMBERY_KEYRING_URL`/`SEMBERY_RELEASE_BASE` default to
  `https://github.com/berliandro/Sembery/releases/latest/download/keyring.json`
  and `.../releases/latest/download`). Maintainer commands `issue --label`,
  `revoke --label`, `keyring --version ... --pack-asset ... --pack-sha256 ...
  --recipients ... --out ... [--master-file]` (verifies master matches
  embedded public key) and `pack --version ... --input-zip ... --out ...
  [--master-file]`. Committed public files: `distribution/keyring_public.txt`
  and `distribution/recipients.json` (initial recipients patrick, jeremy,
  guest-1); private master and invite ledger live outside the repo
  (`C:\Users\nberl\.sembery-distribution\master.key`,
  `invite-keys.json`).

## Algorithm mapping

| SmartPLS routine | Sembery module | Notes |
| --- | --- | --- |
| PLS (Mode A/B, path/factor/PCA weighting) | `algorithm.rs` | Wold's procedure on standardised indicators with project tolerance and iteration cap. PCA weighting uses the leading principal component of adjacent construct scores as the inner proxy. |
| Weighted PLS (WPLS) | `weighted.rs` | Sampling weights enter weighted standardisation, covariances, least-squares regressions, R2, VIF, f2, HTMT, reliability and SRMR. |
| PLSc / PLSc bootstrap | `advanced.rs`, `partials.rs` | rho_A correction of construct correlations and loadings; bootstrap discards inadmissible reliability solutions. |
| OrdPLS / OrdPLS bootstrap | `ordpls.rs` | Polychoric (two-step ML with bivariate-normal CDF by Gauss-Legendre integration) and polyserial correlations; PLS on a deterministic synthetic sample reproducing the ordinal correlation matrix; bootstrap recomputes the correlations from resampled rows. |
| Bootstrapping | `resample.rs` | Defaults 10,000 samples + percentile intervals; BiasCorrected/BCa (jackknife acceleration)/Studentized (jackknife SE) options; optional one-sided p; t/p for direct/indirect/total paths, loadings, weights, alpha/rho_A/rho_C/AVE, HTMT and R2. |
| Blindfolding | `resample.rs` | Cross-validated communality Q2 (construct scores from remaining indicators) and redundancy Q2 (structural prediction of endogenous construct scores). |
| PLSpredict / CVPAT / CVPAT comparison | `resample.rs` | k-fold cross-validation, RMSE/MAE/Q2, LM benchmark; paired loss t-test; AIC/BIC Gaussian-loss proxy and Akaike weights for model comparison. |
| IPMA | `advanced.rs` | Importance from total effects; construct and indicator performance rescaled from a user-supplied theoretical min/max or the observed indicator range. |
| MGA / bootstrap MGA / MICOM | `advanced.rs`, `partials.rs`, `micom.rs` | Parametric Welch t, permutation test, bootstrap difference intervals and p; MICOM permutation invariance steps. |
| NCA | `advanced.rs` | CE-FDH step ceiling, CR-FDH OLS line through CE-FDH corner points, CR-LP supporting line maximising the empty area above a non-negative-slope line; permutation p. |
| CTA-PLS | `cta.rs` | All quartets of reflective candidates with >=4 indicators, three non-redundant tetrads per quartet, bootstrap CI and two-sided bootstrap p, reflective/formative/inconclusive verdict. |
| FIMIX-PLS | `fimix.rs` | EM mixture over class-specific structural equations (intercepts, slopes, residual variances), multiple random starts, AIC/CAIC/BIC/HQ and normalised entropy; BIC/AIC selection across 1..C. |
| PLS-POS | `pos.rs` | Deterministic hill-climbing assignment maximising the sum of endogenous R2 (or group-size-weighted R2) with a minimum-group-size safeguard. |
| PROCESS / regression bootstrap | `process.rs` | Total, mediator and outcome OLS equations with optional standardisation and control variables; bootstrap a*b indirect effects; case-resampling regression bootstrap. |
| Linear / logistic regression | `advanced.rs`, `logistic.rs` | OLS with classical SEs; Newton-Raphson IRLS logistic regression with Wald z/p, McFadden R2, accuracy and AUC. |
| Gaussian copula | `copula.rs` | Rank-based normal-score copula term (Phi^-1(F_hat(x))); regression control-function with bootstrapped coefficients; PLS-SEM adds a GC construct per selected path with bootstrapped copula and corrected path coefficients; Cramer-von Mises non-normality statistic. |
| Moderation / mediation / higher-order | `moderation.rs`, `partials.rs`, `higher_order.rs` | Two-stage product indicator; direct/total/specific indirect effects with bootstrap; two-stage higher-order constructs via library API and CLI `higher-order` with a second-stage ModelSpec JSON file. |
| GSCA / GSCA bootstrap | `gsca.rs` | Alternating least squares over weights, loadings and paths minimising the combined measurement+structural residual sum of squares with unit-variance components; fit index and bootstrap of paths/loadings/weights. |
| CB-SEM / CFA / bootstrap / MGA / invariance / model comparison | `cbsem.rs` | Covariance (or mean-and-covariance for invariance) ML with BFGS and numerical gradients; first loading fixed to 1 for identification when a block has >=2 indicators, single-indicator constructs carry zero error; exogenous latent covariances via Cholesky with positive diagonal; endogenous residual variances; full loading matrix supporting cross-loadings and full error covariance matrix supporting correlated residuals (invariance sharing follows loadings/errors); chi2/df/p/CFI/TLI/RMSEA/SRMR/GFI; bootstrap and multigroup bootstrap; configural/metric/scalar/strict invariance with chi-square difference tests; LR/AIC/BIC model comparison. |
| PCA / sample size | `pca.rs`, `power.rs` | Jacobi eigen decomposition of the correlation matrix; Kock-Hadaya inverse square root method. |

## Deliberate choices and approximations

- Indicators are standardised with the sample standard deviation (n - 1), which
  reproduces the published corporate reputation reference values.
- Random draws use `rand_chacha` with caller-supplied seeds, so bootstrap,
  permutation and EM results are reproducible.
- Missing values: mean replacement (default) or casewise deletion
  (`MissingStrategy`), applied by CSV, Excel and SPSS readers.
- `OrdPLS` computes the ordinal correlation matrix only for model indicators and
  uses a deterministic synthetic sample (Cholesky factor times normal draws) to
  feed the existing PLS engine; scores are therefore correlation-structure
  scores, not original-row scores.
- `FIMIX-PLS` uses the structural model only (endogenous equations on PLS
  construct scores), matching the SmartPLS description of heterogeneity in the
  inner model.
- `PLS-POS` objective is unweighted sum of R2 or group-size-weighted R2, with a
  default minimum group size of max(5, n/(4*groups)); SmartPLS exposes
  `SUM_OF_R_SQUARES`, `SUM_OF_ALL_R_SQUARES` and weighted variants and a local
  construct option; Sembery optimises across all endogenous constructs.
- CB-SEM scope: cross-loadings and correlated residual covariances are
  supported (`CbSemOptions::cross_loadings`, `correlated_residuals`; CLI
  `--cross-loading`, `--correlated-residual`; GUI fields). Still not modelled:
  higher-order factors, causal/formative indicator options and FIMIX inside
  CB-SEM. Basic estimation is covariance-based (mean structure is added for
  invariance tests). CB-SEM model comparison uses the same data and indicator set.
- NCA CR-LP is a clean-room supporting-line procedure (not documented as a
  SmartPLS default ceiling); CE-FDH and CR-FDH follow the SmartPLS documentation.
- The GUI runs analyses synchronously and writes the same JSON files as the CLI,
  so either front end can inspect the other's saved results.
- Procedural matte texture (Matte carbon, Meteorite): dependency-free, painted in
  code by `widgets.rs::paint_matte_texture` (deterministic light/dark micro-dots
  seeded from grid coordinates; root background/panels transparent under the texture,
  canvas can also paint grain). No image assets.
- Bundled UI sounds: `sounds.rs` embeds 32 short OGG Vorbis clips from
  **Kenney Interface Sounds** (CC0 1.0, https://kenney.nl/assets/interface-sounds)
  under `crates/pls-gui/assets/sounds/<original-file-name>.ogg` (~216 KB total;
  the old `tap/success/notify/error.ogg` names were replaced by the original
  pack names; rewritten `CREDITS.md` has the full 32-row event/bundled/original/
  size table; no attribution required). `SoundEvent::{Tap, Success, Notify, Error}`
  each offers **None** plus 8 clips (9 choices per event): Tap click_001-005 and
  tick_001/002/004; Success confirmation_001-004, glass_001/002/005 and bong_001;
  Notify pluck_001/002, select_001/003/004, drop_002 and toggle_001/004; Error
  error_001/002/004/005/006/007 and question_002/003. Defaults: click_001 (Tap),
  confirmation_001 (Success), pluck_001 (Notify), error_001 (Error). Preferences
  store `sound_tap`, `sound_success`, `sound_notify`, `sound_error` as
  `Option<String>` (None silences that event; unknown ids fall back to the
  event default); `sounds::configure` is called from `apply_preferences_to`;
  `play_event(event, enabled)` handles status events (Tone::Success/Info/Error
  map to Success/Notify/Error), `play_tap` maps widget feedback to Tap, and
  `preview(id)` plays a clip regardless of toggle/selection for Settings Play
  buttons and auto-preview on selection. Pure-Rust `lewton`/ogg decodes each
  clip once into cached 16-bit mono WAV buffers (`Box::leak` slices in a
  `Mutex<HashMap>`); Windows winmm `PlaySoundW` plays asynchronously. Off by
  default (Settings > Sound toggle); non-Windows no-op; no runtime fetch; no new
  dependencies (still only `lewton 0.10` + `ogg 0.8`).
- Localization: `i18n.rs` global `tr` lookup, `Lang::{En, Id}` (default English),
  568 dictionary entries with English fallback (v1.10.0 adds 16 project/recovery entries to the prior 552; 492 in v1.2.0; 526 in v1.3.0
  with the Sounds per event section title/description and 32 sound option
  labels; v1.4.0 adds 22 entries for Auto-update, interval labels, updater
  states/buttons and the save guard; v1.6.0 adds 4 step-button labels and
  updates the 4 motion-level description keys and active-transition label).
  Coverage includes shell/chrome, settings/dialogs/shortcuts/overview/data/
  report chrome, Model view/toolbar/inspector, Results, Analysis launcher/form
  labels/descriptions and validation errors (`views.rs`, `analysis.rs`,
  `main.rs`); English fallback remains for dynamic `format!`/error strings,
  result file display names and `pls_io` report section titles/notes; technical
  statistical notation stays standard.
- Preferences persistence: `%APPDATA%/Sembery/preferences.json`
  written atomically through `pls_io::write_atomic` (v1.10.1: unique
  `.sembery_tmp` staging, `sync_all`, Windows transient-lock rename retry;
  replaced the earlier JSON temp/copy fallback); corrupt files are backed up
  to `preferences.corrupt.json` and logged; UTF-8 BOM is stripped; values are
  sanitized and legacy files migrate (old absolute `ui_scale` resets to 1.0;
  boolean `animations = false` maps to `AnimationLevel::Off`). Stores theme,
  language, animation level + intensity/speed, sounds toggle and per-event
  sound selections (validated per event; None preserved; unknown id resets to the
  event default; Reset all restores the default selections), relative `ui_scale`
  (0.75–1.75), `font_scale` (0.8–1.4), high contrast, snap/grid, rows per page,
  autosave, reopen-last, restore-window, auto-update toggle `auto_update`
  (default true; legacy `check_updates` migrates in `Preferences::load`) and
  check interval `update_interval_hours` (values [1, 6, 12, 24, 72, 168],
  default 24, sanitized to the nearest allowed value by
  `sanitize_update_interval`; const `UPDATE_INTERVALS`), window size
  (OS logical px at 100% zoom), position and maximized state. Edited in the modal
  Settings window (top-bar Settings button or Ctrl+,) with instant apply and
  auto-save. The DPAPI-protected invite key is stored separately by `pls-dist`
  at `%APPDATA%\Sembery\invite.dat` (not in `preferences.json`).
- Display scaling and zoom (v1.6.0): v1.2 calls `ctx.set_zoom_factor(prefs.ui_scale)`
  instead of `set_pixels_per_point`; egui computes
  `pixels_per_point = zoom_factor * native_pixels_per_point`, so interface zoom
  is an explicit multiplier on the Windows per-monitor scale (winit 0.30.13
  Per-Monitor V2). Zoom is 75%-175% in continuous 1% slider steps (prefs
  sanitize to 0.01) via the Settings > Appearance "Interface zoom" slider
  (`widgets::zoom_slider`, custom-painted rail/fill/knob, minus / value / plus
  step controls; state `ZoomSliderState`); Text size uses the same shared scale
  row (`widgets::slider`, 80-140%, 1% steps, same controls). Dragging the
  rail/knob hit area (about 14 px; label, badge and step-button presses do not
  start a drag) pins the row as a floating rounded island on `Order::Tooltip`
  (lift + soft layered shadow + thin outline, helpers `paint_zoom_hole`/
  `paint_zoom_island`/`paint_zoom_contents`/`paint_zoom_shadow`) at fixed
  physical screen position/size (`start_ppp / current pixels_per_point` scale
  factor on the stored start row rect) while the rest of the GUI scales live
  from `prefs.ui_scale` every drag frame; a rounded cut-out matching the modal
  surface marks the inline slot. Drag positions are tracked in physical pixels:
  physical track bounds from the press frame, pointer physical x derived from
  raw `PointerMoved`/`PointerButton` events using the previous pass points-per-
  point (`last_ppp`), and values quantized in 1% steps against that fixed track;
  stale logical pointer coordinates from a live zoom change can no longer feed
  back into the value (the old 75%/175% runaway and flicker are gone). On
  release the island enters a settle phase interpolating row rect and content
  scale to the new in-place layout rect with ease-out cubic, quadratic lift
  decay and fading opacity/shadow/outline (cut-out border fades too) before the
  normal inline slider resumes; re-grabbing during settle starts a new drag;
  Off or zero duration re-glues immediately. Motion: lift = `motion::travel(8.0)`
  (about 4 pt Balanced, 0 Off, 1.4 pt Minimal, 5.8 pt Dynamic, 8 pt Exaggerated,
  scaled by intensity), shadow strength = `level.amplitude() * intensity`,
  lift-in uses style timing, and release settle base durations are Off 0 s /
  Minimal 0.08 s / Balanced 0.16 s / Dynamic 0.20 s / Exaggerated 0.26 s
  divided by Speed (`AnimationLevel::zoom_release_seconds`). Keyboard Arrow
  keys work when focused (inline, immediate, 1% scale steps); AccessKit
  `Role::Slider` label "Interface zoom: N%" and button labels are present;
  preferences save once the interaction settles (step buttons save immediately);
  Reset zoom and Ctrl+= / Ctrl+- / Ctrl+0 (5% steps) and the status-bar "UI N%"
  readout with tooltip remain. Screenshot dimensions are physical pixels
  (2160x1380 at 150% = 1440x920 logical points). No screenshot captures the
  transient drag (`preferences.png` shows the slider at rest with controls).
- Motion and theme transition (v1.7.0): `motion.rs` holds the five animation
  levels, intensity/speed, dialog/view tweens and `ThemeTransitionPlan`/
  `ThemeTransitionKind` (`AnimationLevel::theme_transition_plan`: Off None,
  Minimal/Balanced Crossfade 0.12/0.20 s, Dynamic TriangleFlip 64 px 0.60 s,
  Exaggerated TriangleFlip 32 px 0.85 s; Speed divides durations). In `main.rs`,
  `ThemeTransition` stages CapturingOld -> CapturingNew -> Playing:
  * `CapturingOld`: the old theme stays live; `push_screen_capture_callback`
    adds an `egui_glow::CallbackFn` on `Order::Debug` whose
    `Painter::read_screen_rgba` reads the outgoing UI framebuffer at the end of
    the frame (no new theme is shown). `--flip-preview` waits
    `settle_frames = 3` first.
  * `CapturingNew`: the old image is uploaded as a texture, the target theme
    is installed/saved/logged and rendered live under an old-UI full-window
    cover on `Order::Debug`; a pre-cover callback shape reads the incoming UI
    framebuffer at the end of the frame BEFORE `paint_old_ui_cover` paints the
    opaque old-UI quad over it, so the framebuffer never reaches the display
    uncovered with the new theme. A 1.5 s per-stage deadline falls back to an
    instant switch.
  * `Playing`: the incoming image is uploaded; the overlay on `Order::Debug`
    (always painted last, paint-only, no Sense/widget, never captures input)
    shows the old-UI base + two-sided textured triangles from
    `ThemeTransitionMeshes::build`: each triangle flips in place around its
    centroid (vertical scale `|1 - 2*local|`) with the front face showing the
    old UI texture slice (vertex UVs mapped from original screen position) and
    the back face the new UI texture slice; completed triangles draw full
    new-UI slices so pieces glue seamlessly into the new theme. Wave spreads
    from the top-right corner (stagger 82% / flip 18%); grid from physical
    pixels `cols = clamp(round(physical_w / cell_px), 8, 72)`,
    `rows = clamp(round(physical_h / cell_px), 6, 48)`, alternating diagonal
    `(col+row)%2`; two textured meshes/draw calls (old base + front band, new
    back/completed slices, capacity reserved), `ctx.request_repaint()` while
    active. `started` is stamped on the CapturingNew frame so the flip is
    already in motion on the first Playing frame. Any pointer/key press during
    Playing finishes the overlay immediately so live interaction is visible.
    Crossfade draws old full-screen quad + new full-screen quad with alpha
    progress. `--flip-preview <theme>:<progress>` runs the same callback
    capture pipeline at startup and freezes the real transition at that
    progress (theme_flip.png uses `classic:0.40` with `--theme aurora`; since v1.10.0 `classic` maps to Sembery and one covered settle frame lets egui adopt incoming styles before capture).
  High-speed 60 fps desktop capture around a real click confirmed the old theme
  stays on screen through capture (old-match >= 0.997), the first mixed flip
  frame has only ~4% flipped area, and no new-theme-only frame appears before
  the flip starts.
- SmartPLS 4 parity pass (post-v1.10.1, 2026-12-22): `algorithm.rs` adds `inner_vif_predictors`, `r2_adjusted` (1-(1-R2)(n-1)/(n-p-1) for p predictors), and `ModelFitIndices` (estimated/saturated SRMR, squared Euclidean d_ULS, geodesic d_G via symmetric similarity eigenvalues, Chi-square=(n-1)*ML discrepancy, NFI vs independence benchmark; exact SmartPLS reference parity for d_ULS/d_G/NFI/df remains UNVERIFIED; estimated construct correlations use (I-B)^-1 with free exogenous correlations and residual variances 1-R2); `resample.rs` adds 10,000 default/Percentile method/BCa/Studentized/two-sided; `formats.rs` adds ImportOptions (delimiter/decimal/missing marker) and MissingStrategy None/Pairwise (NaN + missing-aware `linalg` cov/corr/ols/r_squared; PLS standardisation imputes 0 for convergence); `pls-io/src/lib.rs` adds Project `missing_marker`/`decimal_separator`/`column_renames`/`removed_columns`/`other_models` + model switch/create; `pls-io/src/report.rs` adds VIF/f²/R² adjusted/model fit/cross-loadings sections, SmartPLS threshold tones, HTML tone classes and `sections_from_bootstrap`; GUI adds indicator-first Model panel, Data setup modal/workflow stepper, Calculate popup + validation gate, Results report navigation with tones and multi-model picker; CLI run/report expose new outputs and bootstrap report tables. Tests: pls-core 68 unit + 2 integration (published reference + defaults audit) test, pls-io 27 unit + 4 hostile integration, pls-dist 6 + 3 hostile, pls-testkit 3, pls-gui 47, pls-cli reference 1. Follow-up audit (2026-12-22): added `tests/reference_reputation.rs` verifying 13 paths, 4 R2 and all 13 f2 values against published SmartPLS 4 extended Corporate Reputation outputs (f2 max error <0.0006; confirms full-model latent scores with internally excluded variables per primer ch.6); covariance/correlation matrix import builds a deterministic synthetic raw dataset with exact correlation matrix via Helmert orthonormal basis + Cholesky (`try_read_matrix_file`, AMOS parser); defaults aligned from SmartPLS sample `.settings`: MGA/MICOM permutations 1000, NCA permutations 5000, GSCA max_iterations 3000, CB-SEM max_iterations 1000, logistic max_iterations 1000/tolerance 1e-5, ProcessOptions bootstrap_samples 500; note bundled sample settings store general bootstrap 5000/PERCENTILE_BC while current SmartPLS docs state 10,000/Percentile default (Sembery follows docs and exposes all methods).- Storage hardening and hostile parser tests (v1.10.1): `pls-io` `RenameRetry`/`retry_rename`/`temp_name`/`sweep_temp_files`/`write_atomic_with_retry` and startup/project-load sweeps in `main.rs`; prefs save via shared atomic helper; test-only `pls-testkit::hostile::hammer` with deterministic `Rng`/`mutations`/sampled truncations/worker timeout; sweeps in `pls-io/tests/hostile_inputs.rs`, `pls-dist/tests/hostile_inputs.rs` and `pls-gui` recovery tests. No new external crates; MSRV remains 1.85.
- Project lifecycle, recovery and canvas polish (v1.10.0): `recovery.rs` (RecoverySnapshot, stable FNV-1a keys, atomic draft write/scan/reload); `pls-io::write_atomic` (same-folder temp + `sync_all` + rename) used by Project::save; top-bar Project actions menu and pending close action enum (Quit/CloseProject/OpenProject/ImportData) with Save/Discard/Cancel and `clear_document_state` unload; `tick_autosave` writes drafts after 1.5 s idle with repaint wake-up, explicit Save deletes drafts; startup Recover/Discard/Later modal; `ThemeSet::Sembery` cherry palette with hover/pressed/muted tokens and classic/light aliases; `zoom_slider` top-layer guard; modal backdrop close + click consumption; canvas `CanvasBounds` dynamic boundary, pointer-origin drag state, damped snap spring, pan limits, iOS-style rubber-band `rubber_band_axis` and bounce spring; Data view dataset take/restore, cached row order/widths and clip-rect row/column virtualization; theme transition `new_settle_frames` + incoming full-base tile painting. Research and live verification in `docs/PROJECTS_AND_CANVAS.md`.
- Toolbar and layout system (v1.9.0): top bar (view title/subtitle, icon-only Open/Save/Help, primary Run PLS, update chip), Data view toolbar (Search rows + clear, Columns/Sort/Group popovers, info hint, `…` overflow with Import/Export CSV/Reset/missing-values note, summary strip, fixed-height footer with in-place selection actions + Previous/Next/page-size popover), Model one-row toolbar (`…` for Auto recalc/Snap/Export graph; Problems (N) popover; zoom group), Results picker + Export report, Analysis search/category list + toolbar Run analysis, Report Included results popover + Export format menu + five-section preview, Overview simplified actions/8 chips + View all/collapsible PLS settings, status-bar transient messages, Settings polish. Research in `docs/TOOLBARS.md`.
- Clicks, drags and modifiers (v1.8.0): global shell (Sembery brand -> Overview, nav/project-card tooltips and clicks, Shift+click Save = Save as, status-bar Zoom/UI/F1 readouts), Overview stat tiles and structure/saved-analysis chips, Model canvas (drag empty canvas/middle-drag/Space+drag pan, Shift+drag box select, Ctrl+Shift+drag additive, Shift/Ctrl+click toggle, Ctrl+Shift+click connected component, Alt+drag ghost duplicate then `DuplicateConstructs`, double-click rename/add, right-click selection-aware menus with Shift+Right-click extending selection, path/canvas menus, cursor and two-line hint discoverability) and Data/Results/Report tables (Data custom painted table: click header sort, Shift+click header summary, header menu sort/summarize/hide/copy name, row click/Shift range/Ctrl toggle/Ctrl+Shift additive range, Ctrl+A shown rows, Esc clear, Ctrl+C TSV, double-click copy, row menu copy cell/row/selected rows/filter/summarize/hide/clear, Shift+Right-click extend then menu, selected-rows toolbar and hint; shared `render_table`: header sort, double-click cell copy, right-click Copy cell/row). Research basis and conventions deliberately not copied are recorded in `docs/INTERACTIONS.md`. No new dependencies.
- Window geometry: saved after frame 5 for non-screenshot sessions (debounced
  0.8 s, and on exit) as OS logical size/position at 100% zoom. Restore validates
  the saved position on Windows through inline `extern "system"` FFI to
  `EnumDisplayMonitors`/`GetMonitorInfoW`/`GetDpiForSystem` (no new crate) and
  requires at least 120×72 logical DIP-equivalent px overlap with a monitor work
  area, otherwise the window is centered; non-Windows returns true. Minimum inner
  size 980×660, monitor-size clamp, dirty window title, and an animated
  unsaved-changes close prompt (Save & close / Discard & close / Cancel).
- Diagnostics: `diagnostics.rs` appends UTC-stamped lines to
  `%APPDATA%/Sembery/logs/sembery.log`, rotating to `sembery.log.1` above
  512 KiB. A panic hook writes `crash.flag`; the next launch removes it and shows
  an error banner pointing to Settings > About & updates. Settings shows the
  recent log tail, Copy diagnostics (header + last 40 lines), Open log file and
  Open config folder (`explorer /select`, `open`, `xdg-open`).
- Update check and in-app updater (v1.5.0 gated): `update.rs` runs system
  `curl` on a background thread with `CREATE_NO_WINDOW` on Windows against
  `https://api.github.com/repos/berliandro/Sembery/releases/latest`
  (`Accept: application/vnd.github+json`, `-A Sembery-UpdateCheck`,
  `--connect-timeout 5`, `--max-time 10`), parses
  `tag_name`/`html_url`/`published_at` plus the `assets` array into
  `UpdateInfo { version, url, published_at, pack_asset, pack_url,
  keyring_url }`: it selects the encrypted pack (`sembery-pack-*-windows-x86_64.enc`)
  and `keyring.json` asset URLs; plain zip and `SHA256SUMS.txt` assets are
  ignored. Compares numeric semver (prerelease suffix ignored). `UpdateState`
  covers Idle, Checking, UpToDate, Available(UpdateInfo),
  Downloading(version), Verifying(version), Ready(UpdateInfo, staged_dir),
  Applying(version), Failed(error); `is_busy()` covers
  Checking/Downloading/Verifying/Applying. Auto-update (`auto_update`, default
  on; replaces v1.3 `check_updates`) checks at startup and while running when
  `last_update_check` is missing or older than `update_interval_hours`
  (1/6/12/24/72/168 h, default 24; disabled in screenshot automation);
  last-checked is persisted on UpToDate, Available and check-Failed; manual
  Check now is disabled while busy or Ready; failures are silent in the
  background but shown in Settings; no telemetry. `stage_gated_into` (called by
  `stage_async`) downloads `keyring.json` with system `curl.exe`, parses it,
  requires `keyring.version == release version` and matching `pack_asset`,
  loads the saved DPAPI invite key (`pls_dist::load_invite_key`; a missing key
  tells the user to install with the invite-gated installer), verifies the
  Ed25519 keyring signature and unwraps the per-version pack key (invalid or
  revoked keys map to "This copy is not authorized for updates: ..."),
  downloads the `.enc` pack to the staging folder, verifies its SHA-256
  (`sha256_hex`/`sha256_file`) case-insensitively against the signed keyring's
  `pack_sha256` (mismatch aborts and cleans staging), decrypts with
  `pls_dist::decrypt_pack`, safely extracts with the workspace `zip` crate into
  `%LOCALAPPDATA%\Sembery\updates\v<version>\app` (rejects unsafe paths via
  `enclosed_name` + only `Normal` components, 350 MB cap, requires both
  `sembery.exe` and `sembery-gui.exe`, deletes `update.enc`, cleans up on
  failure). The old plain zip/SHA256SUMS staging helpers and their tests were
  removed; update tests are now 5 (`version_comparison`,
  `release_json_parsing`, `sha256_matches_known_vectors`,
  `gated_stage_requires_valid_invite_and_verifies_checksum`,
  `staged_files_replace_target_and_leave_no_temp_files`). Auto-update ON
  stages automatically but waits for the user's click on **Restart & update**
  or the top-bar **Restart for vX** chip; auto-update OFF runs
  download/verify/stage from **Update & restart** and applies when Ready.
  `apply_update_and_restart` auto-saves a dirty saved project, blocks restart
  with "Save the project before restarting to update." when an unsaved new
  project cannot be saved or a save conflicts, probes the install dir for
  writability (read-only error suggests the per-user installer), copies the
  running exe to `updates\sembery-updater.exe` and spawns it with `--apply-update
  --staged <dir> --target <dir> --pid <pid> --version <v> [--project <path>]`;
  the helper entry at the top of `main()` waits for the PID to exit (Windows
  kernel32 `OpenProcess(SYNCHRONIZE)`/`WaitForSingleObject` 30 s/`CloseHandle`
  + 300 ms grace), backs up target files to `updates/backup-<pid>`, copies
  staged files to temp `.<name>.sembery-new` then renames over the destination
  with retries (25 × 120 ms) for file-lock release, rolls back on failure,
  keeps unrelated user files, removes backup and staged dirs and relaunches
  `sembery-gui.exe` with optional `--project` (failure shows native
  `MessageBoxW` on Windows and exits 1). Requires network access, `curl.exe`
  on PATH and a Release carrying the encrypted pack asset and `keyring.json`;
  self-update works from v1.5.0 onward; v1.4.0 and older cannot parse gated
  assets and need one manual gated install. Revocation blocks new installs and
  future in-app updates via the live keyring, but already-installed copies are
  not remotely disabled (no phone-home). Source remains public under
  `MIT OR Apache-2.0` (Phase 1 gates ready-to-run artifacts, not source
  builds); dev/source builds without a saved invite key cannot auto-update and
  show a clear message.
- Installer and release assets (v1.5.0 gated): `apps/sembery/installer/sembery.iss`
  (Inno Setup 7.1.1, compatible with 6.3+) installs per-user to
  `{localappdata}\Programs\Sembery` with `PrivilegesRequired=lowest` (no
  admin/UAC), `ArchitecturesAllowed=x64compatible`,
  `InstallIn64BitMode=x64compatible`, `MinVersion=10.0`, lzma2/max solid,
  OutputBaseFilename `sembery-v{#AppVersion}-windows-x86_64-setup`, Start Menu
  group + uninstall shortcuts, optional desktop shortcut (unchecked default),
  uninstall entry + app icon, and `[UninstallDelete]` for `{app}`; no file
  associations. The installer contains **no app binaries**: `[Files]` has only
  `sembery-gate.exe` (`dontcopy`) and the Pascal wizard. `InitializeWizard`
  extracts the temporary helper and adds an Activation wizard page
  (`CreateInputQueryPage` after SelectDir, password field "Invite key:").
  `NextButtonClick` writes the key to a temp file and runs `sembery-gate check`
  hidden; failure shows a message box and blocks Next. `CurStepChanged(ssInstall)`
  runs `sembery-gate unlock` hidden to fetch the signed keyring, download and
  verify the encrypted pack, decrypt it into `{app}` and save the DPAPI invite
  key for updates; failure aborts install. Silent automation supports
  `/KEYFILE=<path>` and `/KEY=<invite-key>`. Locally tested with file-URL
  env overrides: valid key installs decrypted files + `invite.dat` and
  uninstalls cleanly; bad key exits 1 and leaves no install dir. Pack asset is
  roughly 10 MB; the installer contains no app payload.
  `.github/workflows/release.yml` requires the `SEMBERY_PACK_MASTER` secret
  (job fails if missing), builds `pls-cli`, `pls-gui` and `sembery-gate`,
  optionally signs all three exes and later the setup exe with Windows SDK
  `signtool` (SHA-256 digest, DigiCert RFC 3161 timestamp) when
  `WINDOWS_PFX_BASE64` / `WINDOWS_PFX_PASSWORD` exist (unsigned-notice step
  otherwise), packages the payload zip in `dist/` (never published), runs
  `sembery-gate pack` with `SEMBERY_PACK_MASTER`, hashes the `.enc`, runs
  `sembery-gate keyring` with `distribution/recipients.json` and the hash,
  deletes `payload.zip`, downloads and SHA-256-verifies the pinned Inno Setup
  7.1.1 installer from the official jrsoftware GitHub release, compiles the
  gated installer with `/DAppVersion=<tag without v>`, and writes
  `SHA256SUMS.txt` for the setup exe, encrypted pack and `keyring.json`; the
  workflow publishes only `**/*-setup.exe`, `sembery-pack-*.enc`,
  `keyring.json` and `SHA256SUMS.txt`. No plain zip or plain exe is published;
  historical v1.0.0–v1.4.0 plain release assets were removed from GitHub
  Releases and privately backed up outside the repo. Unsigned releases show
  SmartScreen/MOTW prompts on the setup exe until signed and/or reputation
  builds; the pack `.enc` is data protected by the Ed25519-signed keyring +
  ChaCha20-Poly1305 + SHA-256 checksums rather than Authenticode. See
  `docs/CODE_SIGNING.md` (current status, secrets setup, EV no longer bypasses
  SmartScreen since 2024, Store/Azure Artifact Signing/SignPath/OV options)
  and `docs/INVITE_DISTRIBUTION.md` (architecture, threat model, issue/revoke,
  keyring rotation, release procedure, master backup/rotation, local tests).
- Invite-gated distribution files and keys (v1.5.0): committed public files
  are `apps/sembery/distribution/keyring_public.txt` (Ed25519 verifying key)
  and `apps/sembery/distribution/recipients.json` (labels, ids, X25519 public
  keys only; initial recipients patrick `ba4446fd8f8d34be`, jeremy
  `04d906295c857edf`, guest-1 `eb8267e0721155f5`). The private master secret
  lives outside the repo at `C:\Users\nberl\.sembery-distribution\master.key`
  and in the GitHub Actions secret `SEMBERY_PACK_MASTER`; the private invite
  key ledger lives outside the repo at
  `C:\Users\nberl\.sembery-distribution\invite-keys.json`. Losing the master
  prevents building new keyrings/packs; leaking it requires generating a new
  master, updating the embedded public key (`distribution/keyring_public.txt`
  and its `include_str!` in `pls-dist`), publishing a new release and
  reissuing all invite keys. Local gate tests use `SEMBERY_KEYRING_URL` and
  `SEMBERY_RELEASE_BASE` `file://` overrides; silent installer test uses
  `/KEYFILE=<path> /DIR=<temp>` (do not print keys).
- Embedded brand icon (v1.9.0; cherry in v1.10.0): `icon.rs` decodes `assets/sembery-app-icon-256.png` (pre-rasterized from the VectorCraft SVG source `sembery-app-icon.svg`, recolored cherry `#C24641` in v1.10.0 with `sembery-mark-cherry.svg`/`sembery-mark-white.svg` transparent variants alongside) into `IconData`/`ColorImage`; `build.rs` links the precompiled `assets/sembery-app-icon.res` (multi-size `.ico` + version 1.10.0 metadata) on MSVC Windows; old note (historical): procedural app icon: `icon.rs` drew a 256×256 RGBA icon with 3× supersampling
  (rounded indigo→teal tile and three-node path glyph) once at startup for
  `ViewportBuilder::with_icon`; no raster files. Release builds use
  `windows_subsystem = "windows"`.
- Graph capture: PNG copy/save crops the current canvas view
  (`canvas_view.last_rect * pixels_per_point`) from `request_screenshot`;
  async outcome is picked up by `tick_capture` to update the status banner.
  Background override is plain white (no dot grid); no raster image background.
- File-change check: stamp (modified secs + length) recorded at load/save/autosave;
  conflicts open Overwrite disk / Reload from disk / Cancel.

## Dependencies

- Added in v1.0.0/v1.1.0: `calamine 0.40` (Excel/ODS import), `ambers 0.6` + `arrow-array 57` (SPSS .sav/.zsav import), `rust_xlsxwriter 0.106` (Excel report export), `zip 9` (Word .docx export), `rfd 0.15.4` (native file dialogs), `image 0.25` png feature (GUI screenshot verification and graph PNG save), `lewton 0.10` + `ogg 0.8` (pure-Rust Vorbis decode for the bundled CC0 sound clips; `ogg` arrives transitively via `lewton`); sound playback uses the Windows system winmm API directly. The procedural matte texture adds no assets or crates.
- v1.2.0: no new crates. Window-position validation calls Win32 `EnumDisplayMonitors`, `GetMonitorInfoW` and `GetDpiForSystem` through inline `extern "system"` FFI; the update check invokes system `curl`; the app icon is generated procedurally. `lewton`/`ogg` remain from v1.1 for the bundled sounds.
- v1.3.0: no new crates. `lewton`/`ogg` remain the only sound dependencies (32 bundled CC0 clips decoded with the same pure-Rust path and Windows winmm playback); the sound dropdown and detached-island zoom slider are procedural egui widgets in `widgets.rs`; no other new assets or crates.
- v1.4.0: no new external crates. `pls-gui` now also depends on the workspace `zip = "9"` for safe update extraction — already present in the workspace and lockfile for Word `.docx` export (Cargo.lock updated for the dependency edge only). SHA-256 is pure Rust; downloads use system `curl.exe`; the updater helper uses Windows kernel32 FFI for PID wait and `MessageBoxW`; the installer is an Inno Setup script (`installer/sembery.iss`) compiled in CI, not a Rust dependency.
- v1.5.0: new workspace dependencies for `pls-dist` (and `sembery-gate`/`pls-gui` via `pls-dist`): `x25519-dalek 2.0` (`static_secrets`), `ed25519-dalek 2.1`, `chacha20poly1305 0.10`, `hkdf 0.12`, `sha2 0.10`, `base64 0.22`, plus the existing workspace `zip 9` used for safe zip extraction in `pls-dist`; `pls-gui` adds a path dependency on `pls-dist`. DPAPI storage uses Windows `CryptProtectData` FFI in `pls-dist` (plain fallback non-Windows). Downloads still use system `curl`; the gated installer is Inno Setup + Pascal wizard script, not a Rust dependency.
- v1.6.0: no new crates. Theme transition used egui `request_screenshot`/`load_texture`/`Mesh` UV APIs; v1.7.0 replaces transition capture with `egui_glow::CallbackFn` + `Painter::read_screen_rgba` pre-cover paint callbacks (still no new crates or assets).

## Reproducing checks

Run from `apps/sembery/`:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p pls-cli -- run --project examples/corporate_reputation/project.json
cargo run -p pls-cli -- report --project examples/corporate_reputation/project.json --format all
cargo run -p pls-gui -- --project examples/corporate_reputation/project.json
# GUI flags: --theme sembery|ash-grey|matte-carbon|nightfall|meteorite|aurora|sage|colorblind-dark (legacy classic/light -> sembery, dark -> nightfall), --lang en|id,
#   --ui-scale <0.75-1.75>, --animation-level off|minimal|balanced|dynamic|exaggerated, --settings <category>,
#   --version, --help; verification/dev: --graph-export, --theme-menu-open, --sound-menu-open,
#   --flip-preview <theme>:<progress>, --shortcuts
# internal helper entry (not a public flag): --apply-update --staged <dir> --target <dir> --pid <pid> --version <v> [--project <path>]
# gate tool: cargo run -p sembery-gate -- --help  (check, unlock, issue, revoke, keyring, pack)
# pls-gui unit tests: 46 (theme 1: Sembery palette/aliases; recovery 4: draft roundtrip/scan order/keys/hostile snapshot JSON; canvas 6: SVG export, zoom clamp, dynamic bounds, rubber-band resistance, spring settle, pan limits; diagnostics 2; icon 1: embedded cherry VectorCraft app mark dimensions/#C24641 background/white mark pixels; motion 8: textured dark-to-light seam coverage, level order/parsing, dialog instant profile, level-scaled transition plans, crossfade meshes, textured triangle flip meshes/glue-back, opaque old-UI cover mesh, coarse vs fine density; prefs 5: incl. legacy check_updates migration and 0.01 scale rounding; sounds 2: option counts + 32 clip decode; main 5: window geometry, row selection single/toggle/Shift range/Ctrl+Shift additive range, duplicate construct unique names, Data visible-column/visible-row virtualization helpers; update 5: version comparison, release JSON with gated assets + old zip ignored, SHA-256 vectors, gated staging with valid invite/revoked beta rejected/corrupted pack checksum rejected, staged-file swap; validation 2; widgets zoom 5: continuous 1% drag, physical-pixel pinned drag across live zoom changes, minus/value/plus zoom buttons, label-press rejection, text slider buttons + fine drag); pls-core 62, pls-io 23 unit (incl. 7 atomic-write tests) + 4 hostile integration tests, pls-cli reference 1, pls-dist 6 unit (invite key roundtrip/normalization; keyring active-recipient wrapping with tamper/revoke/stranger rejection; pack roundtrip + wrong key/version/corruption; safe zip extraction; SHA-256 vectors; DPAPI/secret protection roundtrip) + 3 hostile integration tests, pls-testkit 3
# Screenshots: apps/sembery/screenshots/ (33 files at 2160x1380; all 33 refreshed in v1.10.1 against the clean example with an isolated APPDATA: Sembery cherry palette/icon, project actions/recovery wording, version 1.10.1 labels, theme_flip via --flip-preview classic:0.40 --theme aurora with the seam fix and eight theme palette shots; static captures omit transient status-bar messages; no screenshot of transient island drag)
# Localization: 568 entries (16 new v1.10.0 project/recovery strings; 4 new step-button labels in v1.6.0; transition description keys updated); installer: apps/sembery/installer/sembery.iss (Inno Setup 7.1.1, gated); signing guidance: docs/CODE_SIGNING.md; invite-gated distribution: docs/INVITE_DISTRIBUTION.md
```
