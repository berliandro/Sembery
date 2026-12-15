# Sembery — Micro-parity checklist against SmartPLS 4.1.2.4

Scope: small details a SmartPLS 4 user notices beyond the statistical algorithms: canvas gestures, keyboard shortcuts, drag interactions, tooltips, context menus, undo/redo, clipboard, autosave, recent files, drag-and-drop import, notifications, file formats, theme, focus/accessibility and status-bar wording.

Sources inspected for this pass: the installed SmartPLS 4.1.2.4 jar resources extracted from `D:\Software\SmartPLS4\Java\smartpls4.jar` (`texts/messages_en_EN.properties` keys such as `main_menu_*`, `MainToolbar_*`, `PathModelEditor_*`, `Spreadsheet_*`, `PreferencesDialog_*`, `CopyGraphDialog_*`, `Export_*`, `ProjectExplorer_*`), the shipped sample projects, and the existing SmartPLS parity notes. Status means: **Implemented** = present in `apps/sembery` and verified by tests or screenshots/build; **Gap** = SmartPLS has it and Sembery does not yet; **Intentional** = deliberately different or absent in Sembery v1.1.0, with the reason recorded.

Counts: 90 Implemented, 0 Gap, 8 Intentional (98 items). All 8 former gaps are now implemented; see Section G for v1.1.0 additions.

## A. Model canvas, gestures and editing

