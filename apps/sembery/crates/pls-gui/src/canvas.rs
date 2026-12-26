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
use pls_io::ConstructSettings;
use pls_io::report::{ThresholdTone, loading_tone};

use crate::theme::Palette;
use crate::widgets::mix;

pub const LOGICAL_WIDTH: f32 = 900.0;
pub const LOGICAL_HEIGHT: f32 = 520.0;
const NODE_WIDTH: f32 = 166.0;
const NODE_HEIGHT: f32 = 64.0;

/// IPMA results overlay data for the model diagram: rescaled outer weights on
/// indicator arrows and LV performance values inside construct nodes.
#[derive(Clone, Debug, Default)]
pub struct CanvasOverlay {
    pub indicator_weights: BTreeMap<(String, String), f64>,
    pub lv_performance: BTreeMap<String, f64>,
}

/// View transform of the model canvas (pan in screen pixels, zoom factor).
#[derive(Clone, Copy, Debug)]
pub struct CanvasView {
    pub pan: Vec2,
    pub zoom: f32,
    /// Last painted canvas rectangle in screen points (used for PNG capture).
    pub last_rect: Option<Rect>,
    /// Unresisted pan target (clamped boundary) while not dragging.
    raw_pan: Vec2,
    /// Spring velocity used to bounce back after rubber-band overscroll.
    pan_velocity: Vec2,
}

impl Default for CanvasView {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 1.0,
            last_rect: None,
            raw_pan: Vec2::ZERO,
            pan_velocity: Vec2::ZERO,
        }
    }
}

/// Dynamic logical canvas boundary. The base board holds twelve constructs;
/// adding more grows the boundary in 30 px-friendly columns/rows, and the
/// boundary always contains every placed construct with a visible margin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasBounds {
    pub width: f32,
    pub height: f32,
}

impl CanvasBounds {
    pub fn for_model(constructs: &[ConstructSpec], layout: &BTreeMap<String, [f32; 2]>) -> Self {
        Self::from_count_and_layout(constructs.len(), layout)
    }

    pub fn from_count_and_layout(count: usize, layout: &BTreeMap<String, [f32; 2]>) -> Self {
        let count = count.max(1);
        let columns = count.div_ceil(3).max(4);
        let rows = count.div_ceil(4).max(3);
        let mut width = LOGICAL_WIDTH.max(120.0 + columns as f32 * 195.0);
        let mut height = LOGICAL_HEIGHT.max(100.0 + rows as f32 * 140.0);
        for position in layout.values() {
            width = width.max(position[0] + 100.0);
            height = height.max(position[1] + 80.0);
        }
        Self {
            width: width.min(6000.0),
            height: height.min(6000.0),
        }
    }

    pub fn clamp_position(&self, position: [f32; 2], snap: bool) -> [f32; 2] {
        let max_x = (self.width - 85.0).max(85.0);
        let max_y = (self.height - 55.0).max(55.0);
        let mut x = position[0].clamp(85.0, max_x);
        let mut y = position[1].clamp(55.0, max_y);
        if snap {
            x = (x / 30.0).round() * 30.0;
            y = (y / 30.0).round() * 30.0;
            x = x.clamp(85.0, max_x);
            y = y.clamp(55.0, max_y);
        }
        [x, y]
    }
}

#[derive(Clone)]
struct NodeDragState {
    pointer_start: Pos2,
    origins: Vec<(String, [f32; 2])>,
}

#[derive(Clone, Default)]
struct CanvasVisualState {
    positions: BTreeMap<String, [f32; 2]>,
    velocities: BTreeMap<String, [f32; 2]>,
    last_time: f64,
}

#[derive(Clone, Copy, Default)]
struct PanOverscrollState {
    active: bool,
    raw_pan: Vec2,
}

#[derive(Clone, Copy)]
struct PanLimits {
    min: Vec2,
    max: Vec2,
}

fn pan_limits(canvas_rect: Rect, scale: f32, bounds: CanvasBounds) -> PanLimits {
    let logical_center = Vec2::new(LOGICAL_WIDTH * 0.5, LOGICAL_HEIGHT * 0.5);
    let base_origin = canvas_rect.center() - logical_center * scale;
    let axis_limits = |origin: f32, world: f32, canvas_min: f32, canvas_max: f32| -> (f32, f32) {
        let canvas_size = canvas_max - canvas_min;
        if world > canvas_size + 0.01 {
            (
                (canvas_max - (origin + world)).min(0.0),
                (canvas_min - origin).max(0.0),
            )
        } else {
            (0.0, 0.0)
        }
    };
    let (min_x, max_x) = axis_limits(
        base_origin.x,
        bounds.width * scale,
        canvas_rect.left(),
        canvas_rect.right(),
    );
    let (min_y, max_y) = axis_limits(
        base_origin.y,
        bounds.height * scale,
        canvas_rect.top(),
        canvas_rect.bottom(),
    );
    PanLimits {
        min: Vec2::new(min_x, min_y),
        max: Vec2::new(max_x, max_y),
    }
}

