# Changelog

All notable changes to Sembery are recorded here. Versions match the workspace version in `Cargo.toml` and the GitHub Release tag.

## 1.10.1 - 2026-12-18

### Hardened atomic saves and hostile parser tests
- **Atomic-write hardening (ported from craft-libs `craft-atomic`, MIT OR Apache-2.0, with attribution)**: `pls-io::write_atomic` now uses unique hidden same-directory staging names (`.<file>.<pid>-<n>.sembery_tmp`, `create_new`, truncated stems within 255-byte limits), `write_all` + `sync_all` + rename, Windows transient-lock retry/backoff (`PermissionDenied` and sharing/lock violations 32/33: 7 attempts, 10 ms doubling to 200 ms; `RenameRetry::platform()`), Unix parent-directory fsync best effort, failure cleanup (destination untouched, staging removed), `sweep_temp_files(dir, min_age)` for orphaned staging files, and `temp_name`/`retry_rename` helpers. Ported locally instead of adding a git-only dependency or raising Sembery's MSRV.
- **Wired into app storage**: `Preferences::save` now writes through `pls_io::write_atomic` (removing the old copy fallback; normal NTFS saves stay atomic with Windows retry); recovery drafts already share it. App startup sweeps stale staging files older than 1 hour from the config folder and recovery folder, and project/import loads sweep the project/data folder. Real Windows tests open the destination with `share_mode(0)` to force a sharing violation and verify (a) `write_atomic` retries until the handle closes and replaces the file, and (b) a persistent lock leaves the old destination intact with no staging leftovers.
- **Hostile parser tests (borrowed from craft-libs `craft-testkit`, attributed)**: added internal test-only `pls-testkit` (`publish = false`, no external dependencies) with deterministic xorshift64* mutations (bit flip, byte/extreme overwrites, deletions, truncations), sampled truncations for large binary seeds, and a worker-thread `hammer` that catches panics and enforces a 10 s per-case timeout. Sweeps added for `pls-io` CSV/TXT `read_data`, project JSON direct parse and `Project::load`, and XLSX workbooks; `pls-dist` keyring JSON/verify/unwrap, encrypted pack decryption, and invite/base32/master decoders; `pls-gui` recovery snapshot JSON. No panics or hangs were found.
- Version 1.10.1; no new external crates (new workspace test-only crate `pls-testkit`); all 33 screenshots refreshed for the 1.10.1 version labels; localization unchanged at 568 entries. Tests: `pls-io` 23 unit + 4 hostile integration, `pls-dist` 6 unit + 3 hostile integration, `pls-testkit` 3, `pls-gui` 46, `pls-core` 62, `pls-cli` reference 1.

## 1.10.0 - 2026-12-17

### Sembery cherry rebrand, project recovery, modal/canvas fixes

