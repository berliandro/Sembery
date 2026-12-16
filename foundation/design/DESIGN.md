# Sembery: Design System (Material 3 Minimalist)

## Direction
Calm, editorial analytics workspace in the Material 3 / Material You idiom. A pale neutral canvas, white tonal surfaces, one confident indigo primary, a quiet teal secondary, pill-shaped tonal controls and 8px spacing rhythm. Classic is the base light set; seven further curated sets share the same roles and layout (see Theme sets). The model canvas is the focal artifact; chrome recedes. No decorative gradients, no glass, no emoji icons. Matte carbon and Meteorite add a procedural matte grain (no image assets, see below). v1.2.0 keeps this visual language while making the desktop shell complete: display-scale-aware zoom, categorized Settings, a five-level motion system, persistent window geometry, diagnostics and an opt-out update check.

## Color roles (Classic light theme; other sets reuse the roles)
| Role | Token | Hex |
| --- | --- | --- |
| Canvas | background | #F6F4FA |
| Card / surface | surface | #FFFFFF |
| Low container | surface_container | #EFECF5 |
| High container | surface_high | #E7E3F0 |
| Primary | primary | #4A4BD8 |
| On primary | on_primary | #FFFFFF |
| Primary container | primary_container | #E2E1FF |
| On primary container | on_primary_container | #1B1B6F |
| Secondary | secondary | #0F766E |
| Secondary container | secondary_container | #C9F2EC |
| On secondary container | on_secondary_container | #06403B |
| Text | on_surface | #1B1B23 |
| Secondary text | on_surface_variant | #5E5C6B |
| Outline | outline_variant | #D9D5E3 |
| Error | error | #B3261E |
| Success | success | #146C43 |

Dark theme mirrors the roles: canvas #121218, surface #1B1B23, primary #B9B8FF, on_primary #1D1D6B, primary_container #303070, on_primary_container #E2E1FF, text #E8E5F0, muted #B4B0C4, outline #3A3846.

### Theme sets (`theme.rs`)

Eight curated sets; v1.2.0 presents them in a Settings > Appearance dropdown with a palette swatch beside the selected set and every option (the top-bar theme cycle button was removed). Legacy CLI `light`/`dark` map to Classic/Nightfall.

| Set | Character |
| --- | --- |
| Classic | Light base set; indigo/teal roles above (legacy light). |
| Ash grey | Muted grey light set. |
| Matte carbon | Dark carbon set with procedural matte grain. |
| Nightfall | Dark set mirroring the roles above (legacy dark). |
| Meteorite | Dark set with procedural matte grain. |
| Aurora | Own curated set. |
| Sage | Own curated set. |
| Colorblind dark | Dark, Okabe-Ito-inspired blue/orange/vermillion/pink palette. |

Matte grain: `widgets.rs::paint_matte_texture` paints deterministic light/dark micro-dots seeded from grid coordinates (no image assets or new dependencies). Under grain themes the root background/panels are transparent so the texture shows through; the canvas can also paint grain. High contrast is a variant on any set (`Palette::high_contrast`): stronger borders, text and shadow. At the Exaggerated animation level, changing the theme plays the flip-tile transition described under Motion and interaction.

Contrast: body and secondary text meet 4.5:1 on their surfaces; primary button text is white on #4A4BD8; selected nav uses primary_container with on_primary_container text.

## Typography
System proportional sans (egui default family), monospace only for numeric tables and values.
- Display/Page title: 26px, strong, on_surface.
- Section title: 17px, strong.
- Body: 14px; secondary 13px.
- Labels/overline: 11.5px, tracked uppercase-ish only for table headers, never as a heading eyebrow.
- Numeric table cells: 13px monospace, tabular alignment.
Scale and weight carry hierarchy, not color alone. Settings > Appearance adjusts Text size (80–140%, applied in text styles) and Interface zoom (75–175%, see Display scaling & zoom); Windows display scale is detected natively and shown alongside both.

