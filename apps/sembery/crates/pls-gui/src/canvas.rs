//! Interactive model canvas: constructs, indicator pills and path arrows.
//!
//! Interactions follow diagram/design-editor conventions (Figma/Blender-like):
//! wheel zoom, drag on empty canvas / middle-drag / Space+drag panning,
//! Shift+drag (Ctrl+Shift+drag additive) box selection, drag constructs (group
//! drag when part of a selection), Alt+drag duplicate, Shift/Ctrl+click
//! multi-select, Ctrl+Shift+click connected component, click-to-connect paths,
//! double-click rename/add, hover tooltips and selection-aware context menus.

use std::collections::BTreeMap;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, PointerButton, Pos2, Rect, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2,
};
use pls_core::algorithm::PlsResult;
use pls_core::model::{ConstructSpec, Mode, PathSpec};

use crate::theme::Palette;
use crate::widgets::mix;

pub const LOGICAL_WIDTH: f32 = 900.0;
pub const LOGICAL_HEIGHT: f32 = 520.0;
const NODE_WIDTH: f32 = 166.0;
const NODE_HEIGHT: f32 = 64.0;

/// View transform of the model canvas (pan in screen pixels, zoom factor).
#[derive(Clone, Copy, Debug)]
pub struct CanvasView {
    pub pan: Vec2,
    pub zoom: f32,
    /// Last painted canvas rectangle in screen points (used for PNG capture).
    pub last_rect: Option<Rect>,
}

impl Default for CanvasView {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 1.0,
            last_rect: None,
        }
    }
}

impl CanvasView {
    pub fn fit(&mut self) {
        *self = Self::default();
    }

    pub fn zoom_by(&mut self, factor: f32) {
        self.zoom = (self.zoom * factor).clamp(0.45, 2.6);
    }

    fn zoom_at(&mut self, pointer: Pos2, canvas_rect: Rect, base_scale: f32, factor: f32) {
        let old_scale = base_scale * self.zoom;
        let new_zoom = (self.zoom * factor).clamp(0.45, 2.6);
        let new_scale = base_scale * new_zoom;
        let center = canvas_rect.center();
        let logical_center = Vec2::new(LOGICAL_WIDTH * 0.5, LOGICAL_HEIGHT * 0.5);
        let old_origin = center - logical_center * old_scale + self.pan;
        let world = (pointer - old_origin) / old_scale;
        let base_origin = center - logical_center * new_scale;
        self.zoom = new_zoom;
        self.pan = pointer - base_origin - world * new_scale;
    }
}

#[derive(Clone, Debug)]
pub enum CanvasAction {
    ClearSelection,
    SelectConstruct(String, bool),
    SelectConnected(String),
    SelectPath(usize),
    SelectAll,
    Move(String, [f32; 2]),
    ConnectPick(String),
    BeginConnect(String),
    CancelConnect,
    BeginDrag,
    BoxSelect { names: Vec<String>, additive: bool },
    RenameRequest(String),
    ToggleMode(String),
    DeleteConstruct(String),
    DeleteSelection,
    DeletePath(usize),
    SwapPath(usize),
    CopyConstruct(String),
    CopySelection,
    DuplicateConstructs { names: Vec<String>, delta: [f32; 2] },
    AutoLayout,
    FitView,
    AddConstructAt([f32; 2]),
    PasteAt([f32; 2]),
}

#[derive(Clone)]
struct AltDragState {
    names: Vec<String>,
    start_pointer: Pos2,
    delta_logical: [f32; 2],
}

#[derive(Clone)]
struct BoxSelectState {
    start: Pos2,
    additive: bool,
}

#[derive(Clone, Copy, Default)]
struct PanGestureState {
    space: bool,
    middle: bool,
}

#[derive(Clone, Copy)]
struct CanvasMenuContext {
    path: Option<usize>,
    logical: [f32; 2],
}