- **Sembery theme (renamed from Classic)**: the default light theme is now **Sembery** with the cherry palette - primary `#C24641`, hover `#A63A36`, pressed `#8C302D`, soft tint `#F6E5E4`, border tint `#E9CBC9`, ink `#221D1C`, secondary text `#6B5F5D`, muted `#9A8D8B`, white background `#FFFFFF`, subtle surface `#FAF7F6`, border `#E7DDDC` - at the 60-30-10 white / warm-blush-neutral / cherry balance. Palette gains explicit `primary_hover`, `primary_pressed` and `muted` tokens; primary buttons use exact hover/pressed tokens. WCAG checked: white on primary 4.95:1, hover 6.40:1, pressed 8.15:1, ink on white 16.66:1, secondary text 6.14:1; muted (3.20:1) is documented for non-essential/low-emphasis chrome only. Legacy `classic`/`light` preference, CLI and serialized values still map to Sembery; `--theme sembery` also works. Graph SVG export uses the cherry/warm palette.
- **Cherry app icon**: `sembery-app-icon.svg` recolored to cherry `#C24641`; 256 px PNG, multi-resolution ICO (16-256 px) and precompiled RES (icon + version metadata 1.10.0) regenerated from it and linked into both executables/installer; transparent `sembery-mark-cherry.svg` and `sembery-mark-white.svg` added to the app assets; `embedded_icon_matches_new_brand_mark` now asserts the cherry corner pixels. Build scripts watch the SVG/PNG/ICO/RES assets.
- **Settings modal fixes**: clicking a theme popup option that overlaps the GUI-scale row no longer also moves the zoom slider (`zoom_slider` starts a drag only when the press lands on its own top layer); the Settings backdrop closes the modal on click-outside (and Escape/close still work), consumes the click and never activates controls behind it; the canvas suppresses hover/grab cursors when a dialog covers it and frames reset the cursor while a dialog is open, fixing the stuck grab cursor after opening Settings from Model.
- **Project lifecycle and safe recovery**: new top-bar **Project actions** (`...`) menu with Open project..., Recent projects submenu and Close project, plus Overview project-card actions Open another project... and Close project. Closing/switching/importing with unsaved changes prompts Save / Discard / Cancel; closing a clean project unloads document state and returns to Overview/welcome with recent projects (up to 8). Autosave no longer overwrites the project: after 1.5 s idle it writes an atomic recovery draft (`%APPDATA%\Sembery\recovery\<key>.json`) via a new `recovery.rs` (version, source path, folder, timestamp, project JSON), with stable keys for saved/unsaved projects and a repaint wake-up so drafts fire when idle. Explicit **Save** remains the only action that atomically replaces the project file (`pls_io::write_atomic`: temp file + `sync_all` + rename) and removes its draft; clean close/discard removes drafts. On startup, valid drafts (also after a forced kill) open a Recovery modal listing name/source/time with Recover, Discard and Later; Recover reloads project + data from the recorded folder, marks it dirty for review and Save. Status bar distinguishes `Unsaved changes - recovery draft saved` from `All changes saved`. Settings > Workspace copy now describes recovery drafts.
- **Data tab rendering**: removed the per-frame full dataset clone (dataset is taken/restored around the view), cached filtered/sorted row order and row membership (`Rc<Vec<usize>>` + `HashSet`), cached column widths by rows generation/revision/visible columns/page, and virtualized both columns and rows from the scroll clip rect (only visible headers/cells and visible row interactions/context menus are built, with spacer rects preserving scrollbars). Preserves v1.8 row click/Shift/Ctrl selection, sorting headers, summaries, double-click copy and context menus. Verified live on a 1999x160 numeric sheet with wheel + Shift+wheel scrolling.
- **Theme transition dark -> light seams**: the incoming UI texture is now captured after one covered settle frame so egui adopts the new theme's native style/visuals first (previously striped `Grid` rows could keep one dark-theme frame inside the light snapshot, showing dark blocks); incoming-side flip tiles paint a full-size new-UI base under the compressed face and stagger starts are clamped so every triangle finishes by progress 1.0, eliminating old dark outlines/slivers around light tiles. Shading softened to 0.90-1.00. Verified with `--flip-preview nightfall:0.55/0.95/1.0`; `dark_to_light_flip_has_no_old_theme_outlines_near_the_end` added.
- **Model canvas drag, boundary and snap**: node drags store the pointer press origin and start positions once and compute `origin + (pointer - press_origin)/scale` every frame, fixing snap-to-30 px drift/lag (verified: +80 logical points with snap saves `[240,180]`). With snap + motion active, painted positions chase snapped targets through a fast damped spring (magnetic snap); motion Off/snap off track exactly. Logical boundary is dynamic from construct count/layout (base 900x520 fits 12; expands in 195x140 bands per 3/4 extra constructs plus node margins; also used by paste/duplicate/nudge). Panning is constrained to the boundary; dragging past it uses iOS-style rubber-band resistance with incremental lag and a spring bounce-back on release. Cursor/hit-testing respects modal/popup layers.
- **Research and docs**: new [`docs/PROJECTS_AND_CANVAS.md`](../../docs/PROJECTS_AND_CANVAS.md) records sources/decisions (Apple HIG menu bar, Microsoft recent files, Krita/Office AutoRecover, UIScrollView bounce) and live verification; DESIGN, INTERACTIONS, TOOLBARS, README, FEATURE_PARITY, MICRO_PARITY, PORTING, RELEASING and INVITE_DISTRIBUTION updated. Localization dictionary grows to 568 entries (new project/recovery strings in Indonesian plus English fallback). Tests: `pls-gui` 45 (theme palette/aliases, icon cherry, recovery 3, canvas bounds/rubber-band/spring/pan limits, data virtualization helpers, motion seam), `pls-io` 16 (atomic save), others unchanged (pls-core 62, pls-cli reference 1, pls-dist 6). All 33 screenshots refreshed at 2160x1380 with an isolated APPDATA. Version 1.10.0; no new crates.