## Spacing and shape
- 4px base; component gaps 10–12px, card padding 18–20px, section gaps 22–26px; more space above headings than below.
- Corner radii: cards 18px, controls/buttons 12px, chips 10px, nav pills 14px, search/inputs 12px.
- Elevation: cards use a 1px outline plus one soft shadow (offset [0,2], blur 8, 6–8% black). No hard/offset costume shadows, no nested cards.
- Buttons: filled primary for the one main action per view; tonal (primary container) for secondary; outlined/ghost for tertiary.

## Components
- Navigation rail (236px): brand mark, four destinations (Overview, Data, Model, Results) with drawn 18px line icons, current item shown as a tonal pill, a **Settings** item with gear icon and selection highlight, project card at the bottom. Report lives as a destination in the top action area/overview and results export.
- Top bar: view title + project name, **Update vX** chip when an update is available (opens Settings > About & updates), Help icon, labelled tonal **Settings** button with gear icon (or Ctrl+,), Open, Save, primary Run PLS action. The theme cycle button was removed entirely in v1.2.0; theme is chosen in Settings > Appearance.
- Cards for content groups; tables with quiet alternating rows, strong header text, horizontal scroll when needed.
- Analysis launcher: a card with analysis selector, dynamic parameter controls and a single Run action; results appear in a saved-results tab.
- Model canvas: constructs as rounded cards (surface, primary outline when selected, small R² badge when available), indicators as tiny pills underneath, paths as 2px arrows with coefficient pills. Add-path mode is a tonal banner; selection is always visible and mirrored in the inspector. Live validation draws red/amber borders, "!" badges and red error paths, with a Problems strip of clickable error/warning chips; hover tooltips mention problems. Free placement by default, with optional Snap (30px grid on drag), dot-grid toggle, align selected, box/group drag, auto layout, zoom/pan, hide indicators and 10px arrow-key nudge.
- Graph export dialog: Model toolbar **Export graph** opens Copy PNG to clipboard, Save PNG..., Save SVG..., **Override background** (plain white, no dot grid), **Hide indicators in export**. PNG is the cropped current canvas view (screenshot), not a re-rendered scene.
- Empty, loading, error states: plain text with a concrete next step; errors in an error_container banner.

## Display scaling & zoom (v1.2.0)
- Native scale comes from egui-winit/winit per-monitor tracking; winit 0.30.13 enables Per-Monitor V2 DPI awareness on Windows (`SetProcessDpiAwarenessContext`). egui computes `pixels_per_point = zoom_factor * native_pixels_per_point`.
- v1.2 calls `ctx.set_zoom_factor(prefs.ui_scale)`. (v1.1 called `set_pixels_per_point(1.0)`, which set zoom_factor = 1/native and forced 1.0 physical px/point, producing tiny UI on high-DPI screens such as 150%.)
- Interface zoom is an explicit user multiplier on the Windows display scale: 75%–175% in 5% steps, default 100%; custom slider in Settings > Appearance, Reset zoom button, global Ctrl+= / Ctrl+- / Ctrl+0 (10% steps) and a status-bar "UI N%" readout with tooltip. Settings shows Windows display scale, interface zoom and effective scale; native scale changes are logged.
- Legacy preference migration: old absolute `ui_scale` resets to 1.0 because zoom is now relative to Windows scale.
- Screenshot reminder: 2160x1380 physical pixels at 150% native scale = 1440x920 logical points.

## Settings architecture (v1.2.0)
The small Preferences window was replaced by a modal **Settings** dialog (`egui::Modal` via `widgets.rs::animated_modal`) with a left category rail and scrollable right pane. It applies instantly, auto-saves, and has footer actions **Reset all settings** (inline confirm: second click within 4 s) and **Done**. Escape or the close button closes it. Opening and closing both animate with the current motion level.