| # | SmartPLS 4 detail (source) | Status | Sembery evidence / notes |
| --- | --- | --- | --- |
| 1 | Drag latent variables / constructs to arrange the model | Implemented | `canvas.rs`: node drag with clamped logical positions, persisted to `project.layout` in `project.json`. |
| 2 | Click-drag connection tool (`PathModelEditor_hint_connection_tool_pls`) | Implemented | Equivalent two-click **Add path** mode: click source, click target; live preview line; Esc cancels; hint text shows next step. |
| 3 | Reverse/invert connection (`main_menu_invert_connection`) | Implemented | Path inspector **Swap direction** and path right-click menu **Reverse direction**. |
| 4 | Delete element via toolbar/trash (`MainToolbar_delete`, `PathModelEditor_hint_trash_tool`) | Implemented | Delete/Backspace keys, inspector **Delete** buttons, node/path context menus; deleting a construct also removes its paths. |
| 5 | Zoom the model canvas | Implemented | Mouse wheel zooms at pointer; `+`/`-` keys; toolbar Zoom in/out/Fit; `0` resets; zoom clamped 45%–260%; status bar and toolbar show zoom percentage. |
| 6 | Pan the model canvas | Implemented | Space + left-drag or middle-mouse drag; pan stored in `CanvasView`; Fit (toolbar or `F`) resets pan and zoom. |
| 7 | Rubber-band / box selection | Implemented | Left-drag on empty canvas draws a selection rectangle; constructs whose centres fall inside become selected together. |
| 8 | Multi-selection modifiers | Implemented | Ctrl/Shift-click toggles constructs in `selected_set`; selected constructs show primary borders; inspector shows a multi-selection card. |
| 9 | Move a group of selected constructs | Implemented | Dragging any selected construct moves the whole selected set; multi-select inspector **Align left/right/top/bottom**. |
| 10 | Move selection with the keyboard (`MoveNodeViaKeyboardHandler_move_selection`) | Implemented | Arrow keys nudge selected construct(s) by 10 logical units (Model view, when not typing in a field). |
| 11 | Double-click empty space creates a latent variable (`PathModelEditor_hint_selection_tool_1`) | Implemented | Double-click on empty canvas adds a construct at the pointer and focuses its name in the inspector. |
| 12 | Double-click existing variable/connection opens its properties (`..._hint_selection_tool_2`) | Implemented | Double-click a node selects it and focuses the name field (rename); path click selects the path inspector. |
| 13 | Rename with ENTER to confirm and ESC to cancel (`PathModelEditor_rename_help_text`) | Implemented | Inspector name field applies on Enter/blur; Esc restores previous name; F2 and node context menu **Rename** focus the field. |
| 14 | ALT+ENTER multiline labels | Intentional | Construct names are single-line in Sembery's JSON model and Material 3 cards; multiline text is not supported. |
| 15 | Right-click context menus | Implemented | Node menu (Rename, Copy, switch measurement mode, Delete); path menu (Reverse direction, Delete path); canvas menu (Add construct here, Paste, Select all, Auto layout, Fit view). |
| 16 | Hover tooltips / info | Implemented | Node hover card: name, mode, indicator list, R²/AVE/alpha when estimated, interaction hint, and validation problems when present. Path hover card: from → to, direct/indirect/total coefficients. Toolbar icons have tooltips. |
| 17 | Show/hide indicators (`main_menu_view_hide_indicators` / `...show_indicators`) | Implemented | Toolbar **Indicators** chip toggles the indicator pills under constructs; indicator names remain in tooltip/inspector. |
| 18 | Restore default layout / align tools | Implemented | **Auto layout** re-layers constructs by structural depth and resets view; canvas context menu **Auto layout**; multi-select left/right/top/bottom alignment. |
| 19 | Align indicators / match height/width / free label placement (`main_menu_edit_align_*`) | Intentional | Indicators are auto-rendered as pills under their construct rather than freely positioned handles, so indicator-specific alignment tools are unnecessary. |
| 20 | Undo (`MainToolbar_undo`) | Implemented | 100-step snapshot stack covering construct/path edits, rename, mode/indicator edits, layout changes, paste/delete/align; toolbar button + Ctrl+Z; status confirmation. |
| 21 | Redo (`MainToolbar_redo`) | Implemented | Redo stack paired with undo; toolbar button, Ctrl+Y and Ctrl+Shift+Z. |
| 22 | Copy / paste elements (`main_menu_edit_copy_resource`, `...paste_resource`) | Implemented | Ctrl+C copies selected construct(s); Ctrl+V, toolbar Paste icon, or context-menu Paste places copies with unique names (`_2`, `_3`…) and cascaded positions; multi-selection supported. |
| 23 | Select all (`main_menu_edit_select_all`) | Implemented | Ctrl+A in Model view and canvas context menu **Select all**. |
| 24 | Delete all selected / multi-delete | Implemented | Delete removes all selected constructs (and their paths) in one undo step. |
| 25 | Recalculate automatically (`PathModelEditor_recalculate_automatically`) | Implemented | Toolbar **Auto recalc** chip: after model edits, re-estimates PLS and updates `pls_result` and `results.json` when a project path exists. |
| 26 | Interaction hints in the editor (`PathModelEditor_hint_*`) | Implemented | Bottom-left canvas hint summarizes zoom/pan/box-select/double-click; Add-path banner shows next click; inspector copy explains modes; shortcuts help lists all keys. |
| 27 | Prevent unsupported connections / cycles (`this_connection_is_part_of_a_cycle`, duplicate checks) | Implemented | Duplicate path refused with error; new path refused if it would create a cycle (DFS reachability check). Self-paths blocked. |
| 28 | Live problem markers on invalid model elements (`PathModelEditor_problems`, red outlined elements) | Implemented | `validation.rs` validates model vs dataset (empty model/construct, unknown/duplicate indicators, duplicate construct names/paths, cycles, unknown path endpoints, isolated-construct warnings); Model view Problems strip of clickable error/warning chips; `canvas.rs` draws red/amber borders, "!" badges and red error paths; hover tooltip mentions problems. Unit tests in `validation.rs`. Scope: model problems, not statistical diagnostics. |

## B. Workspace, files, import/export and persistence