## 1.9.0 - 2026-12-17

### New VectorCraft icon and toolbar/view-bar redesign
- **Brand icon**: replaced the old procedural icon with the new VectorCraft Sembery mark (icon only, no wordmark): `sembery-app-icon.svg` source, pre-rasterized 256 px PNG for the egui window/taskbar icon and in-app brand texture (nav rail and Settings About), a multi-resolution `.ico` (16–256 px) and a precompiled `.res` (icon + version metadata 1.9.0) linked into both `sembery-gui.exe` and `sembery.exe`; the invite-gated installer uses the same `.ico` via `SetupIconFile`. No new crates; SVG stays vector, raster derivatives are generated from it.
- **Research and documented rules**: [`docs/TOOLBARS.md`](../../docs/TOOLBARS.md) records sources checked on 2026-12-17 (Apple HIG Toolbars, Material 3 Toolbars, Airtable view bar/grid view/UI changes, Notion database view options, Linear filters/UI redesign, AG Grid quick-access toolbar/tool panels) and the rules followed: one 36 px toolbar row per page, logical groups separated by rules, one prominent action, leading context/search, trailing actions/overflow, popovers and progressive disclosure, tooltips/info icons instead of permanent text.
- **Global shell**: top bar keeps the view title/subtitle and now uses recognizable icon buttons for Open, Save (Shift+click = Save as) and Help with tooltips/AccessKit labels, plus the single primary **Run PLS**. Duplicate top-bar Settings is removed (nav rail Settings, `Ctrl+,`, and status-bar `UI%` remain). Transient status messages render in the status bar (auto-dismiss, click `×` to dismiss) instead of shifting the page or covering content with a toast. Nav brand and Settings About show the new icon.
- **Data tab**: removed stacked metadata badge rows, the summary/sort dropdowns, Ascending checkbox, permanent Data-groups row, long hint line and page-size row. One compact view toolbar now holds `Search rows…` (leading search icon, inline clear), `Columns` (multi-toggle checklist popover with hidden-count state, tooltip and Show all), `Sort` (Ascending/Descending chips + Dataset order/column list), `Group` (group-column list, Use as group column, Groups count, Generate groups, Clear groups), an info hint and `…` overflow (Import data file, Export CSV, Reset table view, missing-values note). The table card owns the conditional column-summary strip (set from header Shift+click or context menus), unified footer where selection actions (`N selected`, Copy selected, Clear selection) swap in place of row/page info without moving the grid, Previous/Next and a rows-per-page popover.
- **Model tab**: toolbar reduced to one row: New construct, Add path, Paste, Undo/Redo, Auto layout, Indicators toggle, `…` overflow (Auto recalc, Snap to grid, Export graph), conditional `Problems (N)` popover (lists issues; click selects the affected construct/path), and zoom − / % / + / Fit. Validation chips no longer occupy wrapping rows above the canvas; the canvas keeps a single quiet hint line; Model builder inspector copy trimmed.
- **Results / Analysis / Report / Overview**: Results replaces its 33-chip wall with one saved-result picker popover plus `Export report`, removing duplicate Run PLS. Analysis becomes a searchable, category-filtered left analysis list with a focused form pane and `Run analysis` in the toolbar (category popover, descriptions on hover). Report replaces the export card and chip wall with an `Included results (N)` popover, `Export report` format menu (HTML, Markdown, CSV tables, Excel, Word, all formats), Open folder icon and a lighter preview of the first five sections with a clear note. Overview removes duplicate Run PLS, shows at most eight saved-analysis chips plus `View all N →`, moves Import/Open folder into `…`, and collapses PLS algorithm settings behind a summary row.
- **Settings**: consistent section rhythm across categories; Motion drops the always-visible animation-level details table (level descriptions on hover plus current-level summary), Sound uses icon-only preview buttons with clip credits on an info tooltip, Language notation note moves to an info tooltip, and About uses the embedded brand icon.
- **Assets/build**: `apps/sembery/crates/pls-gui/assets/` now contains `sembery-app-icon.svg`, `sembery-app-icon-256.png`, `sembery-app-icon.ico` and `sembery-app-icon.res`; `build.rs` in `pls-gui` and `pls-cli` links the resource on MSVC Windows targets without new crates. Icon unit test `embedded_icon_matches_new_brand_mark` replaces the old procedural-icon test (`pls-gui` 34 tests total).
- All 33 screenshots refreshed at 2160×1380 with an isolated APPDATA (new icon, redesigned toolbars/view bars, version 1.9.0 labels; transient status-bar messages are not shown in static captures). Localization dictionary unchanged at 552 entries (new strings fall back to English). Version 1.9.0.