| Category | Contents |
| --- | --- |
| Appearance | Theme dropdown with palette swatch beside the selected theme and every option (Light/Dark label, check for selected), high contrast checkbox, interface zoom slider (75–175%), text size slider (80–140%), reset buttons, effective-scale readout, shortcut hint. |
| Motion | Five animation level chips, description card, all-level descriptions table, Intensity 50–150% and Speed 50–150% sliders (disabled when Off), Reset motion, note when the Exaggerated flip-tile transition is active. |
| Sound | Enable sound notifications checkbox (default off); Preview sounds rows Tap / Success / Notify / Error with Play buttons that work even when notifications are off; Kenney Interface Sounds CC0 1.0 credit line. |
| Language | English / Bahasa Indonesia chips, fallback note, note that statistical notation stays standard. |
| Editor & data | Snap to grid, show canvas dot grid, rows per page (25 / 50 / 100). |
| Workspace | Restore window size & position, autosave toggle, reopen most recent project, recent project count + Clear recent projects. |
| Shortcuts | Grouped keyboard reference inline (same widget as the F1 modal): General and Model canvas. |
| About & updates | App identity, version and licence; updates section (auto-check checkbox, status Idle / Checking / Up to date / Available with Open release page / Error, Check now, Last checked UTC); GitHub repository and Report an issue buttons; Diagnostics section (OS/arch/display scale/zoom/config path/log path, Copy diagnostics header + last 40 log lines, Open log file, Open config folder, recent log tail); credits/licence line. |

Entry points: top-bar tonal **Settings** button with gear icon, navigation-rail Settings item with gear icon and selection highlight, and Ctrl+,. Each category has an intro line and descriptions under its controls. Category icons: Palette, Sparkle, Speaker, Globe, Sliders, Monitor, Keyboard, Info. Added hand-drawn code icons in `widgets.rs`: Gear, Palette, Speaker, Globe, Monitor, Keyboard.

## Motion and interaction (v1.2.0)
`motion.rs` defines five animation levels. Balanced is the default. Base timings are before the Speed multiplier:

| Level | Description | Widget/style | Dialog | View | Amplitude | Easing |
| --- | --- | --- | --- | --- | --- | --- |
| Off | No motion at all. Also honours reduce-motion preferences. | 0 s | 0 s | 0 s | 0 | linear |
| Minimal | Quick 50-100 ms fades only; no sliding, scaling or theme sweep. | 0.05 s | 0.10 s | 0.08 s | 0.35 | linear |
| Balanced (default) | The default: short fades and slides for buttons, views and dialogs, opening and closing. | 0.11 s | 0.20 s | 0.16 s | 1.0 | cubic_out |
| Dynamic | Springier feedback, slightly longer transitions and more pronounced dialog motion. | 0.17 s | 0.28 s | 0.24 s | 1.45 | cubic_out |
| Exaggerated | Everything in Dynamic plus stronger feedback and the flipping-tile theme transition. | 0.24 s | 0.38 s | 0.34 s | 2.0 | exponential_out |

- Intensity (0.5–1.5) scales travel/scale and press offsets; Speed (0.5–1.5) divides durations (higher = faster). Off or screenshot automation uses instant timings (0 s).
- `style animation_time` is set from `motion::style_seconds`; widgets use `motion::tween_bool` for hover/press/nav/chip animations. Focus remains visible on every control via egui's keyboard focus stroke; hover uses a 1.5px primary outline. Dragging constructs moves them freely (optional 30px snap) and persists in the project file.

### Dialog opening and closing
`widgets.rs::animated_modal` uses `ctx.animate_bool_with_time_and_easing` with the level's dialog duration. The modal backdrop alpha scales with progress; card content fades via `ui.set_opacity` and slides/scales around screen centre using `ui.with_visual_transform` with `TSTransform`: scale `1 - 0.030 * strength * (1 - progress)`, vertical offset `(1 - progress) * 10 * strength * 0.5`, where `strength = amplitude * intensity` capped at 2.6. Closing keeps rendering while progress > 0.001, so Settings, Keyboard shortcuts, Graph export, File changed on disk and Unsaved changes all animate both ways. View changes fade/slide with the view timings.