| # | SmartPLS 4 detail (source) | Status | Sembery evidence / notes |
| --- | --- | --- | --- |
| 29 | New/open project (`main_menu_file_create_new_project`, project explorer) | Implemented | Open dialog (Ctrl+O, Open buttons), recent list, drag-and-drop `project.json`; importing a data file starts a new project with an empty model. Dedicated "blank project" button is covered by **Import data file**. |
| 30 | Save (`main_menu_file_save`) | Implemented | Save button, Ctrl+S; writes `project.json` including layout positions; status bar + banner confirmation. |
| 31 | Save as (`main_menu_file_save_as`) | Implemented | Ctrl+Shift+S opens native save dialog; updates project path and recent list. |
| 32 | Autosave / crash-safe persistence | Implemented | Debounced autosave (1.5 s after last edit) when the project has a file path; status bar shows "Unsaved changes · autosaving" then "All changes saved". |
| 33 | Recent workspaces/projects (`ProjectExplorer_recent_workspaces`) | Implemented | Last 8 projects persisted to `%APPDATA%/Sembery/recent.json` (temp fallback); welcome screen lists them with one-click open and marks missing files. |
| 34 | Import data file dialog (`main_menu_file_import_data_file`, filter `csv;txt;xlsx;sav`) | Implemented | Welcome/Overview/Data **Import data file** buttons and native dialog accept CSV, TXT, TSV, XLS/XLSX/XLSM/XLSB, ODS, SAV/ZSAV via `pls-io::formats::read_data`. |
| 35 | Drag-and-drop import (`ProjectExplorer_import_datafile`, pasted files) | Implemented | Dropping files on the window shows a "Drop to open" overlay; `.json` opens a project, data files import into a new project; unsupported drops show a clear error. |
| 36 | Export data / spreadsheet export | Implemented | Data view **Export CSV** writes the loaded dataset (headers + rows) through a native save dialog. |
| 37 | Save/export report (`main_menu_file_save_report`, `Export_smartpls_report`) | Implemented | Report view and CLI export HTML, Markdown, CSV, Excel, Word or all formats from every saved result JSON. |
| 38 | Export model graph as image (`main_menu_file_export_as_image`, `CopyGraphDialog_*`) | Implemented | Model toolbar **Export graph** dialog **Save SVG...** writes a standalone vector diagram (nodes, indicators, path arrows, coefficients, R²) via `canvas::export_svg`; unit test checks structure/escaping. |
| 39 | Copy graph as raster image to clipboard / override background / hide comments (`CopyGraphDialog_*`) | Implemented | Model toolbar **Export graph** opens a graph export dialog: Copy PNG to clipboard (`ctx.copy_image` of cropped canvas via `request_screenshot`), Save PNG..., Save SVG..., **Override background** checkbox (plain white background, no dot grid), **Hide indicators in export** checkbox. Existing SVG export kept. PNG is the current canvas view (screenshot crop `canvas_view.last_rect * pixels_per_point`); async outcome via `Arc<Mutex<Option<Result<String,String>>>>` picked up by `tick_capture`. No comments exist in the canvas. Background override is plain white only (no raster image background). |
| 40 | Project archive/restore/import folder/duplicate (`main_menu_file_archive_project`, `...restore_project_from_archive`, `...duplicate`) | Intentional | Sembery uses one portable `project.json` + data file per project; Save As duplicates a project. No proprietary archive container. |
| 41 | Project explorer folder tree / workspaces | Intentional | Single-document model with recent files replaces SmartPLS's workspace folder tree. |
| 42 | Data formats: CSV, TXT, Excel, ODS, SPSS | Implemented | `pls-io/src/formats.rs`: delimiter-aware CSV/TXT, calamine Excel/ODS, ambers SPSS; round-trip tests for CSV, Excel and generated `.sav` fixture. |
| 43 | Missing-value handling | Implemented | `MissingStrategy::{MeanReplacement, CasewiseDeletion}` in project JSON; data view badge reports active strategy. Switching strategy interactively is not exposed as a control (requires editing project JSON/CLI import). |
| 44 | Project/results file format | Implemented | Plain JSON `project.json` (model, options, missing strategy, layout) and one JSON per analysis; CLI and GUI share the exact files. |
| 45 | Report formats | Implemented | HTML, Markdown, CSV, XLSX, DOCX; validated by `pls-io` tests and CLI E2E. |
| 46 | Export/import text/LaTeX/R/Python? | Intentional | Not part of the SmartPLS 4.1.2.4 desktop feature set; Sembery exports the documented report/data/graph formats. |
| 47 | Quit (`main_menu_file_exit`) | Implemented | Standard OS window close; unsaved edits trigger autosave first when a file path is known. |
| 48 | External file change / check file versions before saving (`PreferencesDialog_check_file_versions_before_saving`) | Implemented | `main.rs` records file stamp (modified secs + length) at load/save/autosave; save and autosave detect external modification and open a **File changed on disk** dialog with Overwrite disk / Reload from disk / Cancel. |