## 1.8.0 – 2026-12-16

### Click, modifier and interaction coverage across all tabs
- Researched established interaction conventions (Figma, VS Code, Blender, Apple HIG/macOS, Excel/Google Sheets; Adobe-style modal tool modes deliberately not copied) and documented the full **interaction map** in [`docs/INTERACTIONS.md`](../../docs/INTERACTIONS.md): action -> behaviour -> tabs/where it applies.
- **Model canvas**:
  - Left-drag on empty canvas now pans the view directly (alongside middle-drag and Space+drag); Shift+drag box-selects constructs and Ctrl+Shift+drag adds to the selection; cursor changes between grab/grabbing, crosshair (box select/connect), pointing hand (paths) and copy (Alt).
  - Shift+click / Ctrl+click toggle multi-selection; Ctrl+Shift+click selects the connected component; Alt+drag shows ghost copies and duplicates the selected construct(s) on release; Ctrl+D duplicates; click empty cancels path mode or clears selection; double-click empty adds a construct, double-click node renames.
  - Right-click selects an unselected target while preserving multi-selection, and Shift+Right-click extends selection first; node context menus are selection-aware (rename, copy selection, connect from here, select connected, switch mode, duplicate, delete selection); path menus reverse/delete; canvas menu adds construct, paste (only when clipboard has constructs), select all, auto layout, fit view.
  - Updated two-line canvas hint and node/path tooltips with mouse/modifier hints; added `BeginConnect`/`CancelConnect`/`SelectConnected`/`DuplicateConstructs` actions and `unique_construct_name`.
- **Data tab**:
  - Custom painted table with clickable headers (click sorts ascending/descending, Shift+click toggles column summary, right-click menu: sort asc/desc, summarize, hide when safe, copy column name).
  - Row selection: click selects, Shift+click selects a range from the anchor, Ctrl+click toggles non-adjacent rows, Ctrl+Shift+click adds a range, Ctrl+A selects all shown rows, Esc clears; selected toolbar with count, **Copy selected**, **Clear selection**, and a discoverability hint line.
  - Double-click a cell copies its value; right-click selects (or preserves selection) and offers Copy cell, Copy row, Copy selected rows, Filter by value, Summarize column, Hide column (only when more than one column is visible), Clear selection; Shift+Right-click extends the selection then opens the menu. Ctrl+C copies selected rows as TSV.
- **Overview / shell**:
  - Sembery logo is now a home button returning to Overview (tooltip, pointer cursor, focus/accessible button); nav items and project card have tooltips and click purposes (card opens Overview or the Open dialog); top-bar Save supports Shift+click = Save as; welcome recent projects have a context menu (Open, Show in folder, Remove from recent; unavailable actions hidden).
  - Clickable stat tiles navigate to their tabs (Observations/Columns -> Data, Constructs/Paths -> Model, Saved analyses -> Results); Model structure construct chips and path rows open the selected element in Model; saved-analysis chips open Results.
  - Status bar readouts are interactive: Zoom % fits canvas, UI % opens Appearance (Shift+click resets to 100%), F1 shortcuts opens the shortcuts dialog.
- **Results / Report / Analysis**:
  - Shared `render_table` now sorts by clicking headers (ascending/descending with indicators), copies a cell on double-click, and offers Copy cell / Copy row context menus.
  - Report "Included results" chips open the result in Results; Results and Report hint lines explain sorting/copying; Analysis kind chips show their descriptions on hover and Run analysis mentions Ctrl+Enter; Ctrl+Enter runs the current analysis in Analysis.
