# Sembery: Design System (Material 3 Minimalist)

## Direction
Calm, editorial analytics workspace in the Material 3 / Material You idiom. A pale neutral canvas, white tonal surfaces, one confident indigo primary, a quiet teal secondary, pill-shaped tonal controls and 8px spacing rhythm. Classic is the base light set; seven further curated sets share the same roles and layout (see Theme sets). The model canvas is the focal artifact; chrome recedes. No decorative gradients, no glass, no emoji icons. Matte carbon and Meteorite add a procedural matte grain (no image assets, see below). v1.2.0 keeps this visual language while making the desktop shell complete: display-scale-aware zoom, categorized Settings, a five-level motion system, persistent window geometry, diagnostics and an opt-out update check. v1.3.0 polishes the same shell with per-event selectable UI sounds, a non-blocking triangle-flip theme transition and a detached-island interface zoom slider micro-animation.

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
Scale and weight carry hierarchy, not color alone. Settings > Appearance adjusts Text size with a slider (80–140%, applied in text styles) and Interface zoom with a slider (75–175%, 5% steps; see Display scaling & zoom) that detaches into a floating island while dragged; Windows display scale is detected natively and shown alongside both.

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

## Display scaling & zoom (v1.3.0)
- Native scale comes from egui-winit/winit per-monitor tracking; winit 0.30.13 enables Per-Monitor V2 DPI awareness on Windows (`SetProcessDpiAwarenessContext`). egui computes `pixels_per_point = zoom_factor * native_pixels_per_point`.
- v1.2 calls `ctx.set_zoom_factor(prefs.ui_scale)`. (v1.1 called `set_pixels_per_point(1.0)`, which set zoom_factor = 1/native and forced 1.0 physical px/point, producing tiny UI on high-DPI screens such as 150%.)
- Interface zoom is an explicit user multiplier on the Windows display scale: 75%–175% in 5% steps, default 100%. Settings > Appearance keeps a custom-painted "Interface zoom" slider (`widgets::zoom_slider`, state `ZoomSliderState`) in the same visual language as the Text size slider: label on the left, rail + filled progress + primary knob in the middle, monospace percentage badge on the right; only the rail/knob hit area (±14 px) starts a drag (presses on the label or badge are ignored). Reset zoom remains in the row below; global Ctrl+= / Ctrl+- / Ctrl+0 (10% steps), the status-bar "UI N%" readout with tooltip and the Settings readout of Windows display scale, interface zoom and effective scale remain; native scale changes are logged. Font "Text size" uses the shared `widgets::slider` (80–140%). Keyboard Arrow keys adjust the focused inline slider immediately (5% steps) and AccessKit exposes `Role::Slider` with label "Interface zoom: N%". While the pointer is held on the rail/knob, the slider detaches into a floating rounded island pinned to its physical screen position/size while the rest of the window scales live (see Motion and interaction); no screenshot captures the transient drag (`preferences.png` shows the slider at rest).
- Legacy preference migration: old absolute `ui_scale` resets to 1.0 because zoom is now relative to Windows scale.
- Screenshot reminder: 2160x1380 physical pixels at 150% native scale = 1440x920 logical points.

## Settings architecture (v1.3.0)
The small Preferences window was replaced by a modal **Settings** dialog (`egui::Modal` via `widgets.rs::animated_modal`) with a left category rail and scrollable right pane. It applies instantly, auto-saves, and has footer actions **Reset all settings** (inline confirm: second click within 4 s) and **Done**. Escape or the close button closes it. Opening and closing both animate with the current motion level.

