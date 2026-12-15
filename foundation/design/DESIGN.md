# Sembery: Design System (Material 3 Minimalist)

## Direction
Calm, editorial analytics workspace in the Material 3 / Material You idiom. A pale neutral canvas, white tonal surfaces, one confident indigo primary, a quiet teal secondary, pill-shaped tonal controls and 8px spacing rhythm. Classic is the base light set; seven further curated sets share the same roles and layout (see Theme sets). The model canvas is the focal artifact; chrome recedes. No decorative gradients, no glass, no emoji icons. Matte carbon and Meteorite add a procedural matte grain (no image assets, see below).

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

Eight curated sets; top-bar theme icon cycles them (tooltip shows current), Preferences lists them as chips. Legacy CLI `light`/`dark` map to Classic/Nightfall.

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

Matte grain: `widgets.rs::paint_matte_texture` paints deterministic light/dark micro-dots seeded from grid coordinates (no image assets or new dependencies). Under grain themes the root background/panels are transparent so the texture shows through; the canvas can also paint grain. High contrast is a variant on any set (`Palette::high_contrast`): stronger borders, text and shadow.

Contrast: body and secondary text meet 4.5:1 on their surfaces; primary button text is white on #4A4BD8; selected nav uses primary_container with on_primary_container text.

## Typography
System proportional sans (egui default family), monospace only for numeric tables and values.
- Display/Page title: 26px, strong, on_surface.
- Section title: 17px, strong.
- Body: 14px; secondary 13px.
- Labels/overline: 11.5px, tracked uppercase-ish only for table headers, never as a heading eyebrow.
- Numeric table cells: 13px monospace, tabular alignment.
Scale and weight carry hierarchy, not color alone. Preferences Font scale (0.8-1.4, applied in text styles) and Interface scale (0.75-1.5, `ctx.set_pixels_per_point`) adjust size without changing layout roles.

## Spacing and shape
- 4px base; component gaps 10–12px, card padding 18–20px, section gaps 22–26px; more space above headings than below.
- Corner radii: cards 18px, controls/buttons 12px, chips 10px, nav pills 14px, search/inputs 12px.
- Elevation: cards use a 1px outline plus one soft shadow (offset [0,2], blur 8, 6–8% black). No hard/offset costume shadows, no nested cards.
- Buttons: filled primary for the one main action per view; tonal (primary container) for secondary; outlined/ghost for tertiary.

## Components
- Navigation rail (236px): brand mark, four destinations (Overview, Data, Model, Results) with drawn 18px line icons, current item shown as a tonal pill, project card at the bottom. Report lives as a destination in the top action area/overview and results export.
- Top bar: view title + project name, theme icon (cycles sets), Preferences sliders icon (or Ctrl+,), Open, Save, primary Run PLS action.
- Cards for content groups; tables with quiet alternating rows, strong header text, horizontal scroll when needed.
- Analysis launcher: a card with analysis selector, dynamic parameter controls and a single Run action; results appear in a saved-results tab.
- Model canvas: constructs as rounded cards (surface, primary outline when selected, small R² badge when available), indicators as tiny pills underneath, paths as 2px arrows with coefficient pills. Add-path mode is a tonal banner; selection is always visible and mirrored in the inspector. Live validation draws red/amber borders, "!" badges and red error paths, with a Problems strip of clickable error/warning chips; hover tooltips mention problems. Free placement by default, with optional Snap (30px grid on drag), dot-grid toggle, align selected, box/group drag, auto layout, zoom/pan, hide indicators and 10px arrow-key nudge.
- Graph export dialog: Model toolbar **Export graph** opens Copy PNG to clipboard, Save PNG..., Save SVG..., **Override background** (plain white, no dot grid), **Hide indicators in export**. PNG is the cropped current canvas view (screenshot), not a re-rendered scene.
- Empty, loading, error states: plain text with a concrete next step; errors in an error_container banner.

## Status bar, tooltips and help
- Bottom status bar (30px, surface fill): project summary or Ready text on the left; saved/autosaved state, selection summary, zoom percentage in Model view and `F1 shortcuts` on the right.
- Canvas tooltips are flat surface cards with an outline and up to 4 lines (name/mode/indicators/quality for nodes; from → to and coefficients for paths).
- The F1 Keyboard shortcuts window is a centered egui window with a striped two-column grid and a clean-room footer note.
- Toasts/banners: tonal fills (primary/success/error containers), auto-dismiss after 5 seconds for non-errors, manual dismiss button for errors.
- Dialogs: Preferences (Ctrl+,, Escape closes), graph export dialog (above), File changed on disk (Overwrite disk / Reload from disk / Cancel, when save/autosave stamp check detects an external change), Keyboard shortcuts (F1).
- Localization chrome: EN/ID runtime switch in Preferences (default English). Dictionary covers shell/nav/top bar, welcome, overview, data/model/report chrome, preferences, graph dialog and shortcuts titles; long analysis help/descriptions and some status/error strings fall back to English.

## Motion and interaction
Deliberate, minimal: hover and focus use 1.5px primary outline; hover tweens and pressed offset use egui `animate_bool`, and view changes fade 160ms ease-out cubic. Style animation_time respects the Preferences Animations toggle (0 disables); feel is kept short (80-220ms ease-out), with no heavy assets. Dragging constructs moves them freely (optional 30px snap) and persists in the project file. Focus is visible on every control via egui's keyboard focus stroke.

## Sound

Optional UI sounds are off by default (Preferences **Sound notifications**), so the app is silent unless the user enables them. When on, four short bundled clips from Kenney **Interface Sounds** (CC0 1.0, https://kenney.nl/assets/interface-sounds) give subtle feedback: `tap.ogg` (`click_001.ogg`) on button/chip/nav clicks, `success.ogg` (`confirmation_001.ogg`) for success status, `notify.ogg` (`pluck_001.ogg`) for info status, and `error.ogg` (`error_001.ogg`) for errors. Clips are 0.1–0.3 s, 16-bit mono OGG (4–9 KB each, ~27 KB total) bundled in `crates/pls-gui/assets/sounds/` with `CREDITS.md`; they are decoded once in memory to WAV and played asynchronously through Windows winmm (no-op elsewhere, no runtime network access).

## Accessibility
Minimum interactive height 34px, primary 38px. Never color alone: verdicts and states carry words. Tables keep numbers right-aligned via monospace. All sets preserve contrast roles; the high-contrast variant strengthens borders, text and shadow on any set. UI scale (0.75-1.5) and font scale (0.8-1.4) are user preferences. Validation status is never color alone: Problems chips carry error/warning words and "!" badges.

## Verification
Run the app at 1440x900 and 1200x760, capture Overview, Model, Results and Analysis views with the built-in screenshot flag, check spacing, contrast, truncation and states, and run the Impeccable detector on changed UI files. v1.1.0 shots added by the final pass: theme_matte_carbon, theme_nightfall, theme_colorblind_dark, theme_aurora, lang_id, preferences and problems (Problems strip), via CLI `--theme`/`--lang` flags.