### Exaggerated flip-tile theme transition
Only at the Exaggerated level: changing the theme in Settings starts `ThemeFlip` (0.85 s / speed, speed clamped). The underlying UI already renders the new theme on the next frame; an overlay painted on `Order::Tooltip` after dialogs covers the whole window and makes old-palette mosaic tiles flip away from the top-right corner.
- Implementation: one untextured `egui::Mesh` rebuilt per frame (no textures/assets, one draw call). A triangle grid is sized from physical pixels (`logical rect * pixels_per_point`): `cols = clamp(round(physical_w / 52), 10, 46)`, `rows = clamp(round(physical_h / 52), 8, 34)`, alternating diagonal split per cell, with two distinct palette tints per cell from the old theme (mosaic).
- Timing: wavefront stagger takes 62% of the timeline by diagonal distance from the top-right; each tile flips for the remaining 38% with vertical scale `|1 - 2 * local|`, switching from opaque old-palette colours to translucent new-theme accent colours that fade out. Vertex cap: `46 * 34 * 6` vertices in a single mesh. `ctx.request_repaint()` runs while active. The level is the only gate (Off through Dynamic switch themes without it); `--flip-preview <from-theme>:<progress>` (for example `classic:0.38`) paints a fixed preview for screenshots/docs.

## Desktop completeness (v1.2.0)
- **Window geometry**: `prefs.rs` stores `window_size` (`[f32; 2]`, OS logical px at 100% zoom), `window_position`, `window_maximized` and `restore_window` (default true). `main()` passes saved inner size/position/maximized to `ViewportBuilder`, sets minimum inner size 980×660, `with_clamp_size_to_monitor_size(true)`, app id `sembery` and the code-drawn icon. `track_window_geometry` runs after frame 5 for non-screenshot sessions, derives logical size/position as egui points × interface zoom, ignores minimized/maximized for normal size/position, debounces saves at 0.8 s and saves on exit via `on_exit`. Restored positions are validated on Windows via Win32 `EnumDisplayMonitors`/`GetMonitorInfoW`/`GetDpiForSystem`: at least 120×72 logical DIP-equivalent px must overlap a monitor work area, otherwise the window is centered; non-Windows returns true. A unit test rejects off-screen positions.
- **Close handling and title**: `close_requested` is intercepted (`ViewportCommand::CancelClose`) when the project is dirty, opening an animated **Unsaved changes** modal: **Save & close** (saves and only closes if the save succeeds with no conflict), **Discard & close**, **Cancel**. Window title shows the project name prefixed by "• " when dirty, else "Sembery · PLS-SEM", updated via `ViewportCommand::Title`. Preferences and the log are saved on close; `on_exit` saves preferences and logs normal shutdown.
- **Preferences robustness**: atomic save (temp + rename, copy fallback); corrupt files are backed up to `preferences.corrupt.json` and logged; UTF-8 BOM stripped; legacy migration (`animation_level` absent: old absolute `ui_scale` resets to 1.0, boolean `animations = false` maps to Off); sanitized ranges (`ui_scale` 0.75–1.75 step 0.05, `font_scale` 0.8–1.4, intensity/speed 0.5–1.5, rows 25/50/100, window size >= 600×420).
- **Diagnostics**: local rotating log `%APPDATA%\Sembery\logs\sembery.log` (rotates to `sembery.log.1` above 512 KiB, UTC timestamps). Logged events include start/ready (version, DPI scale, zoom, theme, language, motion), display-scale changes, open/save/import results, analysis failures, theme changes, update-check events, save conflicts and close/exit. A panic hook writes `crash.flag` and logs the panic; the next launch reads/removes the flag and shows an error banner pointing to Settings > About & updates. Settings > About & updates shows the recent log tail and offers Copy diagnostics (header + last 40 log lines), Open log file and Open config folder (`explorer /select`, macOS `open`, `xdg-open`).
- **Update check**: background thread runs system `curl` (`CREATE_NO_WINDOW` on Windows) against `https://api.github.com/repos/berliandro/Sembery/releases/latest` with `Accept: application/vnd.github+json`, `User-Agent: Sembery-UpdateCheck`, `--connect-timeout 5`, `--max-time 10`; parses `tag_name`/`html_url`/`published_at`; compares versions numerically (prerelease suffix ignored). States: Idle, Checking, UpToDate, Available(info), Failed(error). Auto-check at startup when `check_updates` (default true) and the last check is more than 24 h old or absent (disabled in screenshot automation); automatic failures are silent but shown in Settings; **Check now** is manual; last-checked time is saved; the top-bar **Update vX** chip opens Settings > About & updates; **Open release page** uses egui `OpenUrl`. No telemetry or account. Requires network access and system `curl`.
- **Accessibility**: egui AccessKit labels through `Response::widget_info` for custom painted buttons (`Role::Button`, enabled/disabled), icon buttons, nav items, chips, sliders (`Role::Slider` with value), the theme dropdown (`Role::ComboBox`) and each theme option. The custom slider supports click/drag, Arrow keys and a focus ring; buttons/nav/dropdown have focus rings; high contrast palette; standard egui checkboxes; minimum interactive heights preserved. F11 toggles fullscreen; Esc closes dialogs/cancels (skipped while an egui popup is open); the shortcut reference is grouped General / Model canvas in both F1 and Settings. Partial: not a certified screen-reader audit.
- **App icon and release**: `icon.rs` generates a 256×256 RGBA icon with 3× supersampling (rounded indigo→teal tile plus three-node path glyph) once at startup and passes it to `ViewportBuilder::with_icon`; no raster files; unit test checks shape/alpha. Release builds use `windows_subsystem = "windows"`; the binary implements `--version`/`-V` and `--help`/`-h`. Workspace version is 1.2.0 with `apps/sembery/CHANGELOG.md`; release zip includes `CHANGELOG.md` and `SOUND-CREDITS.md`. No new dependencies in v1.2.0.