| Category | Contents |
| --- | --- |
| Appearance | Theme dropdown with palette swatch beside the selected theme and every option (Light/Dark label, check for selected), high contrast checkbox, interface zoom slider 75–175% (custom `widgets::zoom_slider`, 5% steps; at rest shows label, rail/fill/knob and percentage badge; detaches into a floating island while dragged), text size slider (80–140%, shared `widgets::slider`), reset buttons, effective-scale readout, shortcut hint. |
| Motion | Five animation level chips, description card, all-level descriptions table, Intensity 50–150% and Speed 50–150% sliders (disabled when Off), Reset motion, note when the Exaggerated flip-tile transition is active. |
| Sound | Enable sound notifications checkbox (default off); **Sounds per event** section with description and four rows (Tap / Success / Notify / Error): event label + description on the left, custom dropdown (None + 8 bundled clips; popup styled like the theme picker with checkmark, AccessKit label, tap sound) and **Play** button on the right. Selecting an option saves preferences immediately and plays a preview; Play previews the current selection and is disabled when None; previews work even while notifications are off; Kenney Interface Sounds CC0 1.0 credit line (no attribution required). |
| Language | English / Bahasa Indonesia chips, fallback note, note that statistical notation stays standard. |
| Editor & data | Snap to grid, show canvas dot grid, rows per page (25 / 50 / 100). |
| Workspace | Restore window size & position, autosave toggle, reopen most recent project, recent project count + Clear recent projects. |
| Shortcuts | Grouped keyboard reference inline (same widget as the F1 modal): General and Model canvas. |
| About & updates | App identity, version and licence; updates section (auto-check checkbox, status Idle / Checking / Up to date / Available with Open release page / Error, Check now, Last checked UTC); GitHub repository and Report an issue buttons; Diagnostics section (OS/arch/display scale/zoom/config path/log path, Copy diagnostics header + last 40 log lines, Open log file, Open config folder, recent log tail); credits/licence line. |

Entry points: top-bar tonal **Settings** button with gear icon, navigation-rail Settings item with gear icon and selection highlight, and Ctrl+,. Each category has an intro line and descriptions under its controls. Category icons: Palette, Sparkle, Speaker, Globe, Sliders, Monitor, Keyboard, Info. Added hand-drawn code icons in `widgets.rs`: Gear, Palette, Speaker, Globe, Monitor, Keyboard. v1.3.0 adds custom widget code in `widgets.rs`: `dropdown` (per-event sound choices) and `zoom_slider` / `ZoomSliderState` (interface zoom slider with detached-island drag animation); the localization dictionary now has 526 entries (sound section title/description and 32 option labels added).

## Motion and interaction (v1.3.0)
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

### Detached-island interface zoom slider (v1.3.0)
The Settings > Appearance interface zoom slider (`widgets::zoom_slider`, state `ZoomSliderState`) has a code-only drag micro-animation that is non-blocking and live: the rest of the app keeps scaling underneath while the slider itself stays physically pinned.

- **Detach and pin**: pressing the rail/knob hit area (±14 px; presses on the label or percentage badge do not start a drag) detaches the row into a floating rounded "island" panel on `Order::Tooltip` (lifted `p.surface` panel, 14 px-scaled radius, thin `outline_variant` stroke and soft multi-layer shadow via `paint_zoom_shadow`). The island stays pinned to its physical screen position/size using a `start_ppp / current pixels_per_point` scale factor on the stored start row rect, so its physical size, label text, track, knob and percentage badge stay fixed on screen while the rest of the GUI rescales and reflows live underneath (`prefs.ui_scale` updates every drag frame and `ctx.set_zoom_factor` applies it). Pointer mapping uses the pinned island's track bounds so the value stays stable (no pointer-feedback oscillation).
- **Cut-out**: `paint_zoom_hole` draws a clean rounded cut-out matching the modal/window surface (`p.surface` fill, 14 px-scaled radius, thin `outline_variant` border, subtle inset shadow stroke) in the layout slot where the slider normally sits; the hole moves and scales with the rest of the GUI while the island stays physically pinned. `paint_zoom_island` draws the panel/shadow and `paint_zoom_contents` draws the label, rail, fill, knob and badge.
- **Motion levels**: lift height = `motion::travel(8.0)` (≈4 pt at Balanced, 0 at Off, ≈1.4 pt at Minimal, ≈5.8 pt at Dynamic, ≈8 pt at Exaggerated, scaled by Intensity); shadow strength = `level.amplitude() * intensity`; lift-in uses style timing (`style_seconds`). Release settle base durations come from `AnimationLevel::zoom_release_seconds`: Off 0 s, Minimal 0.08 s, Balanced 0.16 s, Dynamic 0.20 s, Exaggerated 0.26 s, divided by Speed.
- **Settle and re-glue**: on release the island enters a settle phase interpolating its row rect and content scale from the pinned release state to the new in-place layout rect with ease-out cubic, while lift decays quadratically to 0 and the island panel opacity/shadow/outline fade out (the cut-out border fades too). When settle completes the normal inline slider is drawn in place with no pop; re-grabbing during settle starts a new drag; Off or zero-duration levels re-glue immediately. Repaints are requested while dragging/settling for a 60 fps feel; preferences are saved once when the interaction settles rather than every drag frame.
- **Input and accessibility**: keyboard Arrow keys work when focused (inline, immediate, 5% steps); AccessKit `Role::Slider` label "Interface zoom: N%" is retained; Reset zoom and Ctrl+= / Ctrl+- / Ctrl+0 (10% steps) remain. The animation is code-only painting (no assets); no screenshot captures the transient state (`preferences.png` shows the slider at rest). Tests `widgets.rs::zoom_tests::zoom_slider_detaches_pins_and_reglues` and `zoom_slider_ignores_presses_on_label` cover the state machine and label-press rejection.