## C. Data spreadsheet

| # | SmartPLS 4 detail (source) | Status | Sembery evidence / notes |
| --- | --- | --- | --- |
| 49 | Spreadsheet view with rows/columns (`Spreadsheet_rows`, `Spreadsheet_columns`) | Implemented | Data view Grid with row numbers, column headers, monospace values, horizontal/vertical scrolling. |
| 50 | Pagination / rows per page | Implemented | Previous/Next, page range, 25/50/100 rows per page. |
| 51 | Column summary statistics (`Spreadsheet_count/sum/mean/min/max`) | Implemented | Column summary selector shows n, mean, min, max, sum badges for the chosen column. |
| 52 | Sorting and reset sorting (`Spreadsheet_reset_sorting`) | Implemented | Sort-by column selector with Ascending checkbox; choose "Dataset order" to reset. |
| 53 | Filter rows / hide column / show all columns (`Spreadsheet_filter_rows`, `Spreadsheet_hide_column`, `Spreadsheet_show_all_columns`) | Implemented | Data view **Filter rows...** text input (substring match across visible columns) with Clear filter; **Columns** menu with per-column visibility checkboxes and Show all columns, plus hidden-count badge; filtering applies before sorting/pagination/summary stats; range label shows filtered vs total count. |
| 54 | Missing-value indicator in spreadsheet | Implemented | Badge reports Mean replacement / Casewise deletion; project JSON missing strategy applies through the shared `pls-io` pipeline. |
| 55 | Import data from Data view | Implemented | **Import data file** button. |
| 56 | Export data from Data view | Implemented | **Export CSV** button. |
| 57 | Data view status/summary | Implemented | Row count, column count, missing strategy, page status, column summary stats. |
| 58 | Switch dataset / data groups (`MainToolbar_add_data_group`, `...generate_data_groups`, `...clear_data_groups`) | Implemented | Data view Data groups toolbar: source column combo, Use as group column (sets Analysis group column; group A/B from first two distinct values), Groups count 2-6, Generate groups (deterministic balanced random group column `data_group` added to in-memory dataset and set in Analysis form), Clear groups (removes generated column); active badge shown. |

## D. Analyses, results and notifications