/// iOS-style rubber-band resistance: movement keeps responding while the
/// excess past the edge grows, but each further pull moves less (asymptotic
/// lag) until release springs the view back to the boundary.
fn rubber_band_axis(value: f32, min: f32, max: f32, dimension: f32) -> f32 {
    let c = 0.55_f32;
    let d = (dimension * 0.55).max(48.0);
    if value < min {
        let excess = min - value;
        min - (1.0 - 1.0 / (excess * c / d + 1.0)) * d
    } else if value > max {
        let excess = value - max;
        max + (1.0 - 1.0 / (excess * c / d + 1.0)) * d
    } else {
        value
    }
}

fn rubber_band_pan(raw: Vec2, limits: PanLimits, canvas_rect: Rect) -> Vec2 {
    Vec2::new(
        rubber_band_axis(raw.x, limits.min.x, limits.max.x, canvas_rect.width()),
        rubber_band_axis(raw.y, limits.min.y, limits.max.y, canvas_rect.height()),
    )
}

/// Semi-implicit damped spring step on one axis. Returns true while still
/// moving toward the target. Sub-steps keep it stable on slow frames.
fn canvas_tone_color(tone: Option<ThresholdTone>, p: &Palette) -> Color32 {
    match tone {
        Some(ThresholdTone::Good) => Color32::from_rgb(21, 128, 61),
        Some(ThresholdTone::Attention) => p.chart_amber,
        Some(ThresholdTone::Poor) => Color32::from_rgb(185, 28, 28),
        None => p.on_surface,
    }
}

fn spring_axis(
    value: &mut f32,
    velocity: &mut f32,
    target: f32,
    dt: f32,
    omega: f32,
    damping_ratio: f32,
) -> bool {
    if dt <= 0.00001 {
        return (*value - target).abs() > 0.04 || velocity.abs() > 0.6;
    }
    let steps = ((dt / (1.0 / 240.0)).ceil() as usize).clamp(1, 8);
    let h = dt / steps as f32;
    let stiffness = omega * omega;
    let damping = 2.0 * damping_ratio * omega;
    for _ in 0..steps {
        let accel = (target - *value) * stiffness - *velocity * damping;
        *velocity += accel * h;
        *value += *velocity * h;
    }
    if (*value - target).abs() < 0.04 && velocity.abs() < 0.6 {
        *value = target;
        *velocity = 0.0;
        false
    } else {
        true
    }
}

