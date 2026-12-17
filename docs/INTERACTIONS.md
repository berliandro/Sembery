# Sembery interaction map (v1.8.0; toolbar/view-bar affordances updated in v1.9.0; project/recovery/modal rules updated in v1.10.0)

> **v1.10.0 note:** project lifecycle, recovery and modal/canvas rules are in [`PROJECTS_AND_CANVAS.md`](PROJECTS_AND_CANVAS.md). Key interaction changes: the top-bar `...` **Project actions** menu holds Open project..., Recent projects and Close project; closing/switching with unsaved changes asks Save / Discard / Cancel; explicit Save replaces the project file while autosave writes only recovery drafts into `%APPDATA%\Sembery\recovery` and startup offers Recover / Discard / Later; clicking the Settings backdrop closes the modal and is consumed by the backdrop (it no longer falls through to nav/slider controls), popups above the GUI-scale slider no longer move it, and the canvas release/grab cursor is suppressed while a dialog covers it. The Model canvas boundary now grows with the construct count and panning past it uses rubber-band resistance with spring return; node drag with Snap tracks the pointer from the press origin with a subtle magnetic spring when motion is active.

> **v1.9.0 layout note:** toolbars and view bars were redesigned after the v1.8.0 interaction pass; see [`TOOLBARS.md`](TOOLBARS.md) for the research and per-surface map. Where this document names an old affordance (such as the top-bar Settings button, Data summary/sort dropdowns or always-visible hint lines), the v1.9.0 surface uses the corresponding popover/overflow/tooltip/footer control documented in `TOOLBARS.md`. All mouse/modifier semantics below (row selection, Shift/Ctrl ranges, right-click menus, canvas gestures, copy shortcuts) are unchanged.

This document records the click, drag and modifier conventions used across Sembery, the research they are based on, and where each action applies. The goal is **intuitive everywhere**: clicks have a purpose, standard modifiers do what users expect, every right-click command also exists in visible UI, and nothing destructive happens on an unmodified click.

## Research and judgement

Checked 2026-12-16 against current public documentation. We followed direct-manipulation and editor/table conventions that are already familiar on Windows; we did **not** copy Adobe-style modal tool modes (separate Hand/Zoom/Rotate tools and hidden tool-specific gestures), because Sembery is a single-window direct-manipulation workspace where the primary click should stay useful and discoverable.