- **Discoverability & safety**: updated F1/Settings shortcut reference with new *Clicks & modifiers* and *Tables* groups; tooltips on every new affordance; right-click commands also exist in visible UI; unavailable context-menu items are hidden; destructive actions stay labeled/undoable; typing suppresses shortcuts as before.
- Clipboard and shortcut handling: `Ctrl+C`/`Ctrl+V` now listen for egui's `Event::Copy`/`Event::Paste` as well as key presses, so copying selected Data rows and constructs works outside text fields while text fields keep native copy/paste; shortcut suppression now checks `text_edit_focused()` rather than any focused widget, so shortcuts keep working after clicking rows, headers or buttons.
- Tests added: `row_selection_single_toggle_and_shift_range`, `duplicate_construct_names_stay_unique` (`pls-gui` 34 tests). Localization dictionary 552 entries (new strings fall back to English), all 33 screenshots refreshed at 2160x1380 with an isolated APPDATA against the clean example. Version 1.8.0.

## 1.7.0 – 2026-12-16

### Theme transition: no early new-theme flash
- Fixed a brief (~100 ms) flash of the new theme right after selecting a theme, before the triangle flip started. Previously the target theme was installed and rendered uncovered while its screenshot was requested, so one or two frames (plus the screenshot readback stall) could show the new theme before the old-UI overlay took over.
- Both transition textures are now captured by pre-cover paint callbacks during the frame itself:
  - **Outgoing UI** (`CapturingOld`): the old theme stays live; a callback on the top paint layer reads the old framebuffer at the end of the frame.
  - **Incoming UI** (`CapturingNew`): the target theme renders underneath, a callback reads the incoming UI pixels before the cover, and a full-window textured old-UI cover is painted over the new theme in the same frame (on the `Order::Debug` layer, always last). The framebuffer can never reach the display uncovered with the new theme.
  - The flip then starts immediately with the normal two-sided textured triangle overlay (`Playing`).
- The built-in `request_screenshot` path is no longer used for transition capture (it is still used by `--screenshot`/graph capture), removing the extra frame latency and readback stall on a new-theme-only frame. The 1.5 s per-stage fallback remains.
- Verified with a 60 fps live desktop capture around a real click: after the popup closed, every frame until the first mixed flip frame was the old theme (old-match ≥ 0.997); the first mixed flip frame had only ~4% flipped area, subsequent frames progressed smoothly, and **zero** new-theme-only frames appeared before the flip started. Preview/`--flip-preview` and live Classic → Aurora transitions were re-verified; preferences persisted `theme: aurora`.
- Added `old_ui_cover_is_opaque_header_to_footer_full_window` (`pls-gui` 32 tests). Version 1.7.0; localization unchanged at 552 entries; screenshots unchanged from v1.6.0 (no visual restyle).

## 1.6.0 – 2026-12-16

### Interface and text scale controls
- Fixed interface zoom jumping between the 75% and 175% limits while dragging or clicking the slider. Drag positions and pinned slider geometry are now tracked in physical pixels, so live zoom changes cannot feed stale logical pointer coordinates back into the value. Pressing the rail at 125% now holds 125% steadily instead of racing to an extreme.
- Interface zoom follows the slider continuously in 1% steps (75–175%); preferences sanitize to 0.01 instead of 0.05. Text size also uses 1% slider steps (80–140%).
- Added minus / value / plus step controls beside both **Interface zoom** and **Text size** (minus left, plus right; 5% button steps), and on the other Settings sliders through the shared widget. The detached-island drag/pin/settle interaction is retained.

### Theme transition: real two-sided UI triangles
- Replaced the post-theme flat-colour overlay with a real UI transition. On a theme change the app captures the outgoing interface and then the incoming interface as full-window textures, then slices them into individual triangles that flip in place from the top-right corner: the front face is the outgoing UI's slice of each region and the back face is the incoming UI's slice of the same region; flipped triangles glue back into the seamless new-theme UI.
- Order corrected: the old UI stays visible until its triangles flip over to the new theme; the theme swap is the flip itself rather than happening before the effect. Input remains live throughout: the overlay is paint-only on the Tooltip layer and any pointer press or key press finishes it immediately so the live UI is visible.
- Optimized drawing: one textured mesh for the old base/front faces and one for the new back/completed slices (two draw calls), grid sized from physical pixels with capacity reserved up front, no per-frame window resizing.
- Animation-level scaling: Off switches instantly; Minimal (0.12 s) and Balanced (0.20 s) crossfade; Dynamic (0.60 s) flips coarse 64 px triangles; Exaggerated (0.85 s) flips the full fine-grained 32 px individual-triangle UI. Speed multiplier applies to all transition durations. `--flip-preview <theme>:<progress>` now previews the real textured transition.
- Updated Settings > Motion descriptions and Indonesian dictionary entries; dictionary now 552 entries. New widget and motion tests cover the physical-pixel zoom drag, step buttons, both transition mesh types and level scaling (`pls-gui` 31 tests).