### Exaggerated flip-tile theme transition (v1.3.0)
Only at the Exaggerated level: changing the theme in Settings starts `ThemeFlip` (0.85 s / speed, speed clamped 0.5–1.5); lower levels switch themes instantly. v1.3.0 redesigns the transition as a non-blocking wave: the app applies the new theme immediately on the next frame and stays fully interactive. The overlay is paint-only on the `Order::Tooltip` layer after dialogs (no `Sense`/widget; it never captures pointer or keyboard input).

- **Triangle model**: the window is divided into small triangles (~32 physical px cells; about 21 logical px at 150% scale). Each cell is split into two triangles with an alternating diagonal (`(col + row) % 2`), and each triangle has its own distance/jitter-based start time, so triangles flip independently. Each triangle flips in place around its own centroid: projected vertical scale `|1 - 2 * local|` (edge-on at midpoint). The first half (front face) is a patch of the outgoing theme (old palette tokens, lighter top / darker bottom vertices via `tint_color` preserving alpha); the second half (back face) is a patch of the incoming theme (new palette `primary`, `secondary`, `primary_container`, `surface_high`, alpha 235) fading out over the last 38% of the flip to settle into the UI.
- **Grid**: sized from physical pixels (`logical rect * pixels_per_point`): `cols = clamp(round(physical_w / 32), 14, 72)`, `rows = clamp(round(physical_h / 32), 10, 48)`.
- **Wavefront timing**: the wave spreads from the top-right corner by diagonal distance `(1 - nx) * 0.62 + ny * 0.38`; stagger spans 82% of the timeline (`stagger_span = 0.82`) and each triangle flips for 18% (`flip_span = 0.18`). Triangles before or after their flip are skipped, so only a narrow active wavefront band (roughly a fifth to a quarter of the screen) is drawn at any moment.
- **Rendering**: one untextured `egui::Mesh` rebuilt per frame (one draw call, no textures/assets), vertices reserved for at most `cols * rows * 6` = `72 * 48 * 6`; `ctx.request_repaint()` runs while active. The level is the only gate; `--flip-preview <theme>:<progress>` paints a fixed preview for screenshots/docs (the refreshed `theme_flip.png` uses `classic:0.40` with `--theme aurora`). Test `theme_flip_mesh_spans_then_clears` checks progress 0 empty, 0.16 and 0.38 non-empty (0.38 below half the full-grid vertex cap, proving the active-only band), 1.0 empty and ppp 2.5 non-empty.