## Status bar, tooltips and help
- Bottom status bar (30px, surface fill): project summary or Ready text on the left; saved/autosaved state, selection summary, zoom percentage in Model view, "UI N%" interface zoom readout with tooltip and `F1 shortcuts` on the right.
- Canvas tooltips are flat surface cards with an outline and up to 4 lines (name/mode/indicators/quality for nodes; from → to and coefficients for paths).
- The F1 Keyboard shortcuts window is a modal `animated_modal` with a striped two-column reference grouped **General** and **Model canvas** and a clean-room footer note.
- Toasts/banners: tonal fills (primary/success/error containers), auto-dismiss after 5 seconds for non-errors, manual dismiss button for errors. A crash banner on next launch points to Settings > About & updates.
- Dialogs: Settings (Ctrl+,), Unsaved changes, graph export dialog, File changed on disk (Overwrite disk / Reload from disk / Cancel, when save/autosave stamp check detects an external change), Keyboard shortcuts (F1). All use animated open and close.
- Localization chrome: EN/ID runtime switch in Settings > Language (default English). The dictionary has 492 entries covering shell/nav/top bar, Settings and dialogs, shortcuts, welcome, overview, data/model/report chrome, graph dialog, Results and analysis launcher/form labels; English fallback remains for dynamic strings, result file display names and `pls_io` report section titles/notes.

## Localization coverage (v1.2.0)
- `i18n.rs` now holds 492 dictionary entries. `views.rs` and `analysis.rs` are widely wrapped (Model view/toolbar/inspector, Results, Analysis launcher/form labels/descriptions, validation errors); `main.rs` wraps settings, menus, dialogs, shortcuts, overview, data and report chrome.
- English fallback covers dynamic `format!`/error strings, result file display names and `pls_io` report section titles/notes; technical statistical notation stays standard. Settings > Language notes this fallback and that notation is not translated.

## Sound