| Source | What it establishes | What Sembery follows | What we deliberately do not copy |
| --- | --- | --- | --- |
| Figma Help Center, [Use Figma products with a keyboard](https://help.figma.com/hc/en-us/articles/360040328653-Use-Figma-products-with-a-keyboard) and [Select layers and objects](https://help.figma.com/hc/en-us/articles/360040449873-Use-keyboard-shortcuts-in-Figma) | Space+drag pans; wheel/Ctrl+wheel zooms; Shift+click adds or removes from selection; drag on empty canvas marquee-selects; double-click renames; right-click opens a context menu; `Ctrl+D` duplicates; shortcuts panel doubles as discovery. | Shift+click and Ctrl+click toggle multi-selection; double-click renames on the canvas; right-click menus; `Ctrl+D` duplicate; `--shortcuts`/F1 reference includes mouse gestures; grab/grabbing/crosshair cursors. Because Patrick explicitly expects **drag on empty canvas to pan**, plain empty drag pans (Figma uses that gesture for marquee; Sembery uses Shift+drag / Ctrl+Shift+drag for marquee). | Modal V/F/R/P tools, multiplayer cursor conventions, nested-frame deep select (Sembery models are flat construct lists). |
| Blender Manual, [Selecting](https://docs.blender.org/manual/en/latest/interface/selecting.html), [Navigation](https://docs.blender.org/manual/en/latest/editors/3dview/navigate/navigation.html) and [Keymap](https://docs.blender.org/manual/en/latest/editors/preferences/keymap.html) | Default left-click selects, right-click opens the context menu (Blender's manual calls left-click the familiar standard); Shift+click adds/removes; box select is a drag with Shift/Ctrl variants; middle-drag and Space+drag pan; wheel zooms; Shift+wheel pans. | Left-click selects; middle-drag and Space+drag always pan; Shift+drag box-selects and Ctrl+Shift+drag adds; wheel zooms at the pointer; cursor and in-canvas hint state the gestures. | Right-click-select keymap, 3D orbit/dolly, Numpad views, lasso-select (no analogues in a 2D path diagram). |
| Visual Studio Code, [Basic editing](https://code.visualstudio.com/docs/editor/codebasics) and [Tips and tricks](https://code.visualstudio.com/docs/editing/tips-and-tricks) | Context-bearing clicks (`Ctrl+click` opens definition, `Alt+click` adds a cursor), `F2` rename, `Ctrl+Shift+S` Save as, `Ctrl+Enter` run-style chords, and commands available in both menus and visible UI. | `F2`/double-click rename; `Ctrl+Shift+S` and Shift+click Save = Save as; `Ctrl+Enter` runs PLS or the current analysis; status readouts and tooltips expose shortcuts; right-click alternatives always mirror visible controls. | Text-editor multi-cursor and column-selection gestures (not meaningful in a path-model table/canvas). |
| Apple Human Interface Guidelines, [Context menus](https://developer.apple.com/design/human-interface-guidelines/components/menus-and-actions/context-menus), macOS Help [Right-click on Mac](https://support.apple.com/guide/mac-help/mh35853/mac) and classic HIG [Selection Methods](http://hig.v2core.com/techpubs/mac/HIGuidelines/HIGuidelines-216.html) | Secondary click/Control-click opens a context menu for the item under the pointer; context menus are shortcuts and their commands should also exist in the main UI; Shift-click extends a list/range; Command-click toggles disjoint items; unavailable menu items are hidden rather than dimmed. | Right-click and Shift+Right-click context menus; right-click selects an unselected target or keeps an existing multi-selection; Shift+Right-click extends a table range first; Ctrl+click toggles disjoint rows/constructs; unavailable context-menu items are omitted (for example Paste only with constructs on the clipboard, Hide column only when more than one remains); every command is reachable without right-clicking. | Force-touch/trackpad gestures, Control-click as a required substitute on Windows. |
| Microsoft Support, [Select rows and columns in an Excel table](https://support.microsoft.com/en-us/office/select-rows-and-columns-in-an-excel-table-45385e2e-7c83-4d11-a056-79e4008af1d3) and Google Docs Editors Help, [Sort & filter your data](https://support.google.com/docs/answer/3540681?hl=en) | Clicking a column heading is the table sorting/selection affordance; Shift+click selects a contiguous range; Ctrl+click selects non-adjacent rows/columns; header actions expose sort/summary/hide. | Data headers click-sort (second click reverses) and Shift+click toggles the column summary; row click/Shift+click/Ctrl+click selection; `Ctrl+A` selects all shown rows and `Esc` clears; right-click row/header menus mirror toolbar actions; copy uses TSV (spreadsheet-friendly). | In-cell editing and formulas (the Sembery Data view is read-only except for group columns/import). Double-click copies the cell value instead of editing it, so no accidental data mutation is possible. |

## Interaction map

### Global shell (available from every tab)

| Action | Behaviour | Where |
| --- | --- | --- |
| Click Sembery logo / brand | Return to **Overview** (home); hover shows tooltip, pointer cursor, accessible button label "Sembery — Overview". | Nav rail header |
| Click nav item | Switch tab; tooltip shows `Ctrl+1`…`Ctrl+6`. | Nav rail |
| Click Settings | Open Settings (last category or Appearance); tooltip shows `Ctrl+,`. | Nav rail, top bar |
| Click project card | Open Overview if a project is loaded; otherwise open the project dialog. | Nav rail bottom card |
| Click Run PLS / Save / Open / Help / update chip | Existing actions; Save tooltip adds **Shift+click = Save as**; `Ctrl+S`, `Ctrl+O`, `F1`, `Ctrl+Enter` stay available. | Top bar |
| Shift+click Save | Open the Save-as dialog (`Ctrl+Shift+S`). | Top bar |
| Click `Zoom N%` | Fit the Model canvas (`F`); tooltip explains. | Status bar (Model) |
| Click `UI N%` | Open Settings > Appearance; **Shift+click** resets interface zoom to 100%; tooltip explains (`Ctrl+=`, `Ctrl+-`, `Ctrl+0`). | Status bar |
| Click `F1 shortcuts` | Open the Keyboard shortcuts dialog (F1). | Status bar |
| Click Project actions (`...`) | Top-bar popup: Open project..., Recent projects submenu (disabled when missing), Close project. Closing a clean project returns to Overview/welcome with recent projects; dirty projects prompt Save / Discard / Cancel (same prompt when opening/importing another project). | Top bar; Overview project-card overflow |
| Click recovery modal buttons | Startup recovery list: Recover reloads the draft and marks it dirty; Discard deletes that draft; Later hides the prompt and keeps drafts for the next launch. | Recovery modal |
| Click dialog buttons / backdrop rules | Settings, shortcuts and confirm dialogs handle their buttons; clicking the Settings backdrop closes Settings and is consumed (never triggers controls behind it). Modal content and backdrop consume clicks; Esc closes the top dialog. | Settings and dialogs |
| Keyboard shortcuts while typing | Suppressed while a text field has focus so typing never triggers canvas/table commands. | All tabs |

### Overview

| Action | Behaviour | Where |
| --- | --- | --- |
| Click stat tile | Navigate to its tab: Observations/Columns → Data, Constructs/Paths → Model, Saved analyses → Results; hover outline + tooltip "Open …". | Overview stat row |
| Click construct chip in Model structure | Select that construct and open Model with its inspector. | Overview > Model structure |
| Click path row (from/to/coefficient) | Select that path and open Model with the path inspector. | Overview > Model structure |
| Click saved-analysis chip | Open that result in Results. | Overview > Saved analyses |
| Click recent project | Open it; missing files are visually muted and do nothing on click. | Welcome / no-project Overview |
| Right-click recent project | Context menu: Open project, Show in folder (only if the file exists), Remove from recent list. | Welcome recent projects |
| Click `Open analysis launcher` / `Report & export` / buttons | Existing view switches, folder open, import, Run PLS. | Overview header |
| Drag/click PLS algorithm controls | Existing native combo/drag/checkbox interaction (drag numbers adjusts; click enters value; checkboxes toggle). | Overview PLS algorithm settings |

### Model canvas

| Action | Behaviour | Where |
| --- | --- | --- |
| Left-drag on empty canvas | Pan the view (new default; cursor Grab → Grabbing). | Model canvas |
| Middle-drag anywhere | Pan the view. | Model canvas |
| Space + left-drag anywhere | Pan the view. | Model canvas |
| Shift + left-drag on empty canvas | Box-select constructs; replaces the selection. | Model canvas |
| Ctrl+Shift + left-drag on empty canvas | Add constructs inside the box to the current selection. | Model canvas |
| Wheel | Zoom at pointer; `+` / `-` / `0` and `F` also zoom/fit. | Model canvas |
| Left-click construct | Select it (replaces selection); in Add-path mode picks source/target. | Model canvas |
| Shift+click / Ctrl+click construct | Toggle that construct in the multi-selection (inspector shows Align/Copy/Delete actions). | Model canvas |
| Ctrl+Shift+click construct | Select the whole connected component (node plus all constructs reachable through paths); status reports the count. | Model canvas |
| Left-click path | Select path; inspector shows Swap direction / Delete path. | Model canvas |
| Left-click empty canvas | Clear selection; in Add-path mode cancels connect mode. Shift/Ctrl-click empty keeps the selection. | Model canvas |
| Double-click construct (or F2) | Rename it (offline inline inspector field focused; selects only that construct). | Model canvas |
| Double-click empty canvas | Add a new construct at that point and focus its name. | Model canvas |
| Drag construct | Move it; if part of a multi-selection the whole group moves; grid snap applies when enabled; drag starts one undo step. | Model canvas |
| Alt+drag construct | Show a ghost copy ("copy · release to place") and duplicate the selected construct(s) at the release offset; originals stay put. Undo restores. | Model canvas |
| Ctrl+D | Duplicate selected construct(s) with a small offset (undoable). | Model canvas |
| Ctrl+C / Ctrl+V | Copy / paste selected constructs (Paste menu entry appears only when clipboard has constructs). | Model canvas |
| Ctrl+A | Select all constructs. | Model canvas |
| Delete / Backspace | Delete selected construct(s) or selected path (undoable). | Model canvas |
| Arrow keys | Nudge selection by 10 logical px (undoable). | Model canvas |
| Right-click construct | If unselected, select it; if already in a multi-selection, keep the selection; open selection-aware menu: Rename, Copy / Copy selection, Connect from here, Select connected, Switch mode, Duplicate, Delete construct / Delete selection (count shown). | Model canvas |
| Shift+Right-click construct | Add the construct to the current selection if needed, then open the same selection-aware menu. | Model canvas |
| Right-click path | Select path and open Reverse direction / Delete path. | Model canvas |
| Right-click empty canvas | Menu: Add construct here, Paste (when available), Select all, Auto layout, Fit view. | Model canvas |
| Hover node/path | Tooltip shows details plus current mouse/modifier hints; cursor changes (Grab, Grabbing, Crosshair in connect/box mode, Copy while Alt is held, PointingHand on paths). | Model canvas |
| Double-click empty state / canvas menu | Empty canvas also supports pan and the canvas menu; text explains "Drag to pan · double-click to add". | Model canvas |
| Toolbar buttons | Add path / New construct / Paste / Auto layout / Undo / Redo / Zoom / Fit / Indicators / Auto recalc / Export graph / Snap; all existing tooltips and shortcuts remain. | Model toolbar |
| Inspector | Name field (Enter/blur applies rename), mode chips, Add indicator, Remove indicator (X), Delete construct/path, Align selected, Copy, Delete selected, multi-selection chips (click = select only; Ctrl+click = remove from selection). | Model inspector |

### Data tab

| Action | Behaviour | Where |
| --- | --- | --- |
| Click column header | Sort ascending by that column; clicking the sorted header reverses to descending; ▲/▼ indicator and primary colour show active sort. | Data table header |
| Shift+click column header | Toggle column summary for that column (also shown by the summary dot); column summary shows n, mean, min, max and sum badges. | Data table header |
| Right-click column header | Menu: Sort ascending, Sort descending, Summarize column, Hide column (only while more than one column is visible), Copy column name. | Data table header |
| Click row | Select the row (highlighted with primary outline/fill). | Data table |
| Shift+click row | Select the inclusive contiguous range from the anchor row in the current displayed order. | Data table |
| Ctrl+click row | Toggle that row in the selection and move the anchor. | Data table |
| Ctrl+Shift+click row | Add the contiguous range to the existing selection. | Data table |
| Double-click cell | Copy the cell's formatted value to the clipboard; status confirms "Copied …". | Data table |
| Right-click row | Select the row if it was not selected (existing multi-selection is preserved); open menu: Copy cell, Copy row, Copy selected rows (when several selected), Filter by value, Summarize column, Hide column (when >1 visible), Clear selection. | Data table |
| Shift+Right-click row | Extend/select the range to the clicked row, then open the row context menu. | Data table |
| Ctrl+A | Select all rows currently shown by the filter (status reports count). | Data tab |
| Esc | Clear row selection. | Data tab |
| Ctrl+C | Copy selected rows as tab-separated values (visible columns, current sort/filter order) to the clipboard. | Data tab |
| Selected-rows toolbar | Shows `N selected`, Copy selected, Clear selection; copied text is TSV; status confirms count. | Data toolbar above table |
| Filter, Columns, Data groups, pagination | Existing controls: import/export CSV, column summary/sort selectors, filter box, Columns hide/show menu, group column picker, generate/clear groups, Previous/Next, rows-per-page. | Data toolbar |
| Hint line | "Click a row to select · Shift+click selects a range · Ctrl+click toggles · Double-click copies a cell · Right-click for actions · Click a header to sort · Shift+click a header for column summary" is always visible above the table. | Data tab |

### Results, Report and Analysis

| Action | Behaviour | Where |
| --- | --- | --- |
| Click result file chip | Open that saved result (tooltip mentions sorting/copying). | Results tab |
| Click table header | Sort the table ascending; click again reverses (▲/▼ indicator). | Results cards, Report preview, any `render_table` table |
| Double-click table cell | Copy the cell value to the clipboard; status confirms. | Results cards, Report preview |
| Right-click table cell | Copy cell / Copy row (row is tab-separated). | Results cards, Report preview |
| Click report export buttons | Existing HTML/Markdown/CSV/Excel/Word/All export actions; status message reports files. | Report tab |
| Click Included results chip | Open that result in the Results tab. | Report > Included results |
| Click analysis kind chip | Pick the analysis; hover shows its description. | Analysis launcher |
| Ctrl+Enter / Run analysis | Run the current analysis and open its result; outside Analysis `Ctrl+Enter` runs PLS. | Analysis tab / top bar |
| Analysis fields | Existing native controls (text fields, combo boxes, numeric fields, toggle chips) work as before; toggle-list chips toggle membership. | Analysis form |
| Result file list / all other buttons | Existing click behavior preserved; no click is assigned to purely informational text. | Results, Report, Analysis |

## Discoverability, conflicts and safety

- **Hints**: the Model canvas has a permanent two-line mouse/modifier hint; the Data tab has a hint line above the table; Results and Report display "Click a header to sort · double-click a cell to copy · right-click a cell for copy options"; every new control has a hover tooltip.
- **Shortcut reference**: F1 / Settings > Shortcuts now includes the *Clicks & modifiers* and *Tables (Data, Results, Report)* groups alongside General and Model canvas.
- **Cursors**: Grab/Grabbing for pan and node drag, Crosshair for box-select/connect, PointingHand for paths/buttons/links/table headers, Copy while Alt is held over a construct, Cell over Data rows.
- **No surprise modifiers**: modifiers change only clearly related actions; plain click is always safe/select/open; destructive operations are labeled (Delete construct / Delete selection / Delete path) and remain undoable (`Ctrl+Z`), except data-table selection clearing which only changes selection. A single click never deletes or overwrites.
- **Context menus are shortcuts, not the only home**: Copy/Paste/Rename/Mode/Connect/Duplicate/Delete exist on toolbar/inspector/shortcuts; data sort/summarize/hide also exist as dropdowns or toolbar actions; report/result chips open results from Overview/Report as well.
- **Unavailable items hidden**: context menus omit actions that cannot run (e.g. Paste with an empty construct clipboard, Hide column when it is the last visible column, recent-project Open/Show when the file is missing).
- **Typing safety**: all keyboard shortcuts are suppressed while a text field has focus; mouse interactions remain local to the widget under the pointer.
- **No conflicting gestures**: Space+left-drag pan is checked before box-select; Shift+drag is reserved for box-select on empty canvas and does not pan; Alt+drag only duplicates when the drag starts on a construct; right-click never replaces an existing multi-selection; Ctrl+Shift+click on a construct selects its connected component rather than toggling it off.

## Verification

- Unit tests: `row_selection_single_toggle_and_shift_range` (single, Shift range, Ctrl toggle, Ctrl+Shift additive range, replace), `duplicate_construct_names_stay_unique`; existing motion/zoom tests remain green (`pls-gui` 34 tests).
- Visual/live verification (Windows OS automation on a fresh isolated profile and a temp copy of the clean example, plus refreshed screenshots): left-drag empty-canvas pan, Shift+drag box select, Ctrl+Shift+drag additive box select, Ctrl+Shift+click connected selection, Alt+drag ghost preview and duplicate release + Ctrl+Z undo, Space+drag and middle-drag panning over a construct, Node context menu Switch to formative, path context menu Reverse direction on the right-clicked path only, canvas menu Add construct at the right-clicked point, Data row click/Shift range/Ctrl toggle, header click sort, Shift+click header summary, header menu Copy column name, row menu Copy selected rows, toolbar Copy selected, Ctrl+A shown rows, Esc clear selection, Ctrl+C TSV copy after clicking a row, double-click cell copy in Results, Results header sorting and cell context menu Copy cell, report included-result chip to Results, Ctrl+2/Ctrl+5/Ctrl+6 view switching, Ctrl+Enter running the current analysis, logo home, Observations stat tile, Model structure construct chip, saved-analysis chip, status bar UI% -> Appearance and F1 shortcuts readouts. All 33 screenshots refreshed at 2160x1380 with an isolated APPDATA.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (clean checkout: pls-core 62, pls-io 15, pls-cli reference 1, pls-dist 6, pls-gui 34).

### v1.10.0 verification notes

Live Windows OS automation on a temp copy of the clean example and isolated `%APPDATA%`:

- Settings opened from Model (grab cursor over canvas): pointer over the modal blank area reported the standard arrow cursor; after closing, hovering the canvas restored Grab. Clicking a theme option whose popup overlapped the GUI-scale slider changed the theme while `ui_scale` stayed `1.0`; dragging the GUI-scale rail directly still set `ui_scale` to `1.25`.
- Clicking the Settings backdrop over the nav rail closed the modal without activating the Settings nav item underneath; Esc also closed the modal.
- With Snap to 30 px on, dragging COMP by +80 logical screen points saved layout `[240,180]` (pointer-origin drag + snap). Empty-canvas panning 220x100 logical points moved the model with resistance and returned exactly to the fitted view after release.
- Data view on the clean example: click row 2 + Shift+click row 4 showed `3 selected`; clicking the SERVICEPROVIDER header sorted ascending. On a 1999x160 numeric sheet, vertical wheel and Shift+wheel horizontal scrolling updated virtualized rows/columns without visible gaps or memory growth.
- Autosave: after dragging a node and waiting 2.6 s, the project file hash/mtime were unchanged while a recovery draft existed with the dragged layout; Ctrl+S wrote the project file and removed the draft. After a forced process kill, relaunching with no arguments showed the recovery modal; Recover restored the dragged layout and project, and Save updated the project file and removed the draft. Closing a dirty project with Discard removed its draft, left the project file untouched and returned to Overview with the recent project listed; clicking the recent entry reopened it.
- Theme preview: `--theme sembery --flip-preview nightfall:0.95` and `:1.0` showed clean light-UI tiles with no dark blocks or old-theme outlines; the `:1.0` frame matched the normal light overview. `dark_to_light_flip_has_no_old_theme_outlines_near_the_end` covers the late-flip geometry.