## 1.5.0 – 2026-12-16

### Phase 1: invite-gated distribution
- Public release assets no longer contain plain runnable apps or a plain zip. A release now publishes:
  - `sembery-v<version>-windows-x86_64-setup.exe` — a small Inno Setup per-user installer that contains only the activation helper (`sembery-gate.exe`), no app binaries;
  - `sembery-pack-v<version>-windows-x86_64.enc` — the app payload (executables, docs, example project) encrypted with ChaCha20-Poly1305;
  - `keyring.json` — a signed (Ed25519) invitation keyring with per-recipient X25519+ChaCha20-Poly1305 envelopes wrapping the per-version pack key;
  - `SHA256SUMS.txt` for those three assets.
- Running the installer requires an invite key on the Activation page: it verifies the key against the live signed keyring (`https://github.com/berliandro/Sembery/releases/latest/download/keyring.json`), downloads the encrypted pack from the latest release, verifies its SHA-256, decrypts it directly into `%LOCALAPPDATA%\Programs\Sembery` (no admin/UAC), and stores the invite key DPAPI-protected for in-app updates. Invalid or revoked keys abort installation; silent automation can pass `/KEYFILE=<path>` or `/KEY=<invite-key>`.
- New `pls-dist` crate: 160-bit Crockford base32 invite keys (`SMBR-...`), X25519 recipient keys, HKDF-SHA256 key derivation, Ed25519 keyring signatures, ChaCha20-Poly1305 pack encryption/decryption, safe zip extraction, DPAPI invite-key storage and keyring validation; 6 unit tests.
- New `sembery-gate` crate/tool: installer helper (`check`, `unlock`) and maintainer key tool (`issue`, `revoke`, `keyring`, `pack`). Master secret lives outside the repo and in the `SEMBERY_PACK_MASTER` GitHub Actions secret; public recipient keys live in `distribution/recipients.json`; the embedded Ed25519 public key is in `distribution/keyring_public.txt`.
- In-app updater adapted to gated releases: it fetches the release keyring asset, verifies the signature, unwraps the pack key with the saved invite key, downloads the encrypted pack, verifies its SHA-256 against the signed keyring, decrypts/extracts it, and swaps/relaunches as before. Old plain zip/SHA256SUMS staging was removed; updater tests now cover gated staging, revoked keys and corrupted packs. Self-update works from v1.5.0 onward; users of v1.4.0 and earlier need the new gated installer once.
- Maintainer key lifecycle documented in `docs/INVITE_DISTRIBUTION.md` (issue, revoke, regenerate/upload keyring, pack/keyring generation, master-key backup/rotation, honest threat model: source remains public per existing licence and installed copies are not remotely killed; revocation blocks new installs and future updates).
- Historical v1.0.0–v1.4.0 release assets were removed from GitHub Releases (backed up privately) so the public releases page no longer offers usable plain binaries.
- Version 1.5.0; new workspace dependencies: `x25519-dalek`, `ed25519-dalek`, `chacha20poly1305`, `hkdf`, `sha2`, `base64` (plus `zip` for `pls-gui`).

## 1.4.0 — 2026-12-16

### In-app updater
- Release check now parses the latest GitHub Release assets (Windows zip + `SHA256SUMS.txt`) and offers a real per-user self-updater.
- **Auto-update** toggle in Settings > About & updates (on by default) with a selectable check interval (1 hour, 6/12/24 hours, 3 days, 7 days; stored as `auto_update` and `update_interval_hours`, migrating the old `check_updates` field). Auto-update checks in the background, downloads the new release zip, verifies its SHA-256 against `SHA256SUMS.txt`, safely extracts it into `%LOCALAPPDATA%\Sembery\updates`, and stages it for a one-click restart.
- With Auto-update off, **Check now** checks manually; **Update & restart** downloads, verifies, stages and restarts in one click with no UAC or confirmation dialogs.
- Relaunch helper (`--apply-update`, a small copy of the app): waits for the running app to exit, backs up files, atomic-replaces files via temp + rename with rollback on failure, keeps unrelated user files, cleans staging, and relaunches the new version with the current project reopened. Refuses to update when the project has unsaved changes that cannot be saved (existing saved projects are auto-saved first).
- Install folder writability is checked before restarting; read-only folders show a clear message pointing to the per-user installer.
- Pure-Rust SHA-256 implementation, safe zip extraction (path traversal rejection, size cap, required executables check), 5 new updater tests covering hash vectors, checksum parsing, verified extraction/checksum mismatch, local file-URL download/stage via curl, and file swap.