fn spring_vec2(value: &mut Vec2, velocity: &mut Vec2, target: Vec2, dt: f32) -> bool {
    let mut x = value.x;
    let mut y = value.y;
    let mut vx = velocity.x;
    let mut vy = velocity.y;
    // Boundary bounce: slightly under-damped so the return feels springy but calm.
    let moving_x = spring_axis(&mut x, &mut vx, target.x, dt, 23.0, 0.82);
    let moving_y = spring_axis(&mut y, &mut vy, target.y, dt, 23.0, 0.82);
    *value = Vec2::new(x, y);
    *velocity = Vec2::new(vx, vy);
    moving_x || moving_y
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
    BoxSelect {
        names: Vec<String>,
        additive: bool,
    },
    RenameRequest(String),
    EditSettings(String),
    ToggleMode(String),
    SelectIndicator {
        construct: String,
        indicator: String,
    },
    DeleteIndicator {
        construct: String,
        indicator: String,
    },
    DeleteConstruct(String),
    DeleteSelection,
    DeletePath(usize),
    SwapPath(usize),
    CopyConstruct(String),
    CopySelection,
    DuplicateConstructs {
        names: Vec<String>,
        delta: [f32; 2],
    },
    AutoLayout,
    FitView,
    AddConstructAt([f32; 2]),
    PasteAt([f32; 2]),
    EditComment(usize),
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

/// Updates the painted positions of constructs. With snap-to-grid and motion
/// enabled, logical positions jump in 30 px steps while painted positions chase
/// them through a fast, slightly under-damped spring (a subtle magnetic snap).
/// With motion off (or snap off) positions track the layout exactly.
fn update_visual_positions(
    ui: &Ui,
    constructs: &[ConstructSpec],
    layout: &BTreeMap<String, [f32; 2]>,
    snap_to_grid: bool,
) -> BTreeMap<String, [f32; 2]> {
    let id = ui.make_persistent_id("canvas_visual_state");
    let now = ui.input(|input| input.time);
    let mut state: CanvasVisualState = ui
        .memory(|memory| memory.data.get_temp(id))
        .unwrap_or_default();
    let active = snap_to_grid && crate::motion::active();
    let dt = if state.last_time > 0.0 {
        (now - state.last_time).clamp(0.0, 0.05) as f32
    } else {
        0.0
    };
    state.last_time = now;
    state
        .positions
        .retain(|name, _| constructs.iter().any(|construct| &construct.name == name));
    state
        .velocities
        .retain(|name, _| constructs.iter().any(|construct| &construct.name == name));
    let speed = if active {
        crate::motion::speed().clamp(0.5, 1.5)
    } else {
        1.0
    };
    let omega = 38.0 * speed;
    let damping = 0.84;
    let mut animating = false;
    for construct in constructs {
        let target = layout
            .get(&construct.name)
            .copied()
            .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
        if !active || !state.positions.contains_key(&construct.name) {
            state.positions.insert(construct.name.clone(), target);
            state.velocities.insert(construct.name.clone(), [0.0, 0.0]);
            continue;
        }
        let current = state.positions[&construct.name];
        let velocity = state
            .velocities
            .get(&construct.name)
            .copied()
            .unwrap_or([0.0, 0.0]);
        let distance = ((target[0] - current[0]).powi(2) + (target[1] - current[1]).powi(2)).sqrt();
        if distance > 280.0 {
            state.positions.insert(construct.name.clone(), target);
            state.velocities.insert(construct.name.clone(), [0.0, 0.0]);
            continue;
        }
        let mut x = current[0];
        let mut y = current[1];
        let mut vx = velocity[0];
        let mut vy = velocity[1];
        let moving_x = spring_axis(&mut x, &mut vx, target[0], dt, omega, damping);
        let moving_y = spring_axis(&mut y, &mut vy, target[1], dt, omega, damping);
        if !moving_x {
            x = target[0];
            vx = 0.0;
        }
        if !moving_y {
            y = target[1];
            vy = 0.0;
        }
        state.positions.insert(construct.name.clone(), [x, y]);
        state.velocities.insert(construct.name.clone(), [vx, vy]);
        if moving_x || moving_y {
            animating = true;
        }
    }
    if animating {
        ui.ctx().request_repaint();
    }
    ui.memory_mut(|memory| memory.data.insert_temp(id, state.clone()));
    state.positions
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    p: &Palette,
    constructs: &[ConstructSpec],
    paths: &[PathSpec],
    layout: &mut BTreeMap<String, [f32; 2]>,
    result: Option<&PlsResult>,
    settings: &BTreeMap<String, ConstructSettings>,
    selected_construct: Option<&str>,
    selected_set: &[String],
    selected_path: Option<usize>,
    selected_indicator: Option<(&str, &str)>,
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
    overlay: Option<&CanvasOverlay>,
    comments: &[pls_io::CanvasComment],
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
    // Hover only counts when the canvas layer is actually on top at the
    // pointer: a modal backdrop or an open popup above the canvas must never
    // leave the grab/move cursor stuck or let canvas gestures run underneath.
    let hovered = pointer.is_some_and(|pos| canvas_rect.contains(pos))
        && ui.rect_contains_pointer(canvas_rect);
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
                view.raw_pan = view.pan;
                view.pan_velocity = Vec2::ZERO;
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
    let scale = base_scale * view.zoom;
    let bounds = CanvasBounds::for_model(constructs, layout);
    let limits = pan_limits(canvas_rect, scale, bounds);
    let pan_state_id = ui.make_persistent_id("canvas_pan_overscroll");
    let mut pan_state: PanOverscrollState = ui
        .memory(|memory| memory.data.get_temp(pan_state_id))
        .unwrap_or_default();
    let dt = ui.input(|input| input.stable_dt).clamp(0.0, 0.05);
    if panning {
        if !pan_state.active {
            pan_state.active = true;
            pan_state.raw_pan = view.raw_pan;
            view.pan_velocity = Vec2::ZERO;
        }
        let delta = if manual_panning {
            pointer_delta
        } else {
            response.drag_delta()
        };
        pan_state.raw_pan += delta;
        view.raw_pan = pan_state.raw_pan;
        view.pan = rubber_band_pan(pan_state.raw_pan, limits, canvas_rect);
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else {
        if pan_state.active {
            pan_state.active = false;
            let target = Vec2::new(
                pan_state.raw_pan.x.clamp(limits.min.x, limits.max.x),
                pan_state.raw_pan.y.clamp(limits.min.y, limits.max.y),
            );
            pan_state.raw_pan = target;
            view.raw_pan = target;
            if !crate::motion::active() {
                view.pan = target;
                view.pan_velocity = Vec2::ZERO;
            }
        }
        let target = Vec2::new(
            view.raw_pan.x.clamp(limits.min.x, limits.max.x),
            view.raw_pan.y.clamp(limits.min.y, limits.max.y),
        );
        view.raw_pan = target;
        if crate::motion::active() {
            let moving = spring_vec2(&mut view.pan, &mut view.pan_velocity, target, dt);
            if moving {
                ui.ctx().request_repaint();
            } else {
                view.pan = target;
                view.pan_velocity = Vec2::ZERO;
            }
        } else {
            view.pan = target;
            view.pan_velocity = Vec2::ZERO;
        }
    }
    ui.memory_mut(|memory| memory.data.insert_temp(pan_state_id, pan_state));

    let logical_center = Vec2::new(LOGICAL_WIDTH * 0.5, LOGICAL_HEIGHT * 0.5);
    let origin = canvas_rect.center() - logical_center * scale + view.pan;
    let to_screen = |pos: [f32; 2]| -> Pos2 { origin + Vec2::new(pos[0] * scale, pos[1] * scale) };
    let to_logical = |pos: Pos2| -> [f32; 2] {
        let relative = (pos - origin) / scale;
        [
            relative.x.clamp(85.0, (bounds.width - 85.0).max(85.0)),
            relative.y.clamp(55.0, (bounds.height - 55.0).max(55.0)),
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
    let bounds = CanvasBounds::for_model(constructs, layout);

    // Interaction centers use the last painted (spring-animated) positions.
    let visual_state_id = ui.make_persistent_id("canvas_visual_state");
    let stored_visual: CanvasVisualState = ui
        .memory(|memory| memory.data.get_temp(visual_state_id))
        .unwrap_or_default();
    let centers: Vec<Pos2> = constructs
        .iter()
        .map(|construct| {
            let position = stored_visual
                .positions
                .get(&construct.name)
                .copied()
                .or_else(|| layout.get(&construct.name).copied())
                .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
            to_screen(position)
        })
        .collect();
    let index_of = |name: &str| constructs.iter().position(|c| c.name == name);

    let mut hovered_node: Option<usize> = None;
    if hovered {
        if let Some(pointer) = pointer {
            for (index, center) in centers.iter().enumerate() {
                let rect = Rect::from_center_size(*center, screen_half * 2.0);
                if rect.contains(pointer) {
                    hovered_node = Some(index);
                }
            }
        }
    }

    // Hover detection for paths.
    let mut hovered_path: Option<usize> = None;
    let mut hovered_path_distance = f32::INFINITY;
    if hovered {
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
    let drag_state_id = ui.make_persistent_id("canvas_node_drag");
    let mut drag_state: Option<NodeDragState> =
        ui.memory(|memory| memory.data.get_temp(drag_state_id));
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
            if ui.button("Edit settings (Enter)").clicked() {
                node_menu_action = Some(CanvasAction::EditSettings(construct.name.clone()));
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
                Mode::A => "Invert measurement model (to Mode B)",
                Mode::B => "Invert measurement model (to Mode A)",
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
            let press_origin = ui.input(|input| input.pointer.press_origin());
            if alt_down && !add_path_mode && alt_drag_state.is_none() {
                let start = press_origin
                    .or_else(|| node_response.interact_pointer_pos())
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
                if drag_state.is_none() {
                    let start = press_origin
                        .or_else(|| node_response.interact_pointer_pos())
                        .or(pointer)
                        .unwrap_or(centers[index]);
                    let moving = if selected_set.contains(&construct.name) && selected_set.len() > 1
                    {
                        selected_set.to_vec()
                    } else {
                        vec![construct.name.clone()]
                    };
                    let origins = moving
                        .into_iter()
                        .map(|name| {
                            let origin = stored_visual
                                .positions
                                .get(&name)
                                .copied()
                                .or_else(|| layout.get(&name).copied())
                                .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
                            (name, origin)
                        })
                        .collect();
                    drag_state = Some(NodeDragState {
                        pointer_start: start,
                        origins,
                    });
                }
            }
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

    // Apply node drags from the pointer's total displacement since the drag
    // started (never by accumulating already-snapped positions). This keeps
    // the construct glued to the pointer with snap-to-grid on: 30 px snapping
    // changes the target, while the origin + raw pointer delta stays exact.
    if let Some(drag) = drag_state.as_ref() {
        let still_down = ui.input(|input| input.pointer.primary_down());
        let current = ui
            .ctx()
            .pointer_interact_pos()
            .or(pointer)
            .unwrap_or(drag.pointer_start);
        let delta = (current - drag.pointer_start) / scale;
        for (name, origin) in &drag.origins {
            let position =
                bounds.clamp_position([origin[0] + delta.x, origin[1] + delta.y], snap_to_grid);
            layout.insert(name.clone(), position);
            drag_updates.push((name.clone(), position));
        }
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        if still_down {
            ui.memory_mut(|memory| {
                memory.data.insert_temp(drag_state_id, drag.clone());
            });
        } else {
            ui.memory_mut(|memory| memory.data.remove::<NodeDragState>(drag_state_id));
        }
    } else if !ui.input(|input| input.pointer.primary_down()) {
        ui.memory_mut(|memory| memory.data.remove::<NodeDragState>(drag_state_id));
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

    // Update and paint with the spring-smoothed visual positions (or exact
    // layout positions when snap animation is off).
    let visual_positions = update_visual_positions(ui, constructs, layout, snap_to_grid);
    let centers: Vec<Pos2> = constructs
        .iter()
        .map(|construct| {
            let position = visual_positions
                .get(&construct.name)
                .copied()
                .or_else(|| layout.get(&construct.name).copied())
                .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
            to_screen(position)
        })
        .collect();

    // Per-indicator values aligned with each construct's blocks (respecting
    // the Latent variable dialog indicator sort order).
    let indicator_blocks: Vec<Vec<(String, f64, f64)>> = constructs
        .iter()
        .enumerate()
        .map(|(construct_index, construct)| {
            let result_index = result
                .and_then(|result| {
                    result
                        .construct_names
                        .iter()
                        .position(|name| name == &construct.name)
                })
                .unwrap_or(construct_index);
            let mut values: BTreeMap<String, (f64, f64)> = BTreeMap::new();
            if let Some(result) = result {
                let offset: usize = result
                    .loadings
                    .iter()
                    .take(result_index)
                    .map(Vec::len)
                    .sum();
                if let Some(block_loadings) = result.loadings.get(result_index) {
                    for (position, loading) in block_loadings.iter().enumerate() {
                        let name = result
                            .indicator_names
                            .get(offset + position)
                            .cloned()
                            .unwrap_or_default();
                        let weight = result
                            .weights
                            .get(result_index)
                            .and_then(|block| block.get(position))
                            .copied()
                            .unwrap_or(f64::NAN);
                        values.insert(name, (*loading, weight));
                    }
                }
            }
            let mut names = construct.indicators.clone();
            if settings
                .get(&construct.name)
                .is_some_and(|setting| setting.indicator_sort_order == "Alphabetic")
            {
                names.sort();
            }
            names
                .into_iter()
                .map(|name| {
                    let (loading, weight) =
                        values.get(&name).copied().unwrap_or((f64::NAN, f64::NAN));
                    (name, loading, weight)
                })
                .collect()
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
        let connected = paths
            .iter()
            .any(|path| path.from == construct.name || path.to == construct.name);
        painter.rect_filled(rect, CornerRadius::same(16), p.surface);
        // SmartPLS state cue: red when incomplete/error/isolated, blue/secondary
        // when connected; selection/source accents stay visible.
        let border_color = if has_error || has_warning {
            p.error
        } else if selected {
            p.primary
        } else if is_source || connected {
            p.secondary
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
        let caption = settings
            .get(&construct.name)
            .map(|setting| setting.display_caption(&construct.name))
            .unwrap_or(&construct.name);
        let name_size = if caption.chars().count() > 14 {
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
            caption,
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
                let label = overlay
                    .and_then(|overlay| overlay.lv_performance.get(&construct.name).copied())
                    .map(|performance| format!("Perf {performance:.1}"))
                    .unwrap_or_else(|| format!("R² {r2:.2}"));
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
            let block = &indicator_blocks[index];
            let count = block.len();
            let rx = screen_half.x + 46.0 * font_scale;
            let ry = screen_half.y + 42.0 * font_scale;
            for (position, (indicator, loading, weight)) in block.iter().enumerate() {
                let angle = if count == 0 {
                    -std::f32::consts::FRAC_PI_2
                } else {
                    -std::f32::consts::FRAC_PI_2
                        + position as f32 * std::f32::consts::TAU / count as f32
                };
                let node_center = center + Vec2::new(angle.cos() * rx, angle.sin() * ry);
                let label_galley = painter.layout_no_wrap(
                    indicator.clone(),
                    FontId::proportional(10.0 * font_scale),
                    p.on_surface,
                );
                let node_size =
                    Vec2::new((label_galley.size().x + 18.0).max(44.0), 22.0 * font_scale);
                let node_rect = Rect::from_center_size(node_center, node_size);
                let direction = (center - node_center).normalized();
                let boundary = edge_point(center, screen_half, node_center);
                let node_edge = node_center + direction * (node_size.y * 0.5 + 1.0);
                let (start, end) = match construct.mode {
                    Mode::A => (node_edge, boundary),
                    Mode::B => (boundary, node_edge),
                };
                let arrow_color = mix(p.outline_variant, p.secondary, 0.35);
                painter.line_segment([start, end], Stroke::new(1.4 * font_scale, arrow_color));
                let delta = end - start;
                if delta.length_sq() > 1.0 {
                    let dir = delta.normalized();
                    let normal = Vec2::new(-dir.y, dir.x);
                    let head_len = 8.0 * font_scale;
                    let base = end - dir * head_len;
                    painter.add(Shape::convex_polygon(
                        vec![
                            end,
                            base + normal * 3.5 * font_scale,
                            base - normal * 3.5 * font_scale,
                        ],
                        arrow_color,
                        Stroke::NONE,
                    ));
                }
                let value = match construct.mode {
                    Mode::A => *loading,
                    Mode::B => *weight,
                };
                let overlay_weight = overlay.and_then(|overlay| {
                    overlay
                        .indicator_weights
                        .get(&(construct.name.clone(), indicator.clone()))
                        .copied()
                });
                let displayed = overlay_weight.unwrap_or(value);
                if displayed.is_finite() {
                    let color = if overlay_weight.is_some() {
                        p.primary
                    } else {
                        canvas_tone_color(loading_tone(displayed), p)
                    };
                    let midpoint = start + (end - start) * 0.5;
                    painter.text(
                        midpoint + Vec2::new(0.0, -8.0 * font_scale),
                        Align2::CENTER_CENTER,
                        format!("{displayed:.3}"),
                        FontId::monospace(9.5 * font_scale),
                        color,
                    );
                }
                let is_selected =
                    selected_indicator == Some((construct.name.as_str(), indicator.as_str()));
                let node_response = ui.interact(
                    node_rect,
                    ui.make_persistent_id((
                        "canvas_indicator",
                        construct.name.as_str(),
                        indicator.as_str(),
                    )),
                    Sense::click(),
                );
                let hovered_indicator = node_response.hovered();
                painter.rect_filled(
                    node_rect,
                    CornerRadius::same(8),
                    if is_selected {
                        p.primary_container
                    } else if hovered_indicator {
                        p.surface_container
                    } else {
                        p.surface
                    },
                );
                painter.rect_stroke(
                    node_rect,
                    CornerRadius::same(8),
                    Stroke::new(
                        if is_selected { 2.0 } else { 1.1 * font_scale },
                        if is_selected || hovered_indicator {
                            p.primary
                        } else {
                            p.secondary
                        },
                    ),
                    StrokeKind::Inside,
                );
                painter.galley(
                    node_rect.center() - label_galley.size() * 0.5,
                    label_galley,
                    if is_selected {
                        p.on_primary_container
                    } else {
                        p.on_surface
                    },
                );
                if node_response.clicked() {
                    actions.push(CanvasAction::SelectIndicator {
                        construct: construct.name.clone(),
                        indicator: indicator.clone(),
                    });
                }
                if node_response.double_clicked() {
                    actions.push(CanvasAction::ToggleMode(construct.name.clone()));
                }
                let delete_action = CanvasAction::DeleteIndicator {
                    construct: construct.name.clone(),
                    indicator: indicator.clone(),
                };
                node_response.context_menu(|ui| {
                    ui.label(egui::RichText::new(indicator).strong());
                    ui.separator();
                    if ui.button("Delete indicator").clicked() {
                        actions.push(delete_action);
                        ui.close();
                    }
                    if ui.button("Invert measurement model").clicked() {
                        actions.push(CanvasAction::ToggleMode(construct.name.clone()));
                        ui.close();
                    }
                });
                if is_selected && ui.input(|input| input.key_pressed(egui::Key::Delete)) {
                    actions.push(CanvasAction::DeleteIndicator {
                        construct: construct.name.clone(),
                        indicator: indicator.clone(),
                    });
                }
            }
        }
    }

    // Free-form canvas comment boxes (independent from construct captions).
    for (index, comment) in comments.iter().enumerate() {
        let pos = to_screen([comment.x, comment.y]);
        let text = if comment.text.trim().is_empty() {
            "Comment".to_string()
        } else {
            comment.text.clone()
        };
        let galley = painter.layout(
            text,
            FontId::proportional(11.5 * font_scale),
            p.on_surface,
            220.0,
        );
        let size = Vec2::new(
            (galley.size().x + 20.0).max(130.0),
            (galley.size().y + 18.0).max(30.0),
        );
        let rect = Rect::from_min_size(pos, size);
        painter.rect_filled(rect, CornerRadius::same(8), p.surface_container);
        painter.rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(1.3 * font_scale, p.secondary),
            StrokeKind::Inside,
        );
        painter.galley(rect.min + Vec2::new(10.0, 8.0), galley, p.on_surface);
        let response = ui.interact(
            rect,
            ui.make_persistent_id(("canvas_comment", index)),
            Sense::click(),
        );
        if response.clicked() {
            actions.push(CanvasAction::EditComment(index));
        }
        response.context_menu(|ui| {
            if ui.button("Edit comment").clicked() {
                actions.push(CanvasAction::EditComment(index));
                ui.close();
            }
        });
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
            let target = bounds.clamp_position(
                [
                    base[0] + drag.delta_logical[0],
                    base[1] + drag.delta_logical[1],
                ],
                false,
            );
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

    // Single quiet interaction hint; full modifier list lives in tooltips/F1.
    painter.text(
        Pos2::new(canvas_rect.left() + 16.0, canvas_rect.bottom() - 16.0),
        Align2::LEFT_CENTER,
        "Drag: pan · Shift+drag: box select · Wheel: zoom · Double-click: add/rename · Right-click: actions",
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
    svg.push_str("<defs><marker id=\"arrow\" markerWidth=\"10\" markerHeight=\"10\" refX=\"8\" refY=\"3\" orient=\"auto\"><path d=\"M0,0 L8,3 L0,6 z\" fill=\"#6B5F5D\"/></marker></defs>\n");
    svg.push_str("<rect width=\"960\" height=\"600\" fill=\"#FAF7F6\"/>\n");
    svg.push_str("<rect x=\"16\" y=\"16\" width=\"928\" height=\"568\" rx=\"20\" fill=\"#FFFFFF\" stroke=\"#E7DDDC\"/>\n");
    svg.push_str(&format!(
        "<text x=\"40\" y=\"52\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"20\" font-weight=\"600\" fill=\"#221D1C\">{}</text>\n",
        xml_escape(project_name)
    ));
    svg.push_str("<text x=\"40\" y=\"74\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"12\" fill=\"#6B5F5D\">Path model exported from Sembery</text>\n");
    for path in paths {
        let (Some(from), Some(to)) = (positions.get(&path.from), positions.get(&path.to)) else {
            continue;
        };
        let a = Pos2::new(from[0], from[1]);
        let b = Pos2::new(to[0], to[1]);
        let start = edge_point(a, half, b);
        let end = edge_point(b, half, a);
        svg.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#6B5F5D\" stroke-width=\"2\" marker-end=\"url(#arrow)\"/>\n",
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
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"56\" height=\"22\" rx=\"9\" fill=\"#FFFFFF\" stroke=\"#E9CBC9\"/>\n",
                    mid.x - 28.0,
                    mid.y - 11.0
                ));
                svg.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Consolas, monospace\" font-size=\"12\" fill=\"#221D1C\">{:.3}</text>\n",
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
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{:.0}\" height=\"{:.0}\" rx=\"16\" fill=\"#FFFFFF\" stroke=\"#C24641\" stroke-width=\"1.8\"/>\n",
            NODE_WIDTH, NODE_HEIGHT
        ));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"14\" font-weight=\"600\" fill=\"#221D1C\">{}</text>\n",
            x + 14.0,
            y + 25.0,
            xml_escape(&construct.name)
        ));
        let mode = match construct.mode {
            Mode::A => "Reflective",
            Mode::B => "Formative",
        };
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"11\" fill=\"#6B5F5D\">{} {}</text>\n",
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
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"56\" height=\"17\" rx=\"7\" fill=\"#F6E5E4\"/>\n",
                x + NODE_WIDTH - 68.0,
                y + NODE_HEIGHT - 23.0
            ));
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Consolas, monospace\" font-size=\"10.5\" fill=\"#221D1C\">R² {:.2}</text>\n",
                x + NODE_WIDTH - 63.0,
                y + NODE_HEIGHT - 11.0,
                r2
            ));
        }
        if !construct.indicators.is_empty() {
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"10.5\" fill=\"#6B5F5D\">{}</text>\n",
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

    #[test]
    fn canvas_bounds_grow_with_constructs_and_keep_layout_inside() {
        let empty = BTreeMap::new();
        let base = CanvasBounds::from_count_and_layout(6, &empty);
        assert_eq!(base.width, LOGICAL_WIDTH);
        assert_eq!(base.height, LOGICAL_HEIGHT);
        let larger = CanvasBounds::from_count_and_layout(13, &empty);
        assert!(larger.width > LOGICAL_WIDTH);
        assert!(larger.height > LOGICAL_HEIGHT);
        let mut layout = BTreeMap::new();
        layout.insert("far".to_string(), [1400.0, 900.0]);
        let fitted = CanvasBounds::from_count_and_layout(2, &layout);
        assert!(fitted.width >= 1500.0);
        assert!(fitted.height >= 980.0);
        // Snapping happens inside the dynamic boundary limits.
        let clamped = fitted.clamp_position([1400.0, 900.0], true);
        assert!(clamped[0] % 30.0 == 0.0);
        assert!(clamped[1] % 30.0 == 0.0);
        assert!(clamped[0] <= fitted.width - 85.0);
    }

    #[test]
    fn rubber_band_lags_incrementally_and_returns_value_inside_bounds() {
        assert_eq!(rubber_band_axis(50.0, 0.0, 100.0, 400.0), 50.0);
        let moved = |excess: f32| -rubber_band_axis(-excess, 0.0, 100.0, 400.0);
        let moved_10 = moved(10.0);
        let early_step = moved(20.0) - moved(10.0);
        let late_step = moved(120.0) - moved(110.0);
        assert!(moved_10 > 0.0);
        assert!(moved_10 < 10.0);
        assert!(
            late_step < early_step,
            "further pulling must move less: {early_step} vs {late_step}"
        );
        assert!(moved(5000.0) < 400.0, "overscroll is asymptotic");
    }

    #[test]
    fn spring_axis_moves_smoothly_and_settles() {
        let mut value = 0.0;
        let mut velocity = 0.0;
        assert!(spring_axis(
            &mut value,
            &mut velocity,
            30.0,
            1.0 / 60.0,
            38.0,
            0.84
        ));
        assert!(
            value > 0.0 && value < 30.0,
            "first frame moves toward target"
        );
        let mut moving = true;
        for _ in 0..120 {
            moving = spring_axis(&mut value, &mut velocity, 30.0, 1.0 / 60.0, 38.0, 0.84);
            if !moving {
                break;
            }
        }
        assert!(!moving);
        assert!((value - 30.0).abs() < 0.001);
        assert_eq!(velocity, 0.0);

        // Zero delta-time never integrates stale motion.
        let mut x = 5.0;
        let mut v = 0.0;
        let _ = spring_axis(&mut x, &mut v, 30.0, 0.0, 38.0, 0.84);
        assert_eq!(x, 5.0);
        assert_eq!(v, 0.0);
    }

    #[test]
    fn pan_limits_keep_base_centered_and_allow_scrolling_expanded_boundary() {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 700.0));
        let scale = (rect.width() / LOGICAL_WIDTH)
            .min(rect.height() / LOGICAL_HEIGHT)
            .clamp(0.5, 1.15);
        let base = CanvasBounds {
            width: LOGICAL_WIDTH,
            height: LOGICAL_HEIGHT,
        };
        let limits = pan_limits(rect, scale, base);
        assert_eq!(limits.min, Vec2::ZERO);
        assert_eq!(limits.max, Vec2::ZERO);
        let expanded = CanvasBounds::from_count_and_layout(13, &BTreeMap::new());
        let limits = pan_limits(rect, scale, expanded);
        assert!(limits.min.x < 0.0 || limits.min.y < 0.0);
        assert!(limits.max.x >= 0.0 && limits.max.y >= 0.0);
        let over = rubber_band_pan(Vec2::new(-2000.0, -2000.0), limits, rect);
        assert!(over.x >= limits.min.x - rect.width() * 0.6);
        assert!(over.y >= limits.min.y - rect.height() * 0.6);
    }
}