## Desktop completeness (v1.2.0, updated in v1.3.0)
- **Window geometry**: `prefs.rs` stores `window_size` (`[f32; 2]`, OS logical px at 100% zoom), `window_position`, `window_maximized` and `restore_window` (default true). `main()` passes saved inner size/position/maximized to `ViewportBuilder`, sets minimum inner size 980×660, `with_clamp_size_to_monitor_size(true)`, app id `sembery` and the code-drawn icon. `track_window_geometry` runs after frame 5 for non-screenshot sessions, derives logical size/position as egui points × interface zoom, ignores minimized/maximized for normal size/position, debounces saves at 0.8 s and saves on exit via `on_exit`. Restored positions are validated on Windows via Win32 `EnumDisplayMonitors`/`GetMonitorInfoW`/`GetDpiForSystem`: at least 120×72 logical DIP-equivalent px must overlap a monitor work area, otherwise the window is centered; non-Windows returns true. A unit test rejects off-screen positions.
- **Close handling and title**: `close_requested` is intercepted (`ViewportCommand::CancelClose`) when the project is dirty, opening an animated **Unsaved changes** modal: **Save & close** (saves and only closes if the save succeeds with no conflict), **Discard & close**, **Cancel**. Window title shows the project name prefixed by "• " when dirty, else "Sembery · PLS-SEM", updated via `ViewportCommand::Title`. Preferences and the log are saved on close; `on_exit` saves preferences and logs normal shutdown.
- **Preferences robustness**: atomic save (temp + rename, copy fallback); corrupt files are backed up to `preferences.corrupt.json` and logged; UTF-8 BOM stripped; legacy migration (`animation_level` absent: old absolute `ui_scale` resets to 1.0, boolean `animations = false` maps to Off); sanitized ranges (`ui_scale` 0.75–1.75 step 0.05, `font_scale` 0.8–1.4, intensity/speed 0.5–1.5, rows 25/50/100, window size >= 600×420); per-event sound fields `sound_tap`/`sound_success`/`sound_notify`/`sound_error` are `Option<String>` validated per event (None preserved, unknown id resets to the event default; Reset all restores defaults).
- **Diagnostics**: local rotating log `%APPDATA%\Sembery\logs\sembery.log` (rotates to `sembery.log.1` above 512 KiB, UTC timestamps). Logged events include start/ready (version, DPI scale, zoom, theme, language, motion), display-scale changes, open/save/import results, analysis failures, theme changes, update-check events, save conflicts and close/exit. A panic hook writes `crash.flag` and logs the panic; the next launch reads/removes the flag and shows an error banner pointing to Settings > About & updates. Settings > About & updates shows the recent log tail and offers Copy diagnostics (header + last 40 log lines), Open log file and Open config folder (`explorer /select`, macOS `open`, `xdg-open`).
- **Update check**: background thread runs system `curl` (`CREATE_NO_WINDOW` on Windows) against `https://api.github.com/repos/berliandro/Sembery/releases/latest` with `Accept: application/vnd.github+json`, `User-Agent: Sembery-UpdateCheck`, `--connect-timeout 5`, `--max-time 10`; parses `tag_name`/`html_url`/`published_at`; compares versions numerically (prerelease suffix ignored). States: Idle, Checking, UpToDate, Available(info), Failed(error). Auto-check at startup when `check_updates` (default true) and the last check is more than 24 h old or absent (disabled in screenshot automation); automatic failures are silent but shown in Settings; **Check now** is manual; last-checked time is saved; the top-bar **Update vX** chip opens Settings > About & updates; **Open release page** uses egui `OpenUrl`. No telemetry or account. Requires network access and system `curl`.
- **Accessibility**: egui AccessKit labels through `Response::widget_info` for custom painted buttons (`Role::Button`, enabled/disabled), icon buttons, nav items, chips, sliders (`Role::Slider` with value), the theme and sound dropdowns (`Role::ComboBox` and option buttons), and the interface zoom slider (`Role::Slider`, label "Interface zoom: N%"). The custom slider supports click/drag, Arrow keys and a focus ring; the zoom slider supports Arrow keys, exposes its value and has a focus ring on the knob; buttons/nav/dropdowns have focus rings; high contrast palette; standard egui checkboxes; minimum interactive heights preserved. F11 toggles fullscreen; Esc closes dialogs/cancels (skipped while an egui popup is open); the shortcut reference is grouped General / Model canvas in both F1 and Settings. Partial: not a certified screen-reader audit.
- **App icon and release**: `icon.rs` generates a 256×256 RGBA icon with 3× supersampling (rounded indigo→teal tile plus three-node path glyph) once at startup and passes it to `ViewportBuilder::with_icon`; no raster files; unit test checks shape/alpha. Release builds use `windows_subsystem = "windows"`; the binary implements `--version`/`-V` and `--help`/`-h`, plus the verification flag `--sound-menu-open` in v1.3.0 (help lists it). Workspace version is 1.3.0 with `apps/sembery/CHANGELOG.md` (1.3.0, 1.2.0, 1.1.0, 1.0.0); release zip includes `CHANGELOG.md` and `SOUND-CREDITS.md`. No new dependencies in v1.2.0 or v1.3.0 (bundled sounds still use only `lewton`/`ogg`).