### Per-user installer and release assets
- Added Inno Setup 7 installer script `apps/sembery/installer/sembery.iss`: per-user install to `%LOCALAPPDATA%\Programs\Sembery` with `PrivilegesRequired=lowest` (no UAC), Start Menu shortcut, optional desktop shortcut, uninstall entry, app files, example project, README/CHANGELOG/licences/sound credits.
- Release workflow now builds and publishes both `sembery-vX.Y.Z-windows-x86_64.zip` and `sembery-vX.Y.Z-windows-x86_64-setup.exe`, plus `SHA256SUMS.txt` covering both assets. Inno Setup 7.1.1 is downloaded from the official jrsoftware release, SHA-256 verified, and installed in the runner.
- Optional Authenticode signing step in the release workflow: if repository secret `WINDOWS_PFX_BASE64` (and `WINDOWS_PFX_PASSWORD`) is configured, `signtool` signs both executables and the installer with SHA-256 + timestamping before packaging; otherwise signing is skipped with a notice (unsigned release).
- Added `docs/CODE_SIGNING.md` explaining honestly that an unsigned app/installer will still show SmartScreen warnings, that EV certificates no longer bypass SmartScreen (Microsoft docs, changed 2024), how OV/EV/Azure Artifact Signing/SignPath Foundation/Microsoft Store behave, the Mark-of-the-Web mechanic, and the cleanest next steps.

### Other
- 22 new localization entries (auto-update, intervals, updater status and buttons); dictionary now 548 entries.
- `pls-gui` now uses the workspace `zip` crate for safe update extraction. Version 1.4.0.

## 1.3.0 — 2026-12-16

### Per-event selectable UI sounds
- Sound events (Tap, Success, Notify, Error) now each offer **None** plus eight bundled clips (32 unique OGG files, 216 KB total, all from Kenney Interface Sounds, CC0 1.0; full source mapping in `crates/pls-gui/assets/sounds/CREDITS.md`).
- Settings > Sound shows one dropdown and a Play preview button per event; picking a clip previews it immediately and Play works even while notifications are off. Defaults: click_001, confirmation_001, pluck_001, error_001; sound notifications stay off by default, and choosing None silences an individual event.
- Preferences store per-event choices (`sound_tap`, `sound_success`, `sound_notify`, `sound_error`) with validation and migration; new widget `widgets::dropdown`.

### Non-blocking triangle-flip theme transition
- Exaggerated-level theme changes now play a paint-only, non-blocking transition: the new theme applies immediately and the UI stays fully interactive.
- Small triangles flip in place around their own centroid across a narrow wavefront from the top-right corner: front face shows a patch of the outgoing theme, back face flips to a patch of the incoming theme and fades into the UI. Active-only single-mesh drawing (target ~32 physical px grid, max 72×48 cells, duration 0.85 s / speed, linear `request_repaint` while active); no textures or assets.

### Detached-island interface zoom slider
- Kept the GUI scale slider in Settings > Appearance (75–175%, 5% steps) and added a code-only drag micro-animation: while dragging, the slider detaches into a floating rounded island pinned to its physical screen position/size (lift + soft layered shadow, clean rounded cut-out matching the window surface) while the rest of the interface scales live. On release it scales smoothly into its new place with ease-out cubic, lowers, and its shadow/outline fade as it re-glues.
- Respects the motion system: lift and shadow scale with AnimationLevel amplitude and Intensity; settle duration (0 s Off, 0.08 s Minimal, 0.16 s Balanced, 0.20 s Dynamic, 0.26 s Exaggerated) divides by Speed. Prefs are saved once when the interaction settles; keyboard arrows, Reset zoom and Ctrl+= / Ctrl+- / Ctrl+0 remain; font size stays a regular slider.