/// Default layered layout: exogenous constructs on the left, successors to
/// the right, stacked vertically and centred.
pub fn default_layout(
    constructs: &[ConstructSpec],
    paths: &[PathSpec],
) -> BTreeMap<String, [f32; 2]> {
    let k = constructs.len();
    let mut depth = vec![0usize; k];
    for _ in 0..k {
        let mut changed = false;
        for path in paths {
            let from = constructs.iter().position(|c| c.name == path.from);
            let to = constructs.iter().position(|c| c.name == path.to);
            if let (Some(from), Some(to)) = (from, to) {
                if depth[to] < depth[from] + 1 && depth[from] + 1 < k {
                    depth[to] = depth[from] + 1;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut layers: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (index, d) in depth.iter().enumerate() {
        layers.entry(*d).or_default().push(index);
    }
    let max_depth = layers.keys().copied().max().unwrap_or(0);
    let mut out = BTreeMap::new();
    for (d, members) in layers {
        let x = if max_depth == 0 {
            LOGICAL_WIDTH / 2.0
        } else {
            150.0 + (d as f32) * (600.0 / max_depth as f32)
        };
        let count = members.len();
        let spacing = if count > 4 { 112.0 } else { 150.0 };
        for (slot, &index) in members.iter().enumerate() {
            let y = LOGICAL_HEIGHT / 2.0 + (slot as f32 - (count as f32 - 1.0) / 2.0) * spacing;
            out.insert(constructs[index].name.clone(), [x, y]);
        }
    }
    out
}

fn edge_point(center: Pos2, half: Vec2, toward: Pos2) -> Pos2 {
    let dir = toward - center;
    if dir.length_sq() < 1e-6 {
        return center;
    }
    let tx = if dir.x.abs() > 1e-6 {
        half.x / dir.x.abs()
    } else {
        f32::INFINITY
    };
    let ty = if dir.y.abs() > 1e-6 {
        half.y / dir.y.abs()
    } else {
        f32::INFINITY
    };
    center + dir * tx.min(ty)
}

fn distance_to_segment(point: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let length_sq = ab.length_sq();
    if length_sq < 1e-6 {
        return (point - a).length();
    }
    let t = ((point - a).dot(ab) / length_sq).clamp(0.0, 1.0);
    (point - (a + ab * t)).length()
}

fn draw_tooltip(
    painter: &egui::Painter,
    canvas_rect: Rect,
    pointer: Pos2,
    p: &Palette,
    lines: &[String],
) {
    if lines.is_empty() {
        return;
    }
    let font = FontId::proportional(12.0);
    let width = lines
        .iter()
        .map(|line| {
            painter
                .layout_no_wrap(line.clone(), font.clone(), p.on_surface)
                .size()
                .x
        })
        .fold(0.0, f32::max)
        + 24.0;
    let size = Vec2::new(width.min(520.0), lines.len() as f32 * 16.0 + 16.0);
    let mut top_left = pointer + Vec2::new(16.0, 16.0);
    if top_left.x + size.x > canvas_rect.right() - 8.0 {
        top_left.x = pointer.x - size.x - 12.0;
    }
    if top_left.y + size.y > canvas_rect.bottom() - 8.0 {
        top_left.y = pointer.y - size.y - 12.0;
    }
    top_left.x = top_left.x.max(canvas_rect.left() + 8.0);
    top_left.y = top_left.y.max(canvas_rect.top() + 8.0);
    let rect = Rect::from_min_size(top_left, size);
    painter.rect_filled(rect, CornerRadius::same(10), p.surface);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, p.outline_variant),
        StrokeKind::Inside,
    );
    for (index, line) in lines.iter().enumerate() {
        painter.text(
            Pos2::new(rect.left() + 12.0, rect.top() + 14.0 + index as f32 * 16.0),
            Align2::LEFT_CENTER,
            line,
            font.clone(),
            if index == 0 {
                p.on_surface
            } else {
                p.on_surface_variant
            },
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    p: &Palette,
    constructs: &[ConstructSpec],
    paths: &[PathSpec],
    layout: &mut BTreeMap<String, [f32; 2]>,
    result: Option<&PlsResult>,
    selected_construct: Option<&str>,
    selected_set: &[String],
    selected_path: Option<usize>,
    connect_from: Option<&str>,
    add_path_mode: bool,
    view: &mut CanvasView,
    show_indicators: bool,
    error_constructs: &[String],
    warning_constructs: &[String],
    error_paths: &[usize],
    bg_override: Option<Color32>,
    show_grid: bool,
    snap_to_grid: bool,
    can_paste: bool,
) -> Vec<CanvasAction> {
    let mut actions: Vec<CanvasAction> = Vec::new();
    let desired = Vec2::new(ui.available_width(), ui.available_height().max(360.0));
    let (response, painter) = ui.allocate_painter(desired, Sense::click_and_drag());
    let canvas_rect = response.rect;
    view.last_rect = Some(canvas_rect);
    let pointer = ui.ctx().pointer_hover_pos();

    let canvas_bg = bg_override.unwrap_or(p.surface);
    painter.rect_filled(canvas_rect, CornerRadius::same(18), canvas_bg);
    if bg_override.is_none() && p.texture {
        crate::widgets::paint_matte_texture(&painter, canvas_rect, p, 0.55);
    }
    painter.rect_stroke(
        canvas_rect,
        CornerRadius::same(18),
        Stroke::new(1.0, p.outline_variant),
        StrokeKind::Inside,
    );

    // Subtle dot grid for canvas texture.
    if show_grid && bg_override.is_none() {
        let dot_color = mix(p.outline_variant, canvas_bg, 0.35);
        let step = 30.0;
        let mut gx = canvas_rect.left() + step;
        while gx < canvas_rect.right() - 4.0 {
            let mut gy = canvas_rect.top() + step;
            while gy < canvas_rect.bottom() - 4.0 {
                painter.circle_filled(Pos2::new(gx, gy), 1.0, dot_color);
                gy += step;
            }
            gx += step;
        }
    }

    let base_scale = (canvas_rect.width() / LOGICAL_WIDTH)
        .min(canvas_rect.height() / LOGICAL_HEIGHT)
        .clamp(0.5, 1.15);
    let (
        space_down,
        shift_down,
        ctrl_down,
        alt_down,
        primary_down,
        middle_down,
        primary_pressed,
        middle_pressed,
        pointer_delta,
    ) = ui.input(|input| {
        let modifiers = input.modifiers;
        (
            input.key_down(egui::Key::Space),
            modifiers.shift,
            modifiers.ctrl || modifiers.command,
            modifiers.alt,
            input.pointer.primary_down(),
            input.pointer.middle_down(),
            input.pointer.primary_pressed(),
            input.pointer.button_pressed(PointerButton::Middle),
            input.pointer.delta(),
        )
    });
    let hovered = pointer.is_some_and(|pos| canvas_rect.contains(pos));
    let alt_drag_id = ui.make_persistent_id("canvas_alt_drag");
    let box_select_id = ui.make_persistent_id("canvas_box_start");
    let pan_gesture_id = ui.make_persistent_id("canvas_pan_gesture");
    let menu_context_id = ui.make_persistent_id("canvas_menu_context");
    let mut pan_gesture: PanGestureState = ui
        .memory(|memory| memory.data.get_temp(pan_gesture_id))
        .unwrap_or_default();
    let mut alt_drag_state: Option<AltDragState> =
        ui.memory(|memory| memory.data.get_temp(alt_drag_id));

    // Wheel zoom around the pointer.
    if hovered && !add_path_mode {
        if let Some(pointer) = pointer {
            let scroll = ui.input(|input| input.smooth_scroll_delta.y);
            if scroll.abs() > 0.05 {
                view.zoom_at(pointer, canvas_rect, base_scale, (scroll * 0.0018).exp());
            }
        }
    }

    // Panning: drag on empty canvas (primary), middle-drag anywhere, or
    // Space + primary-drag anywhere. Space/middle panning is tracked as an
    // explicit gesture so it also works when the press lands on a construct
    // (the node owns egui's drag for that frame). Shift + drag on empty canvas
    // is box select (Ctrl+Shift adds to the selection) instead of panning.
    let popup_open = egui::Popup::is_any_open(ui.ctx());
    if primary_pressed && space_down && hovered && !popup_open {
        pan_gesture.space = true;
    }
    if !primary_down || !space_down {
        pan_gesture.space = false;
    }
    if middle_pressed && hovered && !popup_open {
        pan_gesture.middle = true;
    }
    if !middle_down {
        pan_gesture.middle = false;
    }
    ui.memory_mut(|memory| memory.data.insert_temp(pan_gesture_id, pan_gesture));
    let manual_panning = pan_gesture.space || pan_gesture.middle;
    let box_drag_gesture = shift_down && !space_down;
    let background_pan = !manual_panning
        && response.dragged_by(PointerButton::Primary)
        && !space_down
        && !box_drag_gesture
        && alt_drag_state.is_none();
    let panning = manual_panning || background_pan;
    if manual_panning {
        view.pan += pointer_delta;
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if background_pan {
        view.pan += response.drag_delta();
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }

    let scale = base_scale * view.zoom;
    let logical_center = Vec2::new(LOGICAL_WIDTH * 0.5, LOGICAL_HEIGHT * 0.5);
    let origin = canvas_rect.center() - logical_center * scale + view.pan;
    let to_screen = |pos: [f32; 2]| -> Pos2 { origin + Vec2::new(pos[0] * scale, pos[1] * scale) };
    let to_logical = |pos: Pos2| -> [f32; 2] {
        let relative = (pos - origin) / scale;
        [
            relative.x.clamp(85.0, LOGICAL_WIDTH - 85.0),
            relative.y.clamp(55.0, LOGICAL_HEIGHT - 55.0),
        ]
    };
    let screen_half = Vec2::new(NODE_WIDTH * 0.5 * scale, NODE_HEIGHT * 0.5 * scale);
    let font_scale = scale.clamp(0.78, 1.18);

    // Background interactions that also work on an empty canvas.
    let bg_pointer = response.interact_pointer_pos().or(pointer);
    let bg_logical = bg_pointer
        .map(to_logical)
        .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
    if constructs.is_empty() {
        painter.text(
            canvas_rect.center() - Vec2::new(0.0, 12.0),
            Align2::CENTER_CENTER,
            "No constructs yet",
            FontId::proportional(17.0),
            p.on_surface,
        );
        painter.text(
            canvas_rect.center() + Vec2::new(0.0, 14.0),
            Align2::CENTER_CENTER,
            "Drag to pan · double-click empty space to add a construct, or use New construct.",
            FontId::proportional(13.0),
            p.on_surface_variant,
        );
        if response.double_clicked() && !panning && !shift_down && !ctrl_down && !alt_down {
            actions.push(CanvasAction::AddConstructAt(bg_logical));
        }
        if response.clicked() && !panning && !shift_down && !ctrl_down && !alt_down && add_path_mode
        {
            actions.push(CanvasAction::CancelConnect);
        }
        let mut empty_menu: Option<CanvasAction> = None;
        response.context_menu(|ui| {
            ui.set_min_width(200.0);
            ui.label(egui::RichText::new("Canvas").strong());
            ui.separator();
            if ui.button("Add construct here (double-click)").clicked() {
                empty_menu = Some(CanvasAction::AddConstructAt(bg_logical));
                ui.close();
            }
            if can_paste && ui.button("Paste (Ctrl+V)").clicked() {
                empty_menu = Some(CanvasAction::PasteAt(bg_logical));
                ui.close();
            }
            if ui.button("Fit view (F)").clicked() {
                empty_menu = Some(CanvasAction::FitView);
                ui.close();
            }
        });
        if let Some(action) = empty_menu {
            actions.push(action);
        }
        return actions;
    }

    // Ensure every construct has a position.
    let defaults = default_layout(constructs, paths);
    for construct in constructs {
        if !layout.contains_key(&construct.name) {
            let position = defaults
                .get(&construct.name)
                .copied()
                .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
            layout.insert(construct.name.clone(), position);
        }
    }

    let centers: Vec<Pos2> = constructs
        .iter()
        .map(|construct| {
            let position = layout
                .get(&construct.name)
                .copied()
                .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
            to_screen(position)
        })
        .collect();
    let index_of = |name: &str| constructs.iter().position(|c| c.name == name);

    let mut hovered_node: Option<usize> = None;
    if let Some(pointer) = pointer {
        for (index, center) in centers.iter().enumerate() {
            let rect = Rect::from_center_size(*center, screen_half * 2.0);
            if rect.contains(pointer) {
                hovered_node = Some(index);
            }
        }
    }

    // Hover detection for paths.
    let mut hovered_path: Option<usize> = None;
    let mut hovered_path_distance = f32::INFINITY;
    if let Some(pointer) = pointer {
        for (path_index, path) in paths.iter().enumerate() {
            let (Some(from), Some(to)) = (index_of(&path.from), index_of(&path.to)) else {
                continue;
            };
            let start = edge_point(centers[from], screen_half, centers[to]);
            let end = edge_point(centers[to], screen_half, centers[from]);
            let distance = distance_to_segment(pointer, start, end);
            if distance < 10.0 && distance < hovered_path_distance {
                hovered_path_distance = distance;
                hovered_path = Some(path_index);
            }
        }
    }
    if space_down && hovered && !panning && alt_drag_state.is_none() {
        ui.ctx().set_cursor_icon(CursorIcon::Grab);
    } else if hovered_path.is_some() && !add_path_mode && !panning && alt_drag_state.is_none() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    } else if hovered && hovered_node.is_none() && !panning && alt_drag_state.is_none() {
        ui.ctx().set_cursor_icon(if add_path_mode || shift_down {
            CursorIcon::Crosshair
        } else {
            CursorIcon::Grab
        });
    }

    // Right-click on a path selects it before the path context menu opens.
    // Capture the menu target (path index / canvas point) once, at the click,
    // so moving the pointer onto the menu cannot retarget path or placement
    // actions.
    if response.secondary_clicked() && !alt_drag_state.is_some() {
        let context_path = if hovered_node.is_none() {
            hovered_path
        } else {
            None
        };
        ui.memory_mut(|memory| {
            memory.data.insert_temp(
                menu_context_id,
                CanvasMenuContext {
                    path: context_path,
                    logical: bg_logical,
                },
            )
        });
        if let Some(path_index) = context_path {
            actions.push(CanvasAction::SelectPath(path_index));
        }
    }

    // Context menu: path-specific items when the right-click hit a connection,
    // otherwise canvas actions. Node menus are owned by each node's own response.
    let mut bg_menu_action: Option<CanvasAction> = None;
    {
        response.context_menu(|ui| {
            let menu_context: Option<CanvasMenuContext> =
                ui.memory(|memory| memory.data.get_temp::<CanvasMenuContext>(menu_context_id));
            let menu_path = menu_context.and_then(|context| context.path);
            let menu_logical = menu_context
                .map(|context| context.logical)
                .unwrap_or(bg_logical);
            ui.set_min_width(220.0);
            if let Some(path_index) = menu_path {
                if let Some(path) = paths.get(path_index) {
                    ui.label(egui::RichText::new(format!("{}→{}", path.from, path.to)).strong());
                    ui.separator();
                    if ui.button("Reverse direction").clicked() {
                        bg_menu_action = Some(CanvasAction::SwapPath(path_index));
                        ui.close();
                    }
                    if ui.button("Delete path").clicked() {
                        bg_menu_action = Some(CanvasAction::DeletePath(path_index));
                        ui.close();
                    }
                    ui.separator();
                }
            }
            ui.label(egui::RichText::new("Canvas").strong());
            ui.separator();
            if ui.button("Add construct here (double-click)").clicked() {
                bg_menu_action = Some(CanvasAction::AddConstructAt(menu_logical));
                ui.close();
            }
            if can_paste && ui.button("Paste (Ctrl+V)").clicked() {
                bg_menu_action = Some(CanvasAction::PasteAt(menu_logical));
                ui.close();
            }
            if ui.button("Select all (Ctrl+A)").clicked() {
                bg_menu_action = Some(CanvasAction::SelectAll);
                ui.close();
            }
            ui.separator();
            if ui.button("Auto layout").clicked() {
                bg_menu_action = Some(CanvasAction::AutoLayout);
                ui.close();
            }
            if ui.button("Fit view (F)").clicked() {
                bg_menu_action = Some(CanvasAction::FitView);
                ui.close();
            }
        });
    }
    if let Some(action) = bg_menu_action {
        actions.push(action);
    }

    // Double-click empty canvas adds a construct at that point; clicking empty
    // clears the selection (Shift/Ctrl-click keeps it); clicking empty while
    // connecting cancels connect mode.
    let mut background_handled = false;
    if response.double_clicked() && !panning && !shift_down && !ctrl_down && !alt_down {
        if let Some(pointer) = response.interact_pointer_pos() {
            if hovered_path.is_none() && hovered_node.is_none() {
                actions.push(CanvasAction::AddConstructAt(to_logical(pointer)));
                background_handled = true;
            }
        }
    }
    if !background_handled && response.clicked() && !panning && !space_down {
        if let Some(pointer) = response.interact_pointer_pos() {
            let mut nearest: Option<(usize, f32)> = None;
            for (path_index, path) in paths.iter().enumerate() {
                let (Some(from), Some(to)) = (index_of(&path.from), index_of(&path.to)) else {
                    continue;
                };
                let start = edge_point(centers[from], screen_half, centers[to]);
                let end = edge_point(centers[to], screen_half, centers[from]);
                let distance = distance_to_segment(pointer, start, end);
                if distance < 12.0 && nearest.is_none_or(|(_, best)| distance < best) {
                    nearest = Some((path_index, distance));
                }
            }
            match nearest {
                Some((path_index, _)) => actions.push(CanvasAction::SelectPath(path_index)),
                None if add_path_mode && !shift_down && !ctrl_down && !alt_down => {
                    actions.push(CanvasAction::CancelConnect);
                }
                None if !shift_down && !ctrl_down && !alt_down => {
                    actions.push(CanvasAction::ClearSelection);
                }
                None => {}
            }
        }
    }

    // Rubber-band box selection: Shift + primary-drag on free canvas replaces
    // the selection; Ctrl+Shift + primary-drag adds to the current selection.
    if response.drag_started_by(PointerButton::Primary)
        && shift_down
        && !space_down
        && !panning
        && hovered_node.is_none()
    {
        if let Some(start) = response.interact_pointer_pos().or(pointer) {
            ui.memory_mut(|memory| {
                memory.data.insert_temp(
                    box_select_id,
                    BoxSelectState {
                        start,
                        additive: ctrl_down,
                    },
                )
            });
        }
    }
    let box_select: Option<BoxSelectState> =
        ui.memory(|memory| memory.data.get_temp(box_select_id));
    if let Some(active_box) = box_select {
        let primary_down = ui.input(|input| input.pointer.primary_down());
        if primary_down {
            if let Some(pointer) = response.interact_pointer_pos().or(pointer) {
                let rect = Rect::from_two_pos(active_box.start, pointer);
                painter.rect_filled(
                    rect,
                    CornerRadius::same(2),
                    egui::Color32::from_rgba_unmultiplied(
                        p.primary.r(),
                        p.primary.g(),
                        p.primary.b(),
                        26,
                    ),
                );
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(2),
                    Stroke::new(1.0, p.primary),
                    StrokeKind::Inside,
                );
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            }
        } else {
            let end = response
                .interact_pointer_pos()
                .or(pointer)
                .unwrap_or(active_box.start);
            let rect = Rect::from_two_pos(active_box.start, end);
            let names: Vec<String> = constructs
                .iter()
                .enumerate()
                .filter(|(index, _)| rect.contains(centers[*index]))
                .map(|(_, construct)| construct.name.clone())
                .collect();
            actions.push(CanvasAction::BoxSelect {
                names,
                additive: active_box.additive,
            });
            ui.memory_mut(|memory| memory.data.remove::<BoxSelectState>(box_select_id));
        }
    } else if response.drag_stopped_by(PointerButton::Primary) {
        ui.memory_mut(|memory| memory.data.remove::<BoxSelectState>(box_select_id));
    }

    // Node interactions (registered on top of the background).
    let mut drag_updates: Vec<(String, [f32; 2])> = Vec::new();
    for (index, construct) in constructs.iter().enumerate() {
        let rect = Rect::from_center_size(centers[index], screen_half * 2.0);
        let node_id = ui.make_persistent_id(("canvas_node", &construct.name));
        let node_response = ui.interact(rect, node_id, Sense::click_and_drag());
        let node_selected = selected_construct == Some(construct.name.as_str())
            || selected_set.iter().any(|name| name == &construct.name);
        let multi_selected = selected_set.len() > 1 && node_selected;
        let selection_names: Vec<String> = if multi_selected {
            selected_set.to_vec()
        } else {
            vec![construct.name.clone()]
        };

        // Right-click selects an unselected target (Shift+Right-click adds it
        // to the current selection) while preserving a multi-selection.
        if node_response.secondary_clicked() && alt_drag_state.is_none() {
            if shift_down {
                if !node_selected {
                    actions.push(CanvasAction::SelectConstruct(construct.name.clone(), true));
                }
            } else if !node_selected {
                actions.push(CanvasAction::SelectConstruct(construct.name.clone(), false));
            }
        }

        // Selection-aware context menu for a construct.
        let mut node_menu_action: Option<CanvasAction> = None;
        node_response.context_menu(|ui| {
            ui.set_min_width(230.0);
            ui.label(egui::RichText::new(&construct.name).strong());
            ui.separator();
            if ui.button("Rename (F2 / double-click)").clicked() {
                node_menu_action = Some(CanvasAction::RenameRequest(construct.name.clone()));
                ui.close();
            }
            if multi_selected {
                if ui
                    .button(format!(
                        "Copy selection ({}) (Ctrl+C)",
                        selection_names.len()
                    ))
                    .clicked()
                {
                    node_menu_action = Some(CanvasAction::CopySelection);
                    ui.close();
                }
            } else if ui.button("Copy (Ctrl+C)").clicked() {
                node_menu_action = Some(CanvasAction::CopyConstruct(construct.name.clone()));
                ui.close();
            }
            if !add_path_mode && ui.button("Connect from here").clicked() {
                node_menu_action = Some(CanvasAction::BeginConnect(construct.name.clone()));
                ui.close();
            }
            if ui.button("Select connected (Ctrl+Shift+click)").clicked() {
                node_menu_action = Some(CanvasAction::SelectConnected(construct.name.clone()));
                ui.close();
            }
            let mode_label = match construct.mode {
                Mode::A => "Switch to formative (Mode B)",
                Mode::B => "Switch to reflective (Mode A)",
            };
            if ui.button(mode_label).clicked() {
                node_menu_action = Some(CanvasAction::ToggleMode(construct.name.clone()));
                ui.close();
            }
            if ui.button("Duplicate (Ctrl+D)").clicked() {
                node_menu_action = Some(CanvasAction::DuplicateConstructs {
                    names: selection_names.clone(),
                    delta: [26.0, 26.0],
                });
                ui.close();
            }
            ui.separator();
            if multi_selected {
                if ui
                    .button(format!("Delete selection ({})", selection_names.len()))
                    .clicked()
                {
                    node_menu_action = Some(CanvasAction::DeleteSelection);
                    ui.close();
                }
            } else if ui.button("Delete construct").clicked() {
                node_menu_action = Some(CanvasAction::DeleteConstruct(construct.name.clone()));
                ui.close();
            }
        });
        if let Some(action) = node_menu_action {
            actions.push(action);
        }

        if node_response.hovered()
            && !node_response.dragged()
            && !panning
            && alt_drag_state.is_none()
        {
            ui.ctx().set_cursor_icon(if space_down {
                CursorIcon::Grab
            } else if add_path_mode {
                CursorIcon::Crosshair
            } else if alt_down {
                CursorIcon::Copy
            } else {
                CursorIcon::Grab
            });
        }
        if node_response.drag_started_by(PointerButton::Primary) && !panning {
            if alt_down && !add_path_mode && alt_drag_state.is_none() {
                let start = node_response
                    .interact_pointer_pos()
                    .or(pointer)
                    .unwrap_or(centers[index]);
                alt_drag_state = Some(AltDragState {
                    names: selection_names.clone(),
                    start_pointer: start,
                    delta_logical: [0.0, 0.0],
                });
            } else if alt_drag_state.is_none() {
                actions.push(CanvasAction::BeginDrag);
                if !selected_set.contains(&construct.name) && !add_path_mode {
                    actions.push(CanvasAction::SelectConstruct(construct.name.clone(), false));
                }
            }
        }
        if node_response.dragged_by(PointerButton::Primary)
            && !panning
            && alt_drag_state.is_none()
            && !alt_down
        {
            let delta = node_response.drag_delta() / scale;
            let moving: Vec<String> =
                if selected_set.contains(&construct.name) && selected_set.len() > 1 {
                    selected_set.to_vec()
                } else {
                    vec![construct.name.clone()]
                };
            for name in moving {
                let mut position = layout
                    .get(&name)
                    .copied()
                    .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
                position[0] = (position[0] + delta.x).clamp(85.0, LOGICAL_WIDTH - 85.0);
                position[1] = (position[1] + delta.y).clamp(55.0, LOGICAL_HEIGHT - 55.0);
                if snap_to_grid {
                    position[0] =
                        ((position[0] / 30.0).round() * 30.0).clamp(85.0, LOGICAL_WIDTH - 85.0);
                    position[1] =
                        ((position[1] / 30.0).round() * 30.0).clamp(55.0, LOGICAL_HEIGHT - 55.0);
                }
                layout.insert(name.clone(), position);
                drag_updates.push((name, position));
            }
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        if node_response.double_clicked()
            && !panning
            && !add_path_mode
            && !alt_down
            && alt_drag_state.is_none()
        {
            actions.push(CanvasAction::RenameRequest(construct.name.clone()));
        } else if node_response.clicked() && !panning && alt_drag_state.is_none() {
            if add_path_mode {
                actions.push(CanvasAction::ConnectPick(construct.name.clone()));
            } else if ctrl_down && shift_down {
                actions.push(CanvasAction::SelectConnected(construct.name.clone()));
            } else {
                actions.push(CanvasAction::SelectConstruct(
                    construct.name.clone(),
                    ctrl_down || shift_down,
                ));
            }
        }
    }
    for (name, position) in drag_updates {
        actions.push(CanvasAction::Move(name, position));
    }

    // Alt+drag: preview dragged copies while originals stay put; on release
    // duplicates are created at the previewed offset.
    if let Some(mut drag) = alt_drag_state.take() {
        let primary_down = ui.input(|input| input.pointer.primary_down());
        if let Some(position) = response.interact_pointer_pos().or(pointer) {
            drag.delta_logical = [
                (position.x - drag.start_pointer.x) / scale,
                (position.y - drag.start_pointer.y) / scale,
            ];
        }
        if primary_down {
            ui.memory_mut(|memory| {
                memory.data.insert_temp(alt_drag_id, drag.clone());
            });
            alt_drag_state = Some(drag);
        } else {
            ui.memory_mut(|memory| memory.data.remove::<AltDragState>(alt_drag_id));
            actions.push(CanvasAction::DuplicateConstructs {
                names: drag.names,
                delta: drag.delta_logical,
            });
        }
    } else {
        ui.memory_mut(|memory| memory.data.remove::<AltDragState>(alt_drag_id));
    }

    // Recompute centers after drag updates for painting.
    let centers: Vec<Pos2> = constructs
        .iter()
        .map(|construct| {
            let position = layout
                .get(&construct.name)
                .copied()
                .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
            to_screen(position)
        })
        .collect();

    // Paths are drawn under the nodes.
    for (path_index, path) in paths.iter().enumerate() {
        let (Some(from), Some(to)) = (index_of(&path.from), index_of(&path.to)) else {
            continue;
        };
        let center_from = centers[from];
        let center_to = centers[to];
        let start = edge_point(center_from, screen_half, center_to);
        let end = edge_point(center_to, screen_half, center_from);
        let selected = selected_path == Some(path_index);
        let hovered_here = hovered_path == Some(path_index);
        let has_error = error_paths.contains(&path_index);
        let color = if has_error {
            p.error
        } else if selected || hovered_here {
            p.primary
        } else {
            mix(p.on_surface_variant, canvas_bg, 0.22)
        };
        let width = if has_error {
            2.8
        } else if selected {
            2.6
        } else if hovered_here {
            2.3
        } else {
            1.9
        };
        painter.line_segment([start, end], Stroke::new(width, color));
        let direction = (end - start).normalized();
        let normal = Vec2::new(-direction.y, direction.x);
        let head_len = 12.0;
        let head_width = 5.5;
        let base = end - direction * head_len;
        painter.add(Shape::convex_polygon(
            vec![end, base + normal * head_width, base - normal * head_width],
            color,
            Stroke::NONE,
        ));
        if let Some(result) = result {
            if from < result.path_matrix.len() && to < result.path_matrix[from].len() {
                let value = result.path_matrix[from][to];
                if value.abs() > 1e-12 {
                    let midpoint = start + (end - start) * 0.5;
                    let label = format!("{value:.3}");
                    let font = FontId::monospace(12.0 * font_scale);
                    let galley = painter.layout_no_wrap(
                        label,
                        font,
                        if selected {
                            p.on_primary_container
                        } else {
                            p.on_surface
                        },
                    );
                    let pill_size = Vec2::new(galley.size().x + 16.0, 22.0 * font_scale);
                    let pill = Rect::from_center_size(midpoint, pill_size);
                    painter.rect_filled(
                        pill,
                        CornerRadius::same(9),
                        if selected {
                            p.primary_container
                        } else {
                            p.surface
                        },
                    );
                    painter.rect_stroke(
                        pill,
                        CornerRadius::same(9),
                        Stroke::new(
                            1.0,
                            if selected {
                                p.primary
                            } else {
                                p.outline_variant
                            },
                        ),
                        StrokeKind::Inside,
                    );
                    painter.galley(
                        pill.center() - galley.size() * 0.5,
                        galley,
                        if selected {
                            p.on_primary_container
                        } else {
                            p.on_surface
                        },
                    );
                }
            }
        }
    }

    // Connection preview line while choosing a target.
    if add_path_mode {
        if let Some(source) = connect_from {
            if let Some(source_index) = index_of(source) {
                if let Some(pointer) = pointer {
                    if canvas_rect.contains(pointer) {
                        painter.line_segment(
                            [centers[source_index], pointer],
                            Stroke::new(2.0, p.secondary),
                        );
                        painter.circle_filled(pointer, 5.0, p.secondary);
                    }
                }
            }
        }
    }

    // Paint nodes, indicator pills and R² badges.
    for (index, construct) in constructs.iter().enumerate() {
        let center = centers[index];
        let rect = Rect::from_center_size(center, screen_half * 2.0);
        let selected = selected_construct == Some(construct.name.as_str())
            || selected_set.iter().any(|name| name == &construct.name);
        let is_source = connect_from == Some(construct.name.as_str());
        let has_error = error_constructs.iter().any(|name| name == &construct.name);
        let has_warning = warning_constructs
            .iter()
            .any(|name| name == &construct.name);
        painter.rect_filled(rect, CornerRadius::same(16), p.surface);
        let border_color = if has_error {
            p.error
        } else if has_warning {
            p.chart_amber
        } else if is_source {
            p.secondary
        } else if selected {
            p.primary
        } else {
            p.outline_variant
        };
        let border_width = if has_error || has_warning {
            2.4
        } else if selected || is_source {
            2.2
        } else {
            1.0
        };
        painter.rect_stroke(
            rect,
            CornerRadius::same(16),
            Stroke::new(border_width, border_color),
            StrokeKind::Inside,
        );
        if selected || is_source {
            painter.circle_filled(
                Pos2::new(rect.left() + 14.0, rect.top() + 16.0),
                3.5,
                if is_source { p.secondary } else { p.primary },
            );
        }
        if has_error || has_warning {
            let badge_center = Pos2::new(rect.right() - 12.0, rect.top() + 12.0);
            painter.circle_filled(
                badge_center,
                8.0,
                if has_error { p.error } else { p.chart_amber },
            );
            painter.text(
                badge_center,
                Align2::CENTER_CENTER,
                "!",
                FontId::proportional(11.0),
                Color32::WHITE,
            );
        }
        let name_size = if construct.name.chars().count() > 14 {
            11.5 * font_scale
        } else {
            13.5 * font_scale
        };
        painter.text(
            Pos2::new(
                rect.left() + if selected || is_source { 24.0 } else { 14.0 },
                rect.top() + 18.0 * font_scale,
            ),
            Align2::LEFT_CENTER,
            &construct.name,
            FontId::proportional(name_size),
            p.on_surface,
        );
        let mode_label = match construct.mode {
            Mode::A => "Reflective",
            Mode::B => "Formative",
        };
        let count_label = if construct.indicators.len() == 1 {
            "indicator"
        } else {
            "indicators"
        };
        painter.text(
            Pos2::new(rect.left() + 14.0, rect.top() + 40.0 * font_scale),
            Align2::LEFT_CENTER,
            if result.is_some() {
                mode_label.to_string()
            } else {
                format!(
                    "{} {} · {}",
                    construct.indicators.len(),
                    count_label,
                    mode_label
                )
            },
            FontId::proportional(10.5 * font_scale),
            p.on_surface_variant,
        );
        if let Some(result) = result {
            if let Some(pls_index) = result
                .construct_names
                .iter()
                .position(|name| name == &construct.name)
            {
                let r2 = result.r2[pls_index];
                let label = format!("R² {r2:.2}");
                let galley = painter.layout_no_wrap(
                    label,
                    FontId::monospace(10.5 * font_scale),
                    p.on_primary_container,
                );
                let pill = Rect::from_min_size(
                    Pos2::new(
                        rect.right() - galley.size().x - 20.0,
                        rect.bottom() - 22.0 * font_scale,
                    ),
                    Vec2::new(galley.size().x + 12.0, 17.0),
                );
                painter.rect_filled(pill, CornerRadius::same(7), p.primary_container);
                painter.galley(
                    pill.center() - galley.size() * 0.5,
                    galley,
                    p.on_primary_container,
                );
            }
        }
        if show_indicators {
            let total = construct.indicators.len();
            let mut labels: Vec<String> = Vec::new();
            if total <= 2 {
                labels.extend(construct.indicators.iter().cloned());
            } else if let Some(first) = construct.indicators.first() {
                labels.push(first.clone());
                labels.push(format!("+{}", total - 1));
            }
            let mut pill_x = rect.left();
            let pill_y = rect.bottom() + 8.0;
            for label in labels {
                let galley = painter.layout_no_wrap(
                    label,
                    FontId::proportional(10.0 * font_scale),
                    p.on_surface_variant,
                );
                let pill_width = galley.size().x + 14.0;
                if pill_x + pill_width > rect.right() + 8.0 && pill_x > rect.left() {
                    break;
                }
                let pill =
                    Rect::from_min_size(Pos2::new(pill_x, pill_y), Vec2::new(pill_width, 18.0));
                painter.rect_filled(pill, CornerRadius::same(8), p.surface_container);
                painter.rect_stroke(
                    pill,
                    CornerRadius::same(8),
                    Stroke::new(1.0, p.outline_variant),
                    StrokeKind::Inside,
                );
                painter.galley(
                    pill.center() - galley.size() * 0.5,
                    galley,
                    p.on_surface_variant,
                );
                pill_x += pill_width + 5.0;
            }
        }
    }

    // Floating tooltips painted above the canvas content.
    if let (Some(pointer), Some(node_index)) = (pointer, hovered_node) {
        if hovered_path.is_none()
            && !panning
            && !popup_open
            && !add_path_mode
            && alt_drag_state.is_none()
            && hovered_path_distance.is_infinite()
            && !response.context_menu_opened()
        {
            let construct = &constructs[node_index];
            let mut lines = vec![
                format!(
                    "{} · {}",
                    construct.name,
                    match construct.mode {
                        Mode::A => "Reflective",
                        Mode::B => "Formative",
                    }
                ),
                format!("Indicators: {}", construct.indicators.join(", ")),
            ];
            if let Some(result) = result {
                if let Some(result_index) = result
                    .construct_names
                    .iter()
                    .position(|name| name == &construct.name)
                {
                    let metric = &result.metrics[result_index];
                    lines.push(format!(
                        "R² {:.3} · AVE {:.3} · alpha {:.3}",
                        result.r2[result_index], metric.ave, metric.alpha
                    ));
                }
            }
            if error_constructs.iter().any(|name| name == &construct.name) {
                lines.push("Model problem: see Problems above the canvas".to_string());
            } else if warning_constructs
                .iter()
                .any(|name| name == &construct.name)
            {
                lines.push("Warning: not connected to another construct".to_string());
            }
            lines.push("Drag: move · Alt+drag: duplicate · Double-click: rename".to_string());
            lines.push("Shift/Ctrl+click: multi-select · Ctrl+Shift+click: connected · Right-click: actions".to_string());
            draw_tooltip(&painter, canvas_rect, pointer, p, &lines);
        }
    }
    if let (Some(pointer), Some(path_index)) = (pointer, hovered_path) {
        if !panning
            && !add_path_mode
            && alt_drag_state.is_none()
            && !popup_open
            && !response.context_menu_opened()
        {
            let path = &paths[path_index];
            let mut lines = vec![format!("{} → {}", path.from, path.to)];
            if let Some(result) = result {
                if let (Some(from), Some(to)) = (
                    result
                        .construct_names
                        .iter()
                        .position(|name| name == &path.from),
                    result
                        .construct_names
                        .iter()
                        .position(|name| name == &path.to),
                ) {
                    let direct = result.path_matrix[from][to];
                    let total = result.total_effects[from][to];
                    lines.push(format!(
                        "Direct {direct:.3} · Indirect {:.3} · Total {total:.3}",
                        total - direct
                    ));
                }
            }
            lines.push("Click: select path · Right-click: reverse/delete".to_string());
            draw_tooltip(&painter, canvas_rect, pointer, p, &lines);
        }
    }

    // Alt+drag ghost copies (originals stay in place; release duplicates).
    if let Some(drag) = alt_drag_state.as_ref() {
        for construct in constructs
            .iter()
            .filter(|construct| drag.names.iter().any(|name| name == &construct.name))
        {
            let base = layout
                .get(&construct.name)
                .copied()
                .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
            let target = [
                (base[0] + drag.delta_logical[0]).clamp(85.0, LOGICAL_WIDTH - 85.0),
                (base[1] + drag.delta_logical[1]).clamp(55.0, LOGICAL_HEIGHT - 55.0),
            ];
            let center = to_screen(target);
            let rect = Rect::from_center_size(center, screen_half * 2.0);
            painter.rect_filled(
                rect,
                CornerRadius::same(16),
                Color32::from_rgba_unmultiplied(p.surface.r(), p.surface.g(), p.surface.b(), 235),
            );
            painter.rect_stroke(
                rect,
                CornerRadius::same(16),
                Stroke::new(1.8, p.primary),
                StrokeKind::Inside,
            );
            painter.text(
                Pos2::new(center.x, center.y - 5.0 * font_scale),
                Align2::CENTER_CENTER,
                &construct.name,
                FontId::proportional(13.0 * font_scale),
                p.on_surface,
            );
            painter.text(
                Pos2::new(center.x, center.y + 12.0 * font_scale),
                Align2::CENTER_CENTER,
                "copy · release to place",
                FontId::proportional(10.5 * font_scale),
                p.primary,
            );
        }
    }

    // Interaction hint in the bottom-left corner.
    painter.text(
        Pos2::new(canvas_rect.left() + 16.0, canvas_rect.bottom() - 27.0),
        Align2::LEFT_CENTER,
        "Drag: pan · Space/middle-drag: pan · Wheel: zoom · Shift+drag: box select",
        FontId::proportional(10.5),
        p.on_surface_variant,
    );
    painter.text(
        Pos2::new(canvas_rect.left() + 16.0, canvas_rect.bottom() - 13.0),
        Align2::LEFT_CENTER,
        "Click: select · Shift/Ctrl+click: multi-select · Ctrl+Shift+click: connected · Alt+drag: duplicate · Double-click: add/rename",
        FontId::proportional(10.5),
        p.on_surface_variant,
    );
    let _ = (ctrl_down, shift_down, alt_down);

    actions
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Renders the path model as a standalone SVG diagram for export.
pub fn export_svg(
    constructs: &[ConstructSpec],
    paths: &[PathSpec],
    layout: &BTreeMap<String, [f32; 2]>,
    result: Option<&PlsResult>,
    project_name: &str,
) -> String {
    let defaults = default_layout(constructs, paths);
    let positions: BTreeMap<String, [f32; 2]> = constructs
        .iter()
        .map(|construct| {
            let position = layout
                .get(&construct.name)
                .copied()
                .or_else(|| defaults.get(&construct.name).copied())
                .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
            (
                construct.name.clone(),
                [position[0] + 30.0, position[1] + 40.0],
            )
        })
        .collect();
    let half = Vec2::new(NODE_WIDTH * 0.5, NODE_HEIGHT * 0.5);
    let mut svg = String::new();
    svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"960\" height=\"600\" viewBox=\"0 0 960 600\">\n");
    svg.push_str("<defs><marker id=\"arrow\" markerWidth=\"10\" markerHeight=\"10\" refX=\"8\" refY=\"3\" orient=\"auto\"><path d=\"M0,0 L8,3 L0,6 z\" fill=\"#5E5C6B\"/></marker></defs>\n");
    svg.push_str("<rect width=\"960\" height=\"600\" fill=\"#F6F4FA\"/>\n");
    svg.push_str("<rect x=\"16\" y=\"16\" width=\"928\" height=\"568\" rx=\"20\" fill=\"#FFFFFF\" stroke=\"#D9D5E3\"/>\n");
    svg.push_str(&format!(
        "<text x=\"40\" y=\"52\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"20\" font-weight=\"600\" fill=\"#1B1B23\">{}</text>\n",
        xml_escape(project_name)
    ));
    svg.push_str("<text x=\"40\" y=\"74\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"12\" fill=\"#5E5C6B\">Path model exported from Sembery</text>\n");
    for path in paths {
        let (Some(from), Some(to)) = (positions.get(&path.from), positions.get(&path.to)) else {
            continue;
        };
        let a = Pos2::new(from[0], from[1]);
        let b = Pos2::new(to[0], to[1]);
        let start = edge_point(a, half, b);
        let end = edge_point(b, half, a);
        svg.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#5E5C6B\" stroke-width=\"2\" marker-end=\"url(#arrow)\"/>\n",
            start.x, start.y, end.x - 1.0, end.y
        ));
        if let Some(result) = result {
            if let (Some(from_index), Some(to_index)) = (
                result
                    .construct_names
                    .iter()
                    .position(|name| name == &path.from),
                result
                    .construct_names
                    .iter()
                    .position(|name| name == &path.to),
            ) {
                let value = result.path_matrix[from_index][to_index];
                let mid = start + (end - start) * 0.5;
                svg.push_str(&format!(
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"56\" height=\"22\" rx=\"9\" fill=\"#FFFFFF\" stroke=\"#D9D5E3\"/>\n",
                    mid.x - 28.0,
                    mid.y - 11.0
                ));
                svg.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Consolas, monospace\" font-size=\"12\" fill=\"#1B1B23\">{:.3}</text>\n",
                    mid.x,
                    mid.y + 4.0,
                    value
                ));
            }
        }
    }
    for construct in constructs {
        let Some(position) = positions.get(&construct.name) else {
            continue;
        };
        let x = position[0] - half.x;
        let y = position[1] - half.y;
        let r2 = result.and_then(|result| {
            let index = result
                .construct_names
                .iter()
                .position(|name| name == &construct.name)?;
            Some(result.r2[index])
        });
        svg.push_str(&format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{:.0}\" height=\"{:.0}\" rx=\"16\" fill=\"#FFFFFF\" stroke=\"#4A4BD8\" stroke-width=\"1.8\"/>\n",
            NODE_WIDTH, NODE_HEIGHT
        ));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"14\" font-weight=\"600\" fill=\"#1B1B23\">{}</text>\n",
            x + 14.0,
            y + 25.0,
            xml_escape(&construct.name)
        ));
        let mode = match construct.mode {
            Mode::A => "Reflective",
            Mode::B => "Formative",
        };
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"11\" fill=\"#5E5C6B\">{} {}</text>\n",
            x + 14.0,
            y + 44.0,
            match r2 {
                Some(_) => mode.to_string(),
                None => format!("{} · {}", construct.indicators.len(), mode),
            },
            ""
        ));
        if let Some(r2) = r2 {
            svg.push_str(&format!(
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"56\" height=\"17\" rx=\"7\" fill=\"#E2E1FF\"/>\n",
                x + NODE_WIDTH - 68.0,
                y + NODE_HEIGHT - 23.0
            ));
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Consolas, monospace\" font-size=\"10.5\" fill=\"#1B1B6F\">R² {:.2}</text>\n",
                x + NODE_WIDTH - 63.0,
                y + NODE_HEIGHT - 11.0,
                r2
            ));
        }
        if !construct.indicators.is_empty() {
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"10.5\" fill=\"#5E5C6B\">{}</text>\n",
                x,
                y + NODE_HEIGHT + 18.0,
                xml_escape(&construct.indicators.join(" · "))
            ));
        }
    }
    svg.push_str("</svg>\n");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_export_contains_nodes_and_edges() {
        let constructs = vec![
            ConstructSpec {
                name: "X".into(),
                indicators: vec!["x1".into(), "x2".into()],
                mode: Mode::A,
            },
            ConstructSpec {
                name: "Y".into(),
                indicators: vec!["y1".into()],
                mode: Mode::B,
            },
        ];
        let paths = vec![PathSpec {
            from: "X".into(),
            to: "Y".into(),
        }];
        let layout = default_layout(&constructs, &paths);
        let svg = export_svg(&constructs, &paths, &layout, None, "Demo & <Model>");
        assert!(svg.starts_with("<?xml"));
        assert!(svg.contains("<svg"));
        assert!(svg.contains("Demo &amp; &lt;Model&gt;"));
        assert!(svg.contains("Reflective"));
        assert!(svg.contains("Formative"));
        assert!(svg.contains("marker-end"));
        assert!(svg.ends_with("</svg>\n"));
    }

    #[test]
    fn canvas_view_zoom_is_clamped() {
        let mut view = CanvasView::default();
        for _ in 0..40 {
            view.zoom_by(1.2);
        }
        assert!((view.zoom - 2.6).abs() < 1e-6);
        for _ in 0..80 {
            view.zoom_by(1.0 / 1.2);
        }
        assert!((view.zoom - 0.45).abs() < 1e-6);
        view.fit();
        assert_eq!(view.zoom, 1.0);
        assert_eq!(view.pan, Vec2::ZERO);
    }
}