## Status bar, tooltips and help
- Bottom status bar (30px, surface fill): project summary or Ready text on the left; saved/autosaved state, selection summary, zoom percentage in Model view, "UI N%" interface zoom readout with tooltip and `F1 shortcuts` on the right.
- Canvas tooltips are flat surface cards with an outline and up to 4 lines (name/mode/indicators/quality for nodes; from → to and coefficients for paths).
- The F1 Keyboard shortcuts window is a modal `animated_modal` with a striped two-column reference grouped **General** and **Model canvas** and a clean-room footer note.
- Toasts/banners: tonal fills (primary/success/error containers), auto-dismiss after 5 seconds for non-errors, manual dismiss button for errors. A crash banner on next launch points to Settings > About & updates.
- Dialogs: Settings (Ctrl+,), Unsaved changes, graph export dialog, File changed on disk (Overwrite disk / Reload from disk / Cancel, when save/autosave stamp check detects an external change), Keyboard shortcuts (F1). All use animated open and close.
- Localization chrome: EN/ID runtime switch in Settings > Language (default English). The dictionary has 526 entries covering shell/nav/top bar, Settings and dialogs, shortcuts, welcome, overview, data/model/report chrome, graph dialog, Results, analysis launcher/form labels, sound section title/description and the 32 sound option labels; English fallback remains for dynamic strings, result file display names and `pls_io` report section titles/notes.

## Localization coverage (v1.3.0)
- `i18n.rs` now holds 526 dictionary entries (492 in v1.2.0; v1.3.0 adds the Sounds per event section title/description and 32 sound option labels). `views.rs` and `analysis.rs` are widely wrapped (Model view/toolbar/inspector, Results, Analysis launcher/form labels/descriptions, validation errors); `main.rs` wraps settings, menus, dialogs, shortcuts, overview, data and report chrome.
- English fallback covers dynamic `format!`/error strings, result file display names and `pls_io` report section titles/notes; technical statistical notation stays standard. Settings > Language notes this fallback and that notation is not translated.

## Sound

