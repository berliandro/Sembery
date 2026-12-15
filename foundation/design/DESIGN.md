# Sembery: Design System (Material 3 Minimalist)

## Direction
Calm, editorial analytics workspace in the Material 3 / Material You idiom. A pale neutral canvas, white tonal surfaces, one confident indigo primary, a quiet teal secondary, pill-shaped tonal controls and 8px spacing rhythm. The model canvas is the focal artifact; chrome recedes. No decorative gradients, no glass, no emoji icons.

## Color roles (light theme)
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

Contrast: body and secondary text meet 4.5:1 on their surfaces; primary button text is white on #4A4BD8; selected nav uses primary_container with on_primary_container text.

## Typography
System proportional sans (egui default family), monospace only for numeric tables and values.
- Display/Page title: 26px, strong, on_surface.
- Section title: 17px, strong.
- Body: 14px; secondary 13px.
- Labels/overline: 11.5px, tracked uppercase-ish only for table headers, never as a heading eyebrow.
- Numeric table cells: 13px monospace, tabular alignment.
Scale and weight carry hierarchy, not color alone.

## Spacing and shape
- 4px base; component gaps 10–12px, card padding 18–20px, section gaps 22–26px; more space above headings than below.
- Corner radii: cards 18px, controls/buttons 12px, chips 10px, nav pills 14px, search/inputs 12px.
- Elevation: cards use a 1px outline plus one soft shadow (offset [0,2], blur 8, 6–8% black). No hard/offset costume shadows, no nested cards.
- Buttons: filled primary for the one main action per view; tonal (primary container) for secondary; outlined/ghost for tertiary.

## Components
- Navigation rail (236px): brand mark, four destinations (Overview, Data, Model, Results) with drawn 18px line icons, current item shown as a tonal pill, project card at the bottom. Report lives as a destination in the top action area/overview and results export.
- Top bar: view title + project name, theme toggle, Open, Save, primary Run PLS action.
- Cards for content groups; tables with quiet alternating rows, strong header text, horizontal scroll when needed.
- Analysis launcher: a card with analysis selector, dynamic parameter controls and a single Run action; results appear in a saved-results tab.
- Model canvas: constructs as rounded cards (surface, primary outline when selected, small R² badge when available), indicators as tiny pills underneath, paths as 2px arrows with coefficient pills. Add-path mode is a tonal banner; selection is always visible and mirrored in the inspector.
- Empty, loading, error states: plain text with a concrete next step; errors in an error_container banner.

## Motion and interaction
Deliberate, minimal: hover and focus use 1.5px primary outline, pressed states deepen tone; no scattered entrance animations. Dragging constructs moves them freely and persists in the project file. Focus is visible on every control via egui's keyboard focus stroke.

## Accessibility
Minimum interactive height 34px, primary 38px. Never color alone: verdicts and states carry words. Tables keep numbers right-aligned via monospace. Dark theme preserves contrast.

## Verification
Run the app at 1440x900 and 1200x760, capture Overview, Model, Results and Analysis views with the built-in screenshot flag, check spacing, contrast, truncation and states, and run the Impeccable detector on changed UI files.