Optional UI sounds are off by default (Settings > Sound **Enable sound notifications**), so the app is silent unless the user enables them; Preview sounds Play buttons work even while notifications are off. When on, four short bundled clips from Kenney **Interface Sounds** (CC0 1.0, https://kenney.nl/assets/interface-sounds) give subtle feedback: `tap.ogg` (`click_001.ogg`) on button/chip/nav clicks, `success.ogg` (`confirmation_001.ogg`) for success status, `notify.ogg` (`pluck_001.ogg`) for info status, and `error.ogg` (`error_001.ogg`) for errors. Clips are 0.1–0.3 s, 16-bit mono OGG (4–9 KB each, ~27 KB total) bundled in `crates/pls-gui/assets/sounds/` with `CREDITS.md`; they are decoded once in memory to WAV and played asynchronously through Windows winmm (no-op elsewhere, no runtime network access). The clips are unchanged in v1.2.0.

## Accessibility
Minimum interactive height 34px, primary 38px. Never color alone: verdicts and states carry words. Tables keep numbers right-aligned via monospace. All sets preserve contrast roles; the high-contrast variant strengthens borders, text and shadow on any set. Custom painted controls expose AccessKit labels and roles (button, slider with value, combo box and options); sliders are keyboard-operable with Arrow keys and show a focus ring; checkboxes use standard egui widgets. Text size (80–140%) and interface zoom (75–175%, relative to the Windows display scale) are user preferences; the Off motion level disables all animation and the Minimal level keeps only short fades. Validation status is never color alone: Problems chips carry error/warning words and "!" badges. Partial: not a certified screen-reader audit.

## Research references (v1.2.0)
- Microsoft Learn, "High DPI Desktop Application Development on Windows": Per-Monitor V2 is the recommended awareness mode, handled here by egui-winit/winit.
- Microsoft Learn, UX checklist "Top violations": set a minimum window size below which content is unusable (980×660 here).
- Windows 11 Settings app: permanent left sidebar of categories with a right detail pane. macOS HIG Preferences: grouped panes/toolbar. GNOME HIG dialogs: instant apply without an OK button (Settings applies instantly, auto-saves, Done closes).
- Multi-monitor window restore guidance: verify a saved position still intersects a connected monitor with a meaningful area before restoring, otherwise center the window.
- Update check guidance: background, best-effort check with an off switch, manual check, silent offline failure and no telemetry; GitHub Releases API as the data source.
- egui 0.38.0: `Context::set_zoom_factor` vs `set_pixels_per_point` (`pixels_per_point = zoom_factor * native_pixels_per_point`); `animate_bool_with_time_and_easing` automatically requests repaints; custom painting via `Mesh` (single draw call), `ui.with_visual_transform` and `set_opacity`; `ctx.request_repaint()` while animating.
- Locally verified sources: egui 0.38.0 `context.rs`/`viewport.rs`/`modal.rs`/widgets, egui-winit 0.38 viewport-builder units, winit 0.30.13 `dpi.rs` Per-Monitor V2, lewton 0.10.2 API (unchanged sounds).

## Verification
Run the app at 1440x900 and 1200x760, capture Overview, Model, Results and Analysis views with the built-in screenshot flag, check spacing, contrast, truncation and states, and run the Impeccable detector on changed UI files (v1.2.0 detector run handled separately in the final pass). Check DPI/zoom at native 100% and 150% (2160x1380 physical = 1440x920 logical points), all eight Settings categories, the five motion levels and the `--flip-preview <theme>:<progress>` transition preview.

Screenshot set under `apps/sembery/screenshots/` (v1.2.0 final pass refreshes existing names and adds new files): existing names refreshed — overview, welcome, model, data, results, analysis, analysis_higher_order, analysis_cbsem, report, overview_dark, shortcuts, preferences (now Settings > Appearance), graph_export, problems, lang_id, theme_matte_carbon, theme_nightfall, theme_meteorite, theme_colorblind_dark, theme_aurora, theme_ash_grey, theme_sage; new — theme_picker, theme_flip, settings_motion, settings_sound, settings_workspace, settings_about, settings_language, settings_keyboard, settings_editor, settings_sound_id. Captured via CLI flags including `--theme`, `--lang`, `--settings`, `--theme-menu-open`, `--flip-preview` and `--screenshot`.