### Other
- Localization dictionary expanded to 526 entries (sound event descriptions, per-event option labels and new sound-section labels).
- New verification flag `--sound-menu-open`; refreshed screenshots and added `settings_sound_menu.png`.
- Two widget tests cover the detached slider drag/pin/release state machine and label-press rejection (pls-gui tests: 22).

## 1.2.0 — 2026-12-16

### Display scaling
- The GUI now follows the Windows per-monitor display scale (winit Per-Monitor V2) instead of forcing 1.0 pixels-per-point, fixing tiny UI on high-DPI screens.
- Interface zoom is a separate multiplier applied on top of the display scale (75–175%, slider in Settings, Ctrl+= / Ctrl+- / Ctrl+0, status-bar readout, live effective-scale info).
- Legacy preference files migrate automatically: old absolute `ui_scale` resets to 100% relative zoom.

### Settings
- Preferences became a categorized **Settings** window (Appearance, Motion, Sound, Language, Editor & data, Workspace, Shortcuts, About & updates) with instant apply, descriptions, inline confirmation for reset, and animated open/close transitions.
- Theme is a dropdown with a palette swatch beside each theme; the top-bar theme cycle button was removed. A labelled **Settings** button with a gear icon sits in the top bar and the navigation rail.
- Motion settings: five animation levels (**Off, Minimal, Balanced, Dynamic, Exaggerated**), plus Intensity and Speed sliders. Balanced is the default and includes opening and closing dialog animations.
- At **Exaggerated**, switching themes plays a lightweight single-mesh sweep of small flipping triangles spreading from the top-right corner, sized from physical window pixels and GUI scale.
- New workspace and data settings: autosave toggle, reopen most recent project, restore window size/position, rows per page, automatic update checks.

### Desktop completeness
- Window size, position and maximized state are persisted in `preferences.json`; restored positions are validated against connected monitors with Win32 monitor work areas. Minimum window size and monitor-size clamp are set.
- Unsaved-changes close prompt (Save & close / Discard & close / Cancel); the window title shows the project name and a dirty dot.
- Local diagnostics: rotating log in `%APPDATA%\Sembery\logs\sembery.log`, panic hook with crash flag reported on next launch, copy diagnostics, open log/config folder; preferences are written atomically with corrupt-file backup and UTF-8 BOM tolerance.
- Update check against the public GitHub Releases API (background, opt-out, 24 h interval, manual Check now, silent failure, release-page link and top-bar update chip); no account or telemetry.
- Accessibility improvements: AccessKit labels on custom buttons, navigation, chips, sliders and theme options; keyboard-operable sliders; visible focus rings; high contrast; animation Off; reduced-motion friendly.
- F11 fullscreen, `--version` / `--help` for the GUI binary, code-drawn application icon (no raster asset), `windows_subsystem = "windows"` in release builds, and a keyboard shortcut reference grouped by General / Model canvas in both F1 dialog and Settings.
- Localization expanded (~490 dictionary entries) across views, analysis forms, settings, dialogs and shortcuts, with English fallback for dynamic strings.

### Release
- Windows release zip now also ships `CHANGELOG.md` and `SOUND-CREDITS.md`.

## 1.1.0 — 2026-12-16

- Closed the remaining micro-parity gaps: live validation markers and Problems strip, graph export dialog (PNG clipboard/save, SVG, background override, hide indicators), file-change-on-disk conflict dialog, data filter and hidden columns, data groups, colorblind dark theme, high contrast/UI scale/font scale, Preferences persistence.
- Added 8 theme sets (Classic, Ash grey, Matte carbon, Nightfall, Meteorite, Aurora, Sage, Colorblind dark) with procedural matte grain for Matte carbon and Meteorite.
- Added EN/ID localization, optional UI sounds (bundled Kenney Interface Sounds, CC0 1.0), short motion tweens, snap-to-grid/dot-grid options, graph PNG/SVG export and refreshed screenshots.

## 1.0.0 — 2026-12-15

- First public release: Rust workspace (pls-core, pls-io, pls-cli, pls-gui), SmartPLS 4.1.2.4 feature parity, 42 feature rows implemented, Windows release zip and SHA-256 checksums.
