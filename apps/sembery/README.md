# Sembery

Sembery is a Rust application for partial least squares structural equation modeling (PLS-SEM) and covariance-based SEM, built as a clean-room SmartPLS 4 reimplementation. The workspace separates the estimation engine (`pls-core`), file/report IO (`pls-io`), a command-line front end (`pls-cli`, binary `sembery`), a Material 3 desktop GUI (`pls-gui`, binary `sembery-gui`) and the invite-gated distribution library/helper (`pls-dist`, `sembery-gate`, binary `sembery-gate`).

Current version: 1.7.0 (no-flash theme transition capture: the new theme never appears before the old-UI triangles flip; interface zoom stability and step controls; real two-sided UI triangle-flip theme transition; still under the Phase 1 invite-gated distribution: releases publish only a gated per-user Inno Setup installer containing just `sembery-gate.exe`, a ChaCha20-Poly1305 encrypted app pack, an Ed25519-signed invitation keyring and `SHA256SUMS.txt`; activation and in-app updates require a valid invite key). See [`CHANGELOG.md`](CHANGELOG.md) for 1.7.0, 1.6.0, 1.5.0, 1.4.0, 1.3.0, 1.2.0, 1.1.0 and 1.0.0 notes and [`docs/INVITE_DISTRIBUTION.md`](../../docs/INVITE_DISTRIBUTION.md) for the distribution design, threat model and key lifecycle.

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
- **GUI (v1.7.0)**: Material 3 / Material You desktop app with Overview dashboard (PLS settings, recent projects, saved analyses), paged Data table (sorting, column summary stats, substring filter across visible columns, Columns menu to hide/show columns, Data groups toolbar generating a deterministic balanced `data_group` column for 2-6 groups, CSV export, import), interactive Model canvas (drag/group-drag constructs, rubber-band box selection, wheel zoom, Space/middle-drag pan, Fit, arrow-key nudge, click-to-connect, reverse/delete paths, context menus, hover tooltips, double-click add/rename, undo/redo, copy/paste, align selected, hide indicators, optional Snap 30px grid and dot-grid toggle, auto layout, auto-recalc, live validation Problems strip with red/amber markers, graph export dialog with Copy PNG to clipboard / Save PNG / Save SVG plus plain-white background override and hide-indicators options, cycle check, saved layout), Results browser for every saved analysis, an Analysis launcher covering 32 analyses, Report export view (HTML, Markdown, CSV, XLSX, DOCX), F1 keyboard-shortcuts modal, categorized Settings modal, 8 theme sets incl. procedural matte grain, ColorblindDark, own Aurora/Sage; EN/ID localization (552 dictionary entries) with English fallback; DPI-correct interface zoom 75%-175% in continuous 1% steps with minus/value/plus controls and a custom slider in Settings > Appearance that detaches into a floating island while dragged (physical-pixel drag tracking keeps the drag pinned while the rest of the GUI scales live, then it settles back into place), text size 80-140% with the same step controls, five motion levels with Intensity/Speed and a real two-sided UI triangle-flip theme transition (outgoing/incoming UI texture slices flipping in place; lower levels crossfade or use coarse triangles; the new theme is captured behind an old-UI cover so it never flashes before the flip), per-event selectable UI sounds (None + 8 bundled clips for each of Tap/Success/Notify/Error, 32 CC0 clips, 216 KB, previews work while notifications are off), persisted window geometry with monitor validation, unsaved-changes close prompt, atomic preferences, rotating diagnostics log and crash banner, GitHub Releases update check with Auto-update preference (default on, 1/6/12/24/72/168 h interval) and gated in-app self-updater (release keyring verification with the saved DPAPI invite key, signed SHA-256 verification of the encrypted pack, ChaCha20-Poly1305 decryption, safe staging and one-click Update & restart / Restart & update, no UAC; revoked/invalid keys are blocked with a clear message), AccessKit labels/keyboard sliders, procedural app icon, file-changed-on-disk dialog, autosave, drag-and-drop import and status bar; legacy light/dark themes map to Classic/Nightfall.

See [`FEATURE_PARITY.md`](../../foundation/engineering/FEATURE_PARITY.md) for the row-by-row SmartPLS 4 mapping and honest scope notes, [`PORTING.md`](../../foundation/engineering/PORTING.md) for the algorithm mapping, and [`PRODUCT.md`](../../foundation/product/PRODUCT.md) / [`DESIGN.md`](../../foundation/design/DESIGN.md) for the GUI product and design context.

## Settings, motion and desktop features (v1.7.0)

### Display scaling and interface zoom