Optional UI sounds are off by default (Settings > Sound **Enable sound notifications**), so the app is silent unless the user enables them; **Play** preview buttons work even while notifications are off. Four events are supported — Tap, Success, Notify and Error (status `Tone::Success`/`Info`/`Error` map to Success/Notify/Error; widget tap feedback maps to Tap). Each event offers **None** plus 8 bundled clips (9 choices), drawn from 32 unique, unmodified OGG Vorbis clips from Kenney **Interface Sounds** (CC0 1.0, https://kenney.nl/assets/interface-sounds), 216 KB total, stored under `crates/pls-gui/assets/sounds/<original-file-name>.ogg` (the old `tap.ogg`/`success.ogg`/`notify.ogg`/`error.ogg` names were replaced by the original pack names). `CREDITS.md` has the full 32-row table (event, bundled file, original pack file, size) plus source and licence links; attribution is not required.

| Event | Choices (None + 8 clips) | Default |
| --- | --- | --- |
| Tap | Click 1–5 (`click_001`, `click_002`, `click_003`, `click_004`, `click_005`), Tick 1–3 (`tick_001`, `tick_002`, `tick_004`) | `click_001` |
| Success | Confirm 1–4 (`confirmation_001`, `confirmation_002`, `confirmation_003`, `confirmation_004`), Glass 1–3 (`glass_001`, `glass_002`, `glass_005`), Bong (`bong_001`) | `confirmation_001` |
| Notify | Pluck 1–2 (`pluck_001`, `pluck_002`), Select 1/3/4 (`select_001`, `select_003`, `select_004`), Drop (`drop_002`), Toggle 1/4 (`toggle_001`, `toggle_004`) | `pluck_001` |
| Error | Error 1/2/4/5/6/7 (`error_001`, `error_002`, `error_004`, `error_005`, `error_006`, `error_007`), Question 1–2 (`question_002`, `question_003`) | `error_001` |

Settings > Sound shows one row per event with a custom dropdown (None + 8 clips) and a Play button; selecting a clip saves preferences immediately and previews it. Preferences store `sound_tap`/`sound_success`/`sound_notify`/`sound_error` as `Option<String>` (None silences that event), sanitized per event so an unknown id falls back to the event default. Clips are decoded once in memory to cached 16-bit mono WAV buffers with pure-Rust `lewton` and played asynchronously through Windows winmm `PlaySoundW` (no-op elsewhere, no runtime network access, no new dependencies).

## Accessibility
Minimum interactive height 34px, primary 38px. Never color alone: verdicts and states carry words. Tables keep numbers right-aligned via monospace. All sets preserve contrast roles; the high-contrast variant strengthens borders, text and shadow on any set. Custom painted controls expose AccessKit labels and roles (button, slider with value, combo box and options); sliders are keyboard-operable with Arrow keys and show a focus ring; checkboxes use standard egui widgets. Text size (80–140%, slider) and interface zoom (75–175%, slider with a detached-island drag micro-animation, relative to the Windows display scale) are user preferences; the Off motion level disables all animation and the Minimal level keeps only short fades. Validation status is never color alone: Problems chips carry error/warning words and "!" badges. Partial: not a certified screen-reader audit.

## Research references (v1.3.0)
- Microsoft Learn, "High DPI Desktop Application Development on Windows": Per-Monitor V2 is the recommended awareness mode, handled here by egui-winit/winit.
- Microsoft Learn, UX checklist "Top violations": set a minimum window size below which content is unusable (980×660 here).
- Windows 11 Settings app: permanent left sidebar of categories with a right detail pane. macOS HIG Preferences: grouped panes/toolbar. GNOME HIG dialogs: instant apply without an OK button (Settings applies instantly, auto-saves, Done closes).
- Multi-monitor window restore guidance: verify a saved position still intersects a connected monitor with a meaningful area before restoring, otherwise center the window.
- Update check guidance: background, best-effort check with an off switch, manual check, silent offline failure and no telemetry; GitHub Releases API as the data source.
- egui 0.38.0: `Context::set_zoom_factor` vs `set_pixels_per_point` (`pixels_per_point = zoom_factor * native_pixels_per_point`); `animate_bool_with_time_and_easing` automatically requests repaints; custom painting via `Mesh` (single draw call), `ui.with_visual_transform` and `set_opacity`; `ctx.request_repaint()` while animating.
- Non-blocking transition practice: decorative transitions should not block input or hide the new UI; the v1.3.0 triangle-flip overlay is paint-only on a non-interactive layer, the new theme renders immediately and only a narrow active wavefront is drawn.
- Locally verified sources: egui 0.38.0 `context.rs`/`viewport.rs`/`modal.rs`/widgets, egui-winit 0.38 viewport-builder units, winit 0.30.13 `dpi.rs` Per-Monitor V2, lewton 0.10.2 API (bundled clips; 32 clips in v1.3.0).

## Verification (v1.3.0)
Run the app at 1440x900 and 1200x760, capture Overview, Model, Results and Analysis views with the built-in screenshot flag, check spacing, contrast, truncation and states, and run the Impeccable detector on changed UI files (final pass returned `[]`). Check DPI/zoom at native 100% and 150% (2160x1380 physical = 1440x920 logical points), all eight Settings categories, the interface zoom slider at rest and its detached-island drag/pin/settle behaviour across motion levels (Off re-glues immediately; no screenshot of the transient animation), the five motion levels and the `--flip-preview <theme>:<progress>` transition preview (screenshots use `classic:0.40` with `--theme aurora`), the per-event sound rows and the open sound dropdown.

Tests: `pls-gui` 22 unit tests (canvas 2, validation 2, sounds 2, motion 4, prefs 4, diagnostics 2, update 2, icon 1, main window-geometry 1, widgets zoom 2), `pls-core` 62, `pls-io` 15, `pls-cli` reference 1; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` exit 0. Sound assets: 32 OGG clips (CC0 1.0, 216 KB) under `apps/sembery/crates/pls-gui/assets/sounds/` with the 32-row `CREDITS.md`. Localization dictionary: 526 entries.

Screenshot set under `apps/sembery/screenshots/` (v1.3.0 final pass, 33 files): all 32 existing names refreshed — analysis, analysis_cbsem, analysis_higher_order, data, graph_export, lang_id, model, overview, overview_dark, preferences, problems, report, results, settings_about, settings_editor, settings_keyboard, settings_language, settings_motion, settings_sound, settings_sound_id, settings_workspace, shortcuts, theme_ash_grey, theme_aurora, theme_colorblind_dark, theme_flip, theme_matte_carbon, theme_meteorite, theme_nightfall, theme_picker, theme_sage, welcome — plus new `settings_sound_menu.png` (open first sound dropdown showing None + 8 options). `theme_flip.png` shows the redesigned non-blocking small-triangle wave band; `settings_sound.png` shows the per-event rows; `preferences.png` shows the interface zoom slider at rest (the detached-island drag is transient and has no screenshot). Captured via CLI flags including `--theme`, `--lang`, `--settings`, `--theme-menu-open`, `--sound-menu-open`, `--flip-preview` and `--screenshot`.