| # | SmartPLS 4 detail (source) | Status | Sembery evidence / notes |
| --- | --- | --- | --- |
| 59 | Calculate button (`MainToolbar_calculate`, `main_menu_calculate`) | Implemented | Top bar **Run PLS** (Ctrl+Enter); Analysis launcher runs all 32 analysis kinds; auto-recalc toggle. |
| 60 | Saved reports / open report (`MainToolbar_saved_reports`, `PathModelEditor_open_report`) | Implemented | Overview saved analyses chips, Results browser for every saved JSON, Report view with preview and export. |
| 61 | Result selection tabs / navigation | Implemented | Wrapped result-file chips in Results; Report includes every saved file. |
| 62 | Visual notification on success/failure (`notification_action_applied_title`, `notification_action_problem_title`) | Implemented | Top success/info/error banners auto-dismiss after 5 s (errors stay until dismissed); status bar reflects saved/unsaved state; status bar selection and zoom shown. |
| 63 | Clipboard notification (`notification_clipboard_title`) | Implemented | Copy construct shows banner "Copied N construct(s)." |
| 64 | Sound notifications | Implemented | `sounds.rs` bundles four short OGG clips from **Kenney Interface Sounds** (CC0 1.0, https://kenney.nl/assets/interface-sounds; files `assets/sounds/{tap,success,notify,error}.ogg`, ~27 KB total; see `assets/sounds/CREDITS.md`), decodes them once in memory to 16-bit mono WAV with pure-Rust `lewton`, and plays asynchronously on Windows via winmm `PlaySoundW` (Tap also fires on widget clicks; silent otherwise). Off by default, toggle in Preferences **Sound notifications**; non-Windows no-op. Unit test decodes every bundled clip and validates WAV headers/durations. |

## E. Appearance, theme and accessibility

| # | SmartPLS 4 detail (source) | Status | Sembery evidence / notes |
| --- | --- | --- | --- |
| 65 | Light theme (`ThemeLight`) | Implemented | Material 3 light palette in `theme.rs`; **Classic** set (legacy `light` maps to Classic); DESIGN.md documents color roles and contrast. |
| 66 | Dark theme (`ThemeDark`) | Implemented | Dark Material 3 palette; **Nightfall** set (legacy `dark` maps to Nightfall); top-bar theme icon cycles sets (tooltip shows current); verified `overview_dark.png` (legacy dark screenshot). |
| 67 | Color-blind friendly dark theme (`ThemeDarkColorblindFriendly`) | Implemented | `ThemeSet::ColorblindDark` in `theme.rs`: dark, Okabe-Ito-inspired blue/orange/vermillion/pink palette. |
| 68 | Highlight keyboard focus (`PreferencesDialog_highlight_keyboard_focus`) | Implemented | Visible primary focus rings on custom buttons/nav items/icons and egui focus strokes on standard widgets; always on. |
| 69 | Keyboard operation of the model editor | Implemented | Shortcuts help (F1), Ctrl+O/S/Shift+S/Enter/Z/Y/C/V/A, Delete, F2, F, +/-, 0, Ctrl+1…6, arrow-key nudge, Esc cancel; typing in fields suppresses editor single-key shortcuts. |
| 70 | Shortcut discovery / help | Implemented | Help icon in top bar, F1 toggles **Keyboard shortcuts** window with 20 shortcuts + clean-room note; screenshot `shortcuts.png`. |
| 71 | Themes menu / appearance styling dialog (`main_menu_themes`, theme editor, restore default look) | Intentional | Sembery ships 8 curated theme sets (rows 65-67, 89-90) with top-bar cycling and a Preferences picker; a free-form theme editor is intentionally omitted. |
| 72 | High contrast / UI scaling / system font preferences (`PreferencesDialog_default_font`) | Implemented | Preferences window: Interface scale slider 0.75-1.5 (`ctx.set_pixels_per_point`), Font scale slider 0.8-1.4 (applied in text styles), High contrast checkbox (stronger borders/text/shadow in `Palette::high_contrast`; works on any theme). |
| 73 | Language / locale selection (40+ locales, decimal locales) | Implemented | Runtime EN/ID switch in Preferences (`i18n.rs`, `Lang::{En, Id}`, global `tr` lookup with Indonesian dictionary and English fallback; default English); CLI `--lang en|id`. Translated: shell/nav/top bar, welcome, overview cards/settings, data toolbar/groups/filter, model toolbar + inspector headings/labels, report view chrome, preferences window, graph dialog, shortcuts titles, key hints. Partial coverage: long analysis descriptions/help sentences in the Analysis launcher and some status/error strings remain English. Numeric formatting still uses dot decimals. |
| 74 | Accessibility semantics (`main_menu_accessibility`, AccessKit) | Implemented | `eframe` built with `accesskit`; tooltips/labels on icon buttons; keyboard navigation and focus rings; status messages use text plus color, not color alone. |

## F. Application conventions and persistence details

| # | SmartPLS 4 detail (source) | Status | Sembery evidence / notes |
| --- | --- | --- | --- |
| 75 | Menu bar (Files/Edit/Calculate/Themes/Accessibility) | Intentional | Consolidated into Material 3 top bar + navigation rail + toolbar + context menus + F1 shortcuts; all commands remain reachable by mouse, context menu or shortcut. |
| 76 | Preferences dialog (`main_menu_edit_preferences`, `PreferencesDialog_*`) | Implemented | `prefs.rs` persists Preferences to `%APPDATA%/Sembery/preferences.json` (temp fallback): theme, language, animations, sounds, ui_scale, font_scale, high_contrast, snap_to_grid, show_grid. Preferences window opened from top-bar sliders icon or Ctrl+,; contains Theme chips, Language chips (English / Bahasa Indonesia), sliders, checkboxes, Reset defaults, Done. Escape closes dialogs. PLS algorithm settings remain editable on Overview. |
| 77 | Decimal places / numeric presentation | Implemented | Tables show 3 decimals (values) and 3 decimals for estimates; data cells trim trailing zeros; Decimal-place customization is not exposed in Preferences. |
| 78 | Status bar wording | Implemented | Bottom status bar: project summary/Ready text, saved/unsaved state, selection summary, zoom percentage in Model view, F1 shortcuts hint. |
| 79 | Icon system consistency | Implemented | Hand-drawn 18px line icons in `widgets.rs` (no emoji/unicode glyph icons), one stroke weight, tooltips with shortcut hints. |
| 80 | Interactive controls hover/pressed/disabled/focus states | Implemented | Custom button impl covers primary/tonal/outlined/danger/disabled with hover/active/focus ring; icon buttons have hover fills + tooltips; chips toggle. |
| 81 | Error copy with recovery | Implemented | Banners state the problem and next step (e.g., "The path X → Y already exists.", "The connection X → Y would create a cycle.", "Could not load project: … Check the path and its data file."). |
| 82 | License/account/error-report upload (`main_menu_info_switch_license`, `PreferencesDialog_send_error_reports`) | Intentional | Sembery is a local clean-room app with no licensing, account or telemetry. |
| 83 | Recent-based first-run onboarding | Implemented | Welcome screen with Open project, Import data file, drag-and-drop tip, recent projects; verified `welcome.png`. |
| 84 | Canvas interaction hint wording | Implemented | "Wheel: zoom · Space/middle-drag: pan · Drag empty canvas: box select · Double-click: add/rename". |
| 85 | Autosave status wording | Implemented | "Unsaved changes · autosaving" → "All changes saved"; manual save shows "Saved project.json". |
| 86 | Clipboard paste at pointer | Implemented | Canvas context-menu Paste places construct(s) at the clicked logical position. |
| 87 | Double-click rename focus state | Implemented | `rename_focus` triggers egui text-edit focus; Esc cancels and restores previous name, Enter/blur applies. |
| 88 | Destructive-action safety | Implemented | All canvas/inspector mutations are undoable (Ctrl+Z); status confirms deletion; autosave preserves the last edit. |

## G. v1.1.0 additions (themes, preferences, localization, sounds, motion, editor choices, export)

| # | Detail | Status | Sembery evidence / notes |
| --- | --- | --- | --- |
| 89 | Theme sets (8 sets) | Implemented | `theme.rs`: Classic, Ash grey, Matte carbon, Nightfall, Meteorite, Aurora (own), Sage (own), Colorblind dark. Top-bar theme icon cycles sets (tooltip shows current); full picker in Preferences. Legacy CLI `light`/`dark` map to classic/nightfall. |
| 90 | Procedural matte grain texture | Implemented | Matte carbon and Meteorite enable a dependency-free procedural matte grain painted in code (`widgets.rs` `paint_matte_texture`: deterministic light/dark micro-dots seeded from grid coordinates; also painted on root background + canvas; no image assets). Root background/panels become transparent under texture so grain shows through. |
| 91 | Preferences persistence | Implemented | `prefs.rs` writes `%APPDATA%/Sembery/preferences.json` (temp fallback) with theme, language, animations, sounds, ui_scale, font_scale, high_contrast, snap_to_grid, show_grid (see row 76). |
| 92 | Localization EN/ID + partial coverage | Implemented | `i18n.rs` `Lang::{En, Id}` runtime switch via Preferences (default English); global `tr(&'static str)` lookup, Indonesian dictionary, English fallback. Coverage listed in row 73; long analysis help/descriptions and some status/error strings remain English (partial). CLI `--lang en|id`. |
| 93 | Bundled CC0 UI sounds (default off) | Implemented | `sounds.rs` bundles four Kenney Interface Sounds OGG clips (CC0 1.0): Tap `click_001.ogg`, Success `confirmation_001.ogg`, Notify `pluck_001.ogg`, Error `error_001.ogg` in `crates/pls-gui/assets/sounds/` (~27 KB total, `CREDITS.md` lists sources/licence). Decoded once with pure-Rust `lewton` to in-memory WAV and played on Windows via winmm `PlaySoundW` (async); activates only when Preferences **Sound notifications** is on (default off); non-Windows no-op (see row 64). |
| 94 | Motion / animations with toggle | Implemented | Lightweight egui tweens driven by Style animation_time: button/icon/nav hover tweens and pressed offset (`widgets.rs` `animate_bool`), view transition fade (160ms ease-out cubic on view change in `main.rs`), existing hover/focus rings; Preferences Animations toggle (0 disables). Short 80-220ms ease-out feel; no heavy assets. |
| 95 | Free-form editor choices (snap/grid) | Implemented | Free placement plus **Snap** chip in Model toolbar and Preferences `snap_to_grid` (30px grid snapping on node drag; arrow-key nudge still 10px), Preferences `show_grid` toggles canvas dot grid; also align selected (left/right/top/bottom), box select/group drag, auto layout, zoom/pan, hide indicators, undo/redo, autosave, SVG/PNG export. Design choice: free placement + optional snap/grid, align tools, distraction-free canvas, themes, keyboard nudge. |
| 96 | Export formats (PNG/SVG/CSV/reports) | Implemented | Reports HTML, Markdown, CSV, XLSX, DOCX; data CSV export; model graph SVG export and PNG save/clipboard copy; graph export dialog background-override (plain white) and hide-indicators options (rows 38-39). |
| 97 | Keyboard shortcut Ctrl+, (Preferences) | Implemented | Ctrl+, (and top-bar sliders icon) opens the Preferences window; Escape closes dialogs. Listed in shortcuts help (F1). |
| 98 | CLI verification flags --lang / --theme | Implemented | CLI GUI flags `--lang en|id` and `--theme <slug>` (classic, ash-grey, matte-carbon, nightfall, meteorite, aurora, sage, colorblind-dark; legacy light/dark map to classic/nightfall) for verification screenshots. |

## Summary (v1.1.0 micro-parity)

All 8 former gaps (rows 28, 39, 48, 53, 58, 67, 72, 76) are now Implemented. Totals: **90 Implemented, 0 Gap, 8 Intentional (98 items)**.

Small partial notes (not counted as gaps above):

1. **Live validation** (row 28) covers model problems vs the dataset (empty/unknown/duplicate indicators and constructs, duplicate paths, cycles, unknown endpoints, isolated constructs), not statistical diagnostics.
2. **Graph PNG** (row 39) is the current canvas view (screenshot crop), not a re-rendered off-screen scene; background override is plain white (no dot grid, no raster image background).
3. **Localization** (row 73): EN/ID dictionary is partial with English fallback; long analysis descriptions/help and some status/error strings remain English.
4. **Sounds** (row 64): bundled Kenney Interface Sounds (CC0 1.0), Windows-only playback (winmm) with no-op elsewhere; off by default.
5. **Data filter** (row 53) is substring matching across visible columns, not a query language.

Intentional differences (8 rows): multiline labels (14), indicator alignment/free label tools (19), project archive/duplicate/folder import (40), workspace folder explorer (41), non-SmartPLS export formats (46), free-form theme editor (71), classic menu bar (75), licensing/accounts/telemetry (82).

Additional polish note: the GUI displays and respects the project's missing-value strategy, but switching mean replacement to casewise deletion currently requires editing `project.json` or re-importing via the CLI options (row 43).

## Verification for this pass

- `cargo fmt --all -- --check` → exit 0
- `cargo clippy --workspace --all-targets -- -D warnings` → exit 0
- `cargo test --workspace` → pls-core 62, pls-io 15, pls-cli reference 1, pls-gui 5 (canvas 2: SVG export + zoom clamp; validation 2; sounds 1: bundled OGG decode + WAV validation) — all pass
- Impeccable detector on the changed GUI sources → `[]`
- GUI screenshots under `apps/sembery/screenshots/`: overview, welcome, model, data, results, analysis, analysis_higher_order, analysis_cbsem, report, overview_dark, shortcuts, preferences, graph_export, problems, lang_id, theme_matte_carbon, theme_nightfall, theme_meteorite, theme_colorblind_dark, theme_aurora, theme_ash_grey, theme_sage.
- SmartPLS 4 jar message catalogue inspected to build the inventory above (`texts/messages_en_EN.properties` from `D:\Software\SmartPLS4\Java\smartpls4.jar`).