- The GUI follows the Windows per-monitor display scale (winit Per-Monitor V2) instead of forcing 1.0 physical px per point; `ctx.set_zoom_factor` makes interface zoom a multiplier on top of the display scale.
- Interface zoom: 75%-175% in continuous 1% slider steps via the custom-painted **Interface zoom** slider (`widgets::zoom_slider`, state `ZoomSliderState`) in Settings > Appearance: label on the left, rail + filled progress + primary knob in the middle, and **minus / value / plus** step controls on the right (5% button steps), matching the Text size slider (80-140%, also 1% slider steps with minus/value/plus controls). Dragging the rail/knob (about 14 px hit area; presses on the label or controls do not start a drag) detaches the row into a floating rounded island pinned to its physical screen position/size (lift + soft layered shadow + thin outline) while the rest of the GUI scales live underneath because `prefs.ui_scale` updates every drag frame; a rounded cut-out marks its normal slot. Drag positions are tracked in **physical pixels** (`start_ppp`, physical track bounds, pointer physical x, and the points-per-point that produced the pass's raw pointer events) so a live zoom change never feeds stale logical pointer coordinates back into the value — pressing 125% holds 125%, and dragging follows the pointer smoothly without flicker or runaway to the limits. On release the island settles with ease-out cubic scaling/lerp into the new in-place layout, lift decays quadratically and opacity/shadow/outline fade as it re-glues inline (re-grab during settle starts a new drag; Off re-glues immediately). Motion-aware: lift = `motion::travel(8.0)` (about 4 pt Balanced, 0 Off, 1.4 pt Minimal, 5.8 pt Dynamic, 8 pt Exaggerated), shadow = level amplitude × intensity, lift-in uses style timing, settle base durations Off 0 s / Minimal 0.08 s / Balanced 0.16 s / Dynamic 0.20 s / Exaggerated 0.26 s divided by Speed. Keyboard Arrow keys work when focused (inline, immediate, 1% steps), AccessKit exposes `Role::Slider` label "Interface zoom: N%" and labels for the step buttons, preferences save once the interaction settles; Reset zoom remains below, global Ctrl+= / Ctrl+- / Ctrl+0 shortcuts (5% steps) and the status-bar "UI N%" readout with tooltip remain. Settings shows Windows display scale, interface zoom and effective scale; preferences sanitize interface and text scale to 0.01. No screenshot captures the transient drag (`preferences.png` shows the slider at rest with its minus/value/plus controls).
- Legacy preference files migrate automatically: old absolute `ui_scale` resets to 100% relative zoom; old boolean `animations = false` maps to animation level Off.

### Settings

Preferences became a modal **Settings** dialog (`animated_modal`, left category rail + scrollable pane) that applies instantly, auto-saves, and closes via Done, the close button or Escape. Its footer offers **Reset all settings** with an inline second-click confirmation within 4 seconds. Opening and closing are animated.

- **Appearance**: theme dropdown with palette swatch beside the selected theme and every option (Light/Dark label, check for selected); high contrast; interface zoom slider (custom rail/fill/knob with minus/value/plus step controls, 75-175%, 1% slider steps, detaches into a floating island while dragged); text size slider (80-140%, 1% steps with the same step controls); reset buttons; effective-scale readout; shortcut hint.
- **Motion**: five animation level chips with descriptions and all-level table; Intensity 50-150% and Speed 50-150% sliders (disabled when Off; same minus/value/plus step controls); Reset motion; note when the UI flip theme transition (Dynamic coarse flip or Exaggerated full individual-triangle flip) is active.
- **Sound**: Enable sound notifications checkbox (default off); **Sounds per event** section with four rows (Tap / Success / Notify / Error): event label + description on the left, custom dropdown (`widgets::dropdown`, popup styled like the theme picker with checkmark, AccessKit label, tap sound) offering None + 8 bundled clips and a Play button on the right. Selecting an option saves preferences immediately and plays a preview; Play previews the current selection and is disabled when None; previews work even while notifications are off; Kenney Interface Sounds CC0 1.0 credit line (no attribution required).
- **Language**: English / Bahasa Indonesia chips, English fallback note, and note that statistical notation stays standard.
- **Editor & data**: snap to grid, show canvas dot grid, rows per page (25 / 50 / 100).
- **Workspace**: restore window size & position, autosave toggle, reopen most recent project, recent project count and Clear recent projects.
- **Shortcuts**: grouped keyboard reference inline (General and Model canvas; same widget as the F1 modal).
- **About & updates**: app identity, version and licence; updates section with **Auto-update** checkbox (default on) and, when on, an interval dropdown (Every hour / Every 6 hours / Every 12 hours / Every 24 hours / Every 3 days / Every 7 days), explanatory text (background check, download, SHA-256 verify, staged for one-click restart, no admin/UAC), status text and buttons, Check now (disabled while busy or Ready), Last checked UTC; GitHub repository and Report an issue buttons; diagnostics summary, Copy diagnostics (header + last 40 log lines), Open log file, Open config folder and recent log tail; credits/licence line. State messages and buttons are listed under [Updater (v1.5.0)](#updater-v150).

Entry points: the top-bar labelled tonal **Settings** button with gear icon (the old top-bar theme cycle button was removed), a **Settings** item with gear icon and selection highlight in the navigation rail, and Ctrl+,. The top bar also shows an update chip: **Update vX** when an update is available (opens Settings > About & updates), "Updating vX…" while downloading/verifying, and highlighted **Restart for vX** when verified and staged (one click applies and restarts). New hand-drawn icons: Gear, Palette, Speaker, Globe, Monitor, Keyboard (category icons also use Sparkle, Sliders and Info).


### Sound choices (v1.3.0)

Sound notifications stay off by default; each of the four events can be assigned **None** or one of 8 bundled clips (9 choices). The 32 unique, unmodified OGG Vorbis clips (216 KB total) are from Kenney **Interface Sounds** (CC0 1.0) and live under `crates/pls-gui/assets/sounds/<original-file-name>.ogg`; `CREDITS.md` has the full 32-row mapping. Preferences store `sound_tap`, `sound_success`, `sound_notify`, `sound_error` as `Option<String>` (`None` silences the event; unknown ids fall back to the event default). Status `Tone::Success`/`Info`/`Error` map to Success/Notify/Error; widget tap feedback maps to Tap.

| Event | Choices (None + 8 clips) | Default |
| --- | --- | --- |
| Tap | Click 1–5 (`click_001`, `click_002`, `click_003`, `click_004`, `click_005`), Tick 1–3 (`tick_001`, `tick_002`, `tick_004`) | `click_001` |
| Success | Confirm 1–4 (`confirmation_001`, `confirmation_002`, `confirmation_003`, `confirmation_004`), Glass 1–3 (`glass_001`, `glass_002`, `glass_005`), Bong (`bong_001`) | `confirmation_001` |
| Notify | Pluck 1–2 (`pluck_001`, `pluck_002`), Select 1/3/4 (`select_001`, `select_003`, `select_004`), Drop (`drop_002`), Toggle 1/4 (`toggle_001`, `toggle_004`) | `pluck_001` |
| Error | Error 1/2/4/5/6/7 (`error_001`, `error_002`, `error_004`, `error_005`, `error_006`, `error_007`), Question 1–2 (`question_002`, `question_003`) | `error_001` |

### Motion levels

| Level | Description |
| --- | --- |
| Off | No motion at all. Also honours reduce-motion preferences. |
| Minimal | Quick crossfades only; no sliding, scaling or tile flips. |
| Balanced (default) | The default: short fades and slides for buttons, views and dialogs, opening and closing, plus a quick theme crossfade. |
| Dynamic | Springier feedback, slightly longer transitions and a coarse triangle tile-flip theme change. |
| Exaggerated | Everything in Dynamic plus the full individual-triangle UI flip theme transition. |

- Base timings (widget/style, dialog, view, amplitude, easing): Off 0/0/0 s, 0, linear; Minimal 0.05/0.10/0.08 s, 0.35, linear; Balanced 0.11/0.20/0.16 s, 1.0, cubic_out; Dynamic 0.17/0.28/0.24 s, 1.45, cubic_out; Exaggerated 0.24/0.38/0.34 s, 2.0, exponential_out.
- Intensity (0.5-1.5) scales travel/scale and press offsets; Speed (0.5-1.5) divides durations (higher = faster). Off or screenshot automation uses instant timings.
- Dialogs (Settings, Keyboard shortcuts, Graph export, File changed on disk, Unsaved changes) animate both opening and closing with backdrop fade plus card opacity and slide/scale around screen centre; views fade/slide with view timings; widgets use `motion::tween_bool`.
- Theme change: real two-sided UI transition with animation-level scaling and **no early new-theme flash**. Off switches instantly; Minimal (0.12 s) and Balanced (0.20 s) crossfade; Dynamic (0.60 s) flips coarse 64 px triangles; Exaggerated (0.85 s) flips the full fine-grained 32 px individual-triangle UI; Speed divides all durations. Capture pipeline: while the old theme is still live, a pre-cover paint callback reads the outgoing UI framebuffer at the end of the frame (`CapturingOld`, old UI only on screen); next the target theme is installed and rendered live, a pre-cover callback reads the incoming UI pixels, and a full-window old-UI textured cover is painted over it in the same frame on the `Order::Debug` layer (`CapturingNew`, so the framebuffer never reaches the display uncovered with the new theme); then the flip overlay starts (`Playing`) with the old UI visible until its triangles turn over. Both meshes are textured (`ThemeTransitionMeshes::build`): old full-screen base + compressed front triangles showing the outgoing UI slice of each region, and new back/completed slices showing the incoming UI slice of the same region; completed slices glue seamlessly into the new theme. Triangles flip in place around their centroid from the top-right corner (stagger 82% / flip 18%). Input remains live: the overlay is paint-only and any pointer/key press finishes it immediately. Two draw calls, physical-pixel grid clamped to 72 ? 48 cells, capacity reserved up front, repaint requested while active; 1.5 s per-stage fallback. Dev flag `--flip-preview <theme>:<progress>` (e.g. `classic:0.40`) runs the same capture pipeline and freezes the real textured transition at that progress for screenshots.

### Desktop completeness

- **Window**: size, position and maximized state are saved in `preferences.json` (debounced 0.8 s and on exit); minimum inner size 980×660; size clamped to monitor; saved position restore is validated against monitor work areas with Win32 `EnumDisplayMonitors`/`GetMonitorInfoW`/`GetDpiForSystem` (at least 120×72 logical DIP-equivalent px overlap, otherwise centered; non-Windows passes).
- **Close and title**: dirty projects intercept window close with an animated Unsaved changes modal (Save & close only closes if saving succeeds with no conflict / Discard & close / Cancel). The title shows the project name prefixed by "• " when dirty, else "Sembery · PLS-SEM". Preferences and the log are saved on close.
- **Preferences robustness**: atomic save (temp + rename, copy fallback), corrupt preferences backed up to `preferences.corrupt.json` and logged, UTF-8 BOM stripped, legacy migration, sanitized ranges (zoom 0.75-1.75 step 0.01, text 0.8-1.4 step 0.01, intensity/speed 0.5-1.5, rows 25/50/100, window size >= 600×420); per-event sound fields validated per event (None preserved, unknown id resets to the event default, Reset all restores defaults).
- **Diagnostics**: rotating local log `%APPDATA%\Sembery\logs\sembery.log` (rotates to `sembery.log.1` above 512 KiB, UTC timestamps); logs start/ready details, display scale changes, open/save/import results, analysis failures, theme changes, update events, save conflicts and close/exit. A panic hook writes `crash.flag` and logs the panic; the next launch removes it and shows a banner pointing to Settings > About & updates.
- **Update check**: background thread invokes system `curl` (windowless on Windows) against the GitHub Releases API (`berliandro/Sembery/releases/latest`), parses `tag_name`/`html_url`/`published_at` plus the `assets` array (in v1.5.0 the encrypted pack `sembery-pack-*-windows-x86_64.enc` and `keyring.json` URLs; plain zip and `SHA256SUMS.txt` are ignored) and compares numeric semver (prerelease suffix ignored). v1.4.0 adds the Auto-update preference/interval, the extended updater state machine and the actual download/verify/stage/apply flow; v1.5.0 makes staging invite-gated as described under [Updater (v1.5.0)](#updater-v150); silent auto failures are shown in Settings; no telemetry or account.
- **Accessibility**: AccessKit labels and roles via `Response::widget_info` for custom painted buttons, icon buttons, nav items, chips, sliders (with value), theme and sound dropdowns (and options), and the interface zoom slider (`Role::Slider` label "Interface zoom: N%"). Custom sliders support click/drag, Arrow keys and a focus ring; the zoom slider detaches into an island while dragged; focus rings on buttons/nav/dropdowns; high contrast palette; standard egui checkboxes; minimum interactive heights preserved. Keyboard: F11 fullscreen, Ctrl+, Settings, Ctrl+= / Ctrl+- / Ctrl+0 zoom, Esc closes dialogs/cancels unless an egui popup is open; F1/Shortcuts reference grouped General and Model canvas. Partial, not a certified screen-reader audit.
- **Icon and release**: procedural 256×256 RGBA app icon (3× supersampled rounded indigo-to-teal tile with three-node path glyph, generated at startup, no raster asset); `windows_subsystem = "windows"` in release builds; `--version`/`-V` and `--help`/`-h`; workspace version 1.7.0; `CHANGELOG.md` has 1.7.0, 1.6.0, 1.5.0, 1.4.0, 1.3.0, 1.2.0, 1.1.0 and 1.0.0 notes; since v1.5.0 the release publishes only the gated per-user setup exe (no app binaries inside, just `sembery-gate.exe` + wizard), the ChaCha20-Poly1305 encrypted pack `sembery-pack-vX.Y.Z-windows-x86_64.enc` (executables, `README.md`, `CHANGELOG.md`, licences, `SOUND-CREDITS.md`, example), the Ed25519-signed `keyring.json` and `SHA256SUMS.txt` — no plain zip or plain exe. v1.2.0, v1.3.0, v1.4.0, v1.6.0 and v1.7.0 add no external crates (`pls-gui` reuses the workspace `zip = "9"`); v1.5.0 adds the `pls-dist` library and `sembery-gate` binary plus workspace crates `x25519-dalek 2.0` (`static_secrets`), `ed25519-dalek 2.1`, `chacha20poly1305 0.10`, `hkdf 0.12`, `sha2 0.10`, `base64 0.22` (and `zip` for safe extraction); `pls-gui` depends on `pls-dist`. See [`docs/INVITE_DISTRIBUTION.md`](../../docs/INVITE_DISTRIBUTION.md).

### Updater (v1.5.0)

Settings > About & updates has **Auto-update** on by default with an interval dropdown shown when on: Every hour, Every 6 hours, Every 12 hours, Every 24 hours, Every 3 days or Every 7 days (`update_interval_hours`, values 1/6/12/24/72/168, default 24; legacy v1.3 `check_updates` migrates to `auto_update`). The help text explains that the app checks in the background, downloads, verifies SHA-256 and stages the update for a one-click restart with no admin/UAC.

- **States**: Idle "Not checked yet."; Checking "Checking GitHub Releases…"; UpToDate "You are up to date on v1.7.0"; Available "Update available: vX — you have vY" with primary **Update & restart** and Open release page; Downloading "Downloading vX…"; Verifying "Verifying SHA-256 checksum for vX…"; Ready "Update vX is verified and ready to install." with primary **Restart & update** and Open release page; Applying "Restarting to install vX…"; Failed "Update failed: <error>" in red. **Check now** is disabled while busy or Ready; Last checked UTC is shown. The top-bar chip shows **Update vX** when available (opens Settings > About & updates), "Updating vX…" while downloading/verifying, and highlighted **Restart for vX** when ready (one click applies and restarts).
- **Auto-update on and off**: with Auto-update on, the app checks at startup and while running when the last persisted check is missing or older than the interval (disabled in screenshot automation), then downloads, verifies and stages automatically — but it waits for the user's one click on **Restart & update** (or the top-bar chip) to restart, so it never silently interrupts work. With Auto-update off, only manual **Check now** checks; clicking **Update & restart** downloads, verifies, stages and relaunches in one click with no confirmation dialogs and no UAC.
- **Verification and staging (gated)**: the release JSON provides the encrypted pack `sembery-pack-<version>-windows-x86_64.enc` and `keyring.json` (plain zip and `SHA256SUMS.txt` assets are ignored). System `curl.exe` downloads `keyring.json` windowless; the updater parses it, requires its version and pack asset to match the release, loads the saved DPAPI invite key from `%APPDATA%\Sembery\invite.dat` (a missing key — e.g. a dev/source build — fails with a clear message to install with the invite-gated installer), verifies the keyring's Ed25519 signature and unwraps the per-version pack key. Invalid or revoked keys fail with "This copy is not authorized for updates: ...". It then downloads the `.enc` pack windowless, compares its SHA-256 case-insensitively with the signed keyring's `pack_sha256` (mismatch aborts and cleans staging), decrypts with `pls-dist` (ChaCha20-Poly1305) and extracts safely with the workspace `zip` crate into `%LOCALAPPDATA%\Sembery\updates\v<version>\app` (unsafe paths rejected via `enclosed_name` + only `Normal` components, 350 MB cap, both `sembery.exe` and `sembery-gui.exe` required, `update.enc` deleted, staging cleaned on failure). Update states and failures are logged in the diagnostics log.
- **Safe swap and relaunch**: a dirty saved project is auto-saved silently before restart; an unsaved new project or save conflict blocks restart with status "Save the project before restarting to update." The install folder is probed for writability first (read-only folders show a clear message pointing to the per-user installer). A copy of the running app (`sembery-updater.exe`) runs windowless with `--apply-update --staged <dir> --target <dir> --pid <pid> --version <v> [--project <path>]`: waits for the app PID to exit, backs up target files, replaces each file via a temporary `.<name>.sembery-new` + rename with retries for Windows file-lock release, rolls back on failure, keeps unrelated user files, removes backup and staging dirs, and relaunches `sembery-gui.exe` with the current project reopened. A helper failure shows a native Windows message box and exits 1.
- **Scope and limits**: activation and updates need internet access (the live keyring and encrypted pack are fetched from the latest release). Self-update works from v1.5.0 onward; v1.4.0 and older builds cannot parse gated assets and need one manual gated install. Revocation blocks new installs/unlocks and future in-app updates via the live keyring, but already-installed copies are not remotely disabled (no phone-home). The uninstall entry still reports the base installer version after in-app updates (the files themselves are updated; reinstalling or running a newer setup refreshes the metadata).

## Installation

Since v1.5.0, Sembery is distributed to invited users only. Each tagged release on the repository's GitHub Releases page publishes exactly four assets:

- `sembery-v1.7.0-windows-x86_64-setup.exe` - a small per-user Inno Setup 7.1.1 installer that contains **no app binaries**: only the activation helper `sembery-gate.exe` and the wizard script.
- `sembery-pack-v1.7.0-windows-x86_64.enc` - the app payload (`sembery.exe`, `sembery-gui.exe`, `README.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `SOUND-CREDITS.md`, `examples/corporate_reputation`) encrypted with ChaCha20-Poly1305 (roughly 10 MB).
- `keyring.json` — the public Ed25519-signed invitation keyring containing the pack file name/SHA-256 and one X25519 envelope per active recipient.
- `SHA256SUMS.txt` — lower-case SHA-256 hashes for those three files.

There is **no plain zip, no plain exe and no plain installer payload** in v1.5.0+ releases. Historical v1.0.0–v1.4.0 plain release assets were removed from GitHub Releases (privately backed up outside the repo) so the public releases page no longer offers usable binaries. The source code remains public under `MIT OR Apache-2.0`; Phase 1 gates ready-to-run artifacts, not source builds, and legal/licensing terms are Phase 2. v1.0.0 through v1.6.0 were released; v1.7.0 is the current release.

**Running the installer**: start `sembery-v1.7.0-windows-x86_64-setup.exe`. The wizard installs per-user to `%LOCALAPPDATA%\Programs\Sembery` with lowest privileges — no administrator prompt or UAC — and adds a Start Menu group shortcut, an uninstall entry with the app icon, and an optional desktop shortcut (unchecked by default).

- On the **Activation** page (after Select Directory), paste your invite key (format `SMBR-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX`, sent privately by the maintainer). Setup checks the key online against the live signed keyring and blocks Next if it is missing, invalid or revoked.
- On Install, the helper downloads the encrypted pack from the latest release, verifies its SHA-256 against the signed keyring, decrypts it directly into `%LOCALAPPDATA%\Programs\Sembery`, and saves the invite key DPAPI-protected for the current Windows user at `%APPDATA%\Sembery\invite.dat` so future in-app updates work without re-entering it. Failure aborts before installing any app files.
- Activation and installation require an internet connection. For silent automation, pass `/KEYFILE=<path>` or `/KEY=<invite-key>` (do not print or commit keys). No file associations; default Inno Setup icon.
- The uninstaller removes the installed app folder (`{app}`).

**In-app updates**: installed copies keep the saved invite key and update through the gated in-app updater described under [Updater (v1.5.0)](#updater-v150). v1.4.0 and older builds cannot parse the gated release assets and need one manual install with the gated installer and a valid invite key.

**Checksums**: `SHA256SUMS.txt` lists lower-case SHA-256 hashes for the setup exe, the encrypted pack and `keyring.json`. Verify after download, e.g. `Get-FileHash -Algorithm SHA256 sembery-v1.7.0-windows-x86_64-setup.exe`, `Get-FileHash -Algorithm SHA256 sembery-pack-v1.7.0-windows-x86_64.enc` and `Get-FileHash -Algorithm SHA256 keyring.json` in PowerShell and compare against the file. Maintainer steps are in [`docs/RELEASING.md`](../../docs/RELEASING.md); architecture, threat model and key lifecycle are in [`docs/INVITE_DISTRIBUTION.md`](../../docs/INVITE_DISTRIBUTION.md).

**SmartScreen and code signing**: the installer and binaries are currently unsigned (no certificate configured), so Windows Mark-of-the-Web/SmartScreen may show "Windows protected your PC" on first download; choose **More info → Run anyway** to proceed. The installer is per-user and UAC-free, but it does not remove SmartScreen reputation checks: signing with a valid certificate shows a verified publisher name and lets reputation build across releases, and the release workflow already has optional signing steps, but signing does not instantly bypass SmartScreen and EV certificates no longer bypass it since 2024. The encrypted pack `.enc` is data and is not Authenticode-signed; its integrity comes from the Ed25519-signed keyring (including its SHA-256) and ChaCha20-Poly1305 encryption. See [`docs/CODE_SIGNING.md`](../../docs/CODE_SIGNING.md) for the verified Microsoft Learn facts, Mark-of-the-Web details, secret setup, and Microsoft Store / Azure Artifact Signing / SignPath Foundation / OV certificate options.

Building from source needs a stable Rust toolchain (MSRV 1.85, edition 2024):

```sh
cd apps/sembery
cargo build --release -p pls-cli -p pls-gui -p sembery-gate
# binaries: target/release/sembery.exe, target/release/sembery-gui.exe and target/release/sembery-gate.exe
```

A source build has no saved invite key, so the in-app updater cannot unlock gated packs (it shows a clear message to install with the invite-gated installer). The `sembery-gate` binary is also the maintainer key tool (`issue`, `revoke`, `keyring`, `pack`); keep the master secret and private invite ledger outside the repository.

## Limitations

- Excel import has a write/read round-trip test; SPSS import has a generated `.sav` fixture round-trip test; CSV/TXT paths are covered by tests (no external SPSS file fixture is bundled).
- CB-SEM covers the ML core, cross-loadings, correlated residuals and its bootstrap/MGA/invariance/comparison workflows; higher-order factors, causal/formative indicator options and FIMIX inside CB-SEM are not modelled.
- Higher-order two-stage constructs are available as a library API (`pls_core::higher_order::two_stage`), CLI command `higher-order --second second_model.json`, and a GUI Analysis launcher form (builder or second-stage ModelSpec JSON).
- NCA CR-LP is a clean-room supporting-line procedure; CE-FDH and CR-FDH follow SmartPLS documentation.
- PLS-POS applies a minimum-group-size safeguard to prevent degenerate tiny groups in the unweighted R2 objective.
- The GUI runs analyses synchronously on the UI thread; large bootstraps briefly block the window.
- Micro-detail parity is tracked in [`foundation/engineering/MICRO_PARITY.md`](../../foundation/engineering/MICRO_PARITY.md): 126 Implemented, 0 Gap, 8 Intentional of 134 items in v1.7.0 (Section L adds rows 131-133 for the interface scale fix/controls and the two-sided UI triangle-flip theme transition; Section M adds row 134 for the no-flash theme-transition capture); see that file for evidence and partial-coverage notes.
- Localization has 552 EN/ID dictionary entries (22 added in v1.4.0 for Auto-update, interval labels, updater states/buttons and the save guard; 4 added in v1.6.0 for step-button accessibility labels; updated transition descriptions; unchanged in v1.7.0), but dynamic `format!`/error strings, result file display names and `pls_io` report section titles/notes fall back to English; technical statistical notation stays standard.
- Sound notifications are Windows-only (winmm playback, no-op elsewhere) and off by default. The 32 bundled clips are unmodified from Kenney **Interface Sounds** (CC0 1.0, https://kenney.nl/assets/interface-sounds), 216 KB total; each event offers None + 8 clips, and files/sources are listed in `crates/pls-gui/assets/sounds/CREDITS.md`.
- Phase 1 (v1.5.0) gates ready-to-run release artifacts, not source builds: the source code remains public under `MIT OR Apache-2.0` and can be cloned and built from source; licensing/legal terms are Phase 2. Activation and in-app updates require internet access to the live signed `keyring.json` and encrypted pack on the latest GitHub Release (no embedded offline keyring). Revocation blocks new installs/unlocks and future in-app updates via the live keyring, but already-installed copies are not remotely disabled (no phone-home kill switch). One valid invite key can be shared and is per-person for revocation/accounting, not DRM.
- The master secret (`C:\Users\nberl\.sembery-distribution\master.key` locally and `SEMBERY_PACK_MASTER` GitHub Actions secret) is the root of trust for keyring signing and per-version pack keys: back it up safely; if it leaks, rotate it by generating a new master, updating the embedded public key (`distribution/keyring_public.txt`), publishing a new release and reissuing all invite keys. Old encrypted packs remain public assets and cannot be revoked. The private invite ledger lives outside the repo at `C:\Users\nberl\.sembery-distribution\invite-keys.json`. See [`docs/INVITE_DISTRIBUTION.md`](../../docs/INVITE_DISTRIBUTION.md).
- The gated in-app updater needs network access, a system `curl.exe` on PATH, a latest GitHub Release carrying `sembery-pack-<version>-windows-x86_64.enc` and `keyring.json`, and a saved DPAPI invite key from the gated installer; self-update works from v1.5.0 onward, so v1.4.0 and older installs (and dev/source builds without a saved invite key) need one manual gated install or show a clear "no invite key saved" message on staging. Revoked or invalid keys are rejected with "This copy is not authorized for updates: ...".
- Auto-update (default on; intervals Every hour / 6 / 12 / 24 hours / 3 / 7 days) checks, downloads, verifies and stages in the background but always waits for one click on **Restart & update** or the top-bar **Restart for vX** chip; it never restarts silently.
- Read-only install folders cannot self-update (the error message points to the per-user installer). Restarting is blocked when a new unsaved project cannot be saved or a save conflicts ("Save the project before restarting to update."); an existing saved project is auto-saved first.
- The installer, gate helper and executables are unsigned by default, so Windows SmartScreen/Mark-of-the-Web prompts can appear on first download until signed and/or publisher reputation builds; signing is optional via repository secrets and does not instantly bypass SmartScreen (EV no longer bypasses it since 2024). The encrypted pack `.enc` is data: its integrity rests on the Ed25519-signed keyring (covering its SHA-256) plus ChaCha20-Poly1305 rather than Authenticode. See [`docs/CODE_SIGNING.md`](../../docs/CODE_SIGNING.md).
- Historical v1.0.0–v1.4.0 plain release assets (zip/exe/setup with app files) were removed from GitHub Releases and privately backed up outside the repo. After an in-app update the uninstall entry still reports the base installer version; the installed files are updated, and reinstalling or running a newer setup refreshes the metadata. The per-user installer uses the default Inno Setup icon, has no file associations, and makes the desktop shortcut an unchecked-by-default option.
- Accessibility support is partial: AccessKit labels, focus rings and keyboard-operable sliders are implemented, but there has been no certified screen-reader audit.
- The theme transition is non-blocking: the outgoing UI is captured by a pre-cover paint callback while old UI is live, then the incoming UI is rendered and captured behind a full-window old-UI cover (on the `Order::Debug` layer), so the new theme is never displayed before the flip overlay takes over; the overlay is paint-only, never captures input, and any pointer or key press finishes it immediately so the live new-theme UI shows at once. Animation levels scale it: Off instant, Minimal/Balanced crossfade, Dynamic coarse 64 px triangles, Exaggerated full fine 32 px individual-triangle UI flip. Capture uses the glow backend paint callback with a 1.5 s per-stage fallback to an instant switch; `--flip-preview` runs the same capture pipeline frozen at a progress.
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
| `crates/pls-dist` | Invite-gated distribution primitives: invite keys, X25519 envelopes, Ed25519 keyring signing, ChaCha20-Poly1305 pack encrypt/decrypt, safe zip extraction, DPAPI invite-key storage; 6 unit tests. |
| `crates/sembery-gate` | Binary `sembery-gate`: installer helper (`check`, `unlock`) and maintainer key tool (`issue`, `revoke`, `keyring`, `pack`). Public distribution files live under `distribution/`; master secret and private invite ledger stay outside the repo. |

## Build and test

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p pls-cli -- --help
```

`pls-gui` has 32 unit tests in v1.7.0 (including 7 in `motion.rs`, 5 zoom/scale widget tests in `widgets.rs`, 5 in `update.rs` and 5 in `prefs.rs`), `pls-dist` has 6, `pls-core` has 62, `pls-io` 15, and `pls-cli` has 1 reference test. The gated installer script is `installer/sembery.iss` (Inno Setup 7.1.1); local gate/installer tests and maintainer key commands are described in [`docs/INVITE_DISTRIBUTION.md`](../../docs/INVITE_DISTRIBUTION.md).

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
#   --theme-menu-open, --sound-menu-open, --flip-preview <theme>:<progress> (e.g. classic:0.40)
# internal helper entry (not a public flag): --apply-update --staged <dir> --target <dir> --pid <pid> --version <v> [--project <path>]
```

The `--theme` CLI flag remains for launch and screenshot verification; the top-bar theme cycle button was removed in favour of the Settings > Appearance dropdown. `--sound-menu-open` opens the first sound dropdown for verification screenshots and `--help` lists it; existing flags are preserved. `--apply-update` is an internal entry point handled at the top of `main()` before eframe; it is used by the copied `sembery-updater.exe` helper to swap a staged update into place and relaunch the GUI, not a user-facing CLI flag.

Screenshots captured during verification live in `screenshots/` (33 files; unchanged from v1.6.0 in v1.7.0 because the fix is behaviour-only): analysis, analysis_cbsem, analysis_higher_order, data, graph_export, lang_id, model, overview, overview_dark, preferences, problems, report, results, settings_about, settings_editor, settings_keyboard, settings_language, settings_motion, settings_sound, settings_sound_id, settings_sound_menu, settings_workspace, shortcuts, theme_ash_grey, theme_aurora, theme_colorblind_dark, theme_flip, theme_matte_carbon, theme_meteorite, theme_nightfall, theme_picker, theme_sage, welcome. Refreshed in v1.6.0: preferences, theme_picker, settings_motion, settings_sound, settings_sound_menu, settings_language, settings_editor, settings_workspace, settings_keyboard, settings_about and theme_flip. `preferences.png` shows the interface zoom and text size sliders with minus/value/plus controls at rest (the detached-island drag is transient and has no screenshot); `theme_flip.png` shows the real textured two-sided UI triangle flip (classic -> aurora at progress 0.40); `theme_picker.png` shows the theme dropdown; `settings_about.png` shows version 1.6.0 and the Auto-update controls; `settings_motion.png` shows the updated animation-level descriptions and step controls; `settings_sound.png`/`settings_sound_menu.png` show the per-event rows and options.

## Reference validation

The corporate reputation model reproduces the published values: alpha 0.776/0.831/0.831, rho_A 0.832/0.836/0.839, rho_C 0.865/0.899/0.899, AVE 0.681/0.747/0.748, paths 0.162/0.424/0.504, R2 0.295/0.562, SRMR 0.074. The integration test is `crates/pls-cli/tests/reference.rs`.

## Licence

Sembery is dual-licensed under either of MIT (`LICENSE-MIT`) or Apache License 2.0 (`LICENSE-APACHE`), at your option, matching `license = "MIT OR Apache-2.0"` in the Cargo manifests. Copyright (c) 2026 Patrick Norman Berliandro. Phase 1 (v1.5.0) gates ready-to-run release artifacts with invite keys; the source code stays public under this licence, and licensing/legal terms for distribution are Phase 2 (see [`docs/INVITE_DISTRIBUTION.md`](../../docs/INVITE_DISTRIBUTION.md)).

## Data attribution

The corporate reputation example data comes from the SmartPLS / pls-sem.net example dataset ("Example - Corporate reputation (primer)", `Complete data.txt`): 344 observations, semicolon separated.

## About SmartPLS

SmartPLS is commercial software by SmartPLS GmbH. Sembery is an independent clean-room reimplementation and is not affiliated with, endorsed by or connected to SmartPLS GmbH.

## Example data

The bundled example project lives in [`examples/corporate_reputation/`](examples/corporate_reputation/): `project.json`, the two CSV datasets under `data/`, and the saved analysis/report outputs. The datasets are the public SmartPLS example described above; client datasets never belong in this workspace.

## Credits

- UI sounds: **Interface Sounds** by Kenney (https://kenney.nl/assets/interface-sounds), licensed under CC0 1.0 (https://creativecommons.org/publicdomain/zero/1.0/), no attribution required. 32 unmodified OGG Vorbis clips (216 KB total) are bundled in `crates/pls-gui/assets/sounds/` using their original pack filenames (replacing the old `tap.ogg`, `success.ogg`, `notify.ogg`, `error.ogg` copies): Tap `click_001.ogg`, `click_002.ogg`, `click_003.ogg`, `click_004.ogg`, `click_005.ogg`, `tick_001.ogg`, `tick_002.ogg`, `tick_004.ogg`; Success `confirmation_001.ogg`, `confirmation_002.ogg`, `confirmation_003.ogg`, `confirmation_004.ogg`, `glass_001.ogg`, `glass_002.ogg`, `glass_005.ogg`, `bong_001.ogg`; Notify `pluck_001.ogg`, `pluck_002.ogg`, `select_001.ogg`, `select_003.ogg`, `select_004.ogg`, `drop_002.ogg`, `toggle_001.ogg`, `toggle_004.ogg`; Error `error_001.ogg`, `error_002.ogg`, `error_004.ogg`, `error_005.ogg`, `error_006.ogg`, `error_007.ogg`, `question_002.ogg`, `question_003.ogg`. Default selections are `click_001` (Tap), `confirmation_001` (Success), `pluck_001` (Notify) and `error_001` (Error); each event also offers None. See `crates/pls-gui/assets/sounds/CREDITS.md` for the 32-row table mapping event, bundled file, original pack file and size; the encrypted app pack includes it as `SOUND-CREDITS.md`.
