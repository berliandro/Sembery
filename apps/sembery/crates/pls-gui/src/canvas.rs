//! Interactive model canvas: constructs, indicator pills and path arrows.
//! Supports dragging constructs, selecting constructs and paths, and
//! click-to-connect path creation.

use std::collections::BTreeMap;

use eframe::egui::{
    Align2, CornerRadius, CursorIcon, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2,
};
use pls_core::algorithm::PlsResult;
use pls_core::model::{ConstructSpec, PathSpec};

use crate::theme::Palette;
use crate::widgets::mix;

pub const LOGICAL_WIDTH: f32 = 900.0;
pub const LOGICAL_HEIGHT: f32 = 520.0;
const NODE_WIDTH: f32 = 166.0;
const NODE_HEIGHT: f32 = 64.0;

#[derive(Clone, Debug)]
pub enum CanvasAction {
    ClearSelection,
    SelectConstruct(String),
    SelectPath(usize),
    Move(String, [f32; 2]),
    ConnectPick(String),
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
    let t = tx.min(ty);
    center + dir * t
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

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    p: &Palette,
    constructs: &[ConstructSpec],
    paths: &[PathSpec],
    layout: &mut BTreeMap<String, [f32; 2]>,
    result: Option<&PlsResult>,
    selected_construct: Option<&str>,
    selected_path: Option<usize>,
    connect_from: Option<&str>,
    add_path_mode: bool,
) -> Vec<CanvasAction> {
    let mut actions = Vec::new();
    let desired = Vec2::new(ui.available_width(), ui.available_height().max(360.0));
    let (response, painter) = ui.allocate_painter(desired, Sense::click());
    let canvas_rect = response.rect;

    painter.rect_filled(canvas_rect, CornerRadius::same(18), p.surface);
    painter.rect_stroke(
        canvas_rect,
        CornerRadius::same(18),
        Stroke::new(1.0, p.outline_variant),
        StrokeKind::Inside,
    );

    // Subtle dot grid for canvas texture.
    let dot_color = mix(p.outline_variant, p.surface, 0.35);
    let step = 30.0;
    let mut x = canvas_rect.left() + step;
    while x < canvas_rect.right() - 4.0 {
        let mut y = canvas_rect.top() + step;
        while y < canvas_rect.bottom() - 4.0 {
            painter.circle_filled(Pos2::new(x, y), 1.0, dot_color);
            y += step;
        }
        x += step;
    }

    if constructs.is_empty() {
        painter.text(
            canvas_rect.center(),
            Align2::CENTER_CENTER,
            "No constructs yet. Add one from the inspector on the right.",
            FontId::proportional(14.0),
            p.on_surface_variant,
        );
        return actions;
    }

    // Ensure every construct has a position.
    let defaults = default_layout(constructs, paths);
    for construct in constructs {
        if !layout.contains_key(&construct.name) {
            if let Some(position) = defaults.get(&construct.name) {
                layout.insert(construct.name.clone(), *position);
            } else {
                layout.insert(
                    construct.name.clone(),
                    [LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0],
                );
            }
        }
    }

    let scale = (canvas_rect.width() / LOGICAL_WIDTH)
        .min(canvas_rect.height() / LOGICAL_HEIGHT)
        .clamp(0.5, 1.15);
    let origin =
        canvas_rect.center() - Vec2::new(LOGICAL_WIDTH * 0.5 * scale, LOGICAL_HEIGHT * 0.5 * scale);
    let to_screen = |pos: [f32; 2]| -> Pos2 { origin + Vec2::new(pos[0] * scale, pos[1] * scale) };
    let screen_half = Vec2::new(NODE_WIDTH * 0.5 * scale, NODE_HEIGHT * 0.5 * scale);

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

    // Paths are drawn first, nodes on top.
    let pointer = ui.ctx().pointer_hover_pos();
    let mut hovered_path: Option<usize> = None;

    for (path_index, path) in paths.iter().enumerate() {
        let (Some(from), Some(to)) = (index_of(&path.from), index_of(&path.to)) else {
            continue;
        };
        let center_from = centers[from];
        let center_to = centers[to];
        let start = edge_point(center_from, screen_half, center_to);
        let end = edge_point(center_to, screen_half, center_from);
        let selected = selected_path == Some(path_index);
        let color = if selected {
            p.primary
        } else {
            mix(p.on_surface_variant, p.surface, 0.22)
        };
        let width = if selected { 2.6 } else { 1.9 };
        painter.line_segment([start, end], Stroke::new(width, color));
        // Arrow head.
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
        // Value pill at the midpoint.
        if let Some(result) = result {
            if from < result.path_matrix.len() && to < result.path_matrix[from].len() {
                let value = result.path_matrix[from][to];
                if value.abs() > 1e-12 {
                    let midpoint = start + (end - start) * 0.5;
                    let label = format!("{value:.3}");
                    let font = FontId::monospace(12.0);
                    let galley = painter.layout_no_wrap(
                        label.clone(),
                        font.clone(),
                        if selected {
                            p.on_primary_container
                        } else {
                            p.on_surface
                        },
                    );
                    let pill_size = Vec2::new(galley.size().x + 16.0, 22.0);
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
        if let Some(pointer) = pointer {
            if distance_to_segment(pointer, start, end) < 9.0 && !add_path_mode {
                hovered_path = Some(path_index);
            }
        }
    }
    if hovered_path.is_some() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    // Node interactions.
    let mut drag_updates: Vec<(String, [f32; 2])> = Vec::new();
    for (index, construct) in constructs.iter().enumerate() {
        let rect = Rect::from_center_size(centers[index], screen_half * 2.0);
        let node_id = ui.make_persistent_id(("canvas_node", &construct.name));
        let node_response = ui.interact(rect, node_id, Sense::click_and_drag());
        if node_response.hovered() && !node_response.dragged() {
            ui.ctx().set_cursor_icon(if add_path_mode {
                CursorIcon::Crosshair
            } else {
                CursorIcon::Grab
            });
        }
        if node_response.dragged() {
            let delta = node_response.drag_delta() / scale;
            let mut position = layout
                .get(&construct.name)
                .copied()
                .unwrap_or([480.0, 280.0]);
            position[0] = (position[0] + delta.x).clamp(85.0, LOGICAL_WIDTH - 85.0);
            position[1] = (position[1] + delta.y).clamp(55.0, LOGICAL_HEIGHT - 55.0);
            layout.insert(construct.name.clone(), position);
            drag_updates.push((construct.name.clone(), position));
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        if node_response.drag_started() || node_response.clicked() {
            if add_path_mode {
                if node_response.clicked() {
                    actions.push(CanvasAction::ConnectPick(construct.name.clone()));
                }
            } else {
                actions.push(CanvasAction::SelectConstruct(construct.name.clone()));
            }
        }
    }
    for (name, position) in drag_updates {
        actions.push(CanvasAction::Move(name, position));
    }

    // Background click: select a nearby path or clear selection.
    if response.clicked() {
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
                None => actions.push(CanvasAction::ClearSelection),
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

    // Paint nodes and indicator pills.
    for (index, construct) in constructs.iter().enumerate() {
        let center = centers[index];
        let rect = Rect::from_center_size(center, screen_half * 2.0);
        let selected = selected_construct == Some(construct.name.as_str());
        let is_source = connect_from == Some(construct.name.as_str());
        painter.rect_filled(rect, CornerRadius::same(16), p.surface);
        let border_color = if is_source {
            p.secondary
        } else if selected {
            p.primary
        } else {
            p.outline_variant
        };
        let border_width = if selected || is_source { 2.2 } else { 1.0 };
        painter.rect_stroke(
            rect,
            CornerRadius::same(16),
            Stroke::new(border_width, border_color),
            StrokeKind::Inside,
        );
        // Small tonal top strip accent for selected node.
        if selected || is_source {
            painter.circle_filled(
                Pos2::new(rect.left() + 14.0, rect.top() + 16.0),
                3.5,
                if is_source { p.secondary } else { p.primary },
            );
        }
        let name_size = if construct.name.chars().count() > 14 {
            11.5
        } else {
            13.5
        };
        painter.text(
            Pos2::new(
                rect.left() + if selected || is_source { 24.0 } else { 14.0 },
                rect.top() + 18.0,
            ),
            Align2::LEFT_CENTER,
            &construct.name,
            FontId::proportional(name_size),
            p.on_surface,
        );
        let mode_label = match construct.mode {
            pls_core::model::Mode::A => "Reflective",
            pls_core::model::Mode::B => "Formative",
        };
        let count_label = if construct.indicators.len() == 1 {
            "indicator"
        } else {
            "indicators"
        };
        painter.text(
            Pos2::new(rect.left() + 14.0, rect.top() + 40.0),
            Align2::LEFT_CENTER,
            format!(
                "{} {} · {}",
                construct.indicators.len(),
                count_label,
                mode_label
            ),
            FontId::proportional(10.5),
            p.on_surface_variant,
        );
        if let Some(result) = result {
            if let Some(pls_index) = result
                .construct_names
                .iter()
                .position(|n| n == &construct.name)
            {
                let r2 = result.r2[pls_index];
                let label = format!("R² {r2:.2}");
                let galley =
                    painter.layout_no_wrap(label, FontId::monospace(10.5), p.on_primary_container);
                let pill = Rect::from_min_size(
                    Pos2::new(rect.right() - galley.size().x - 20.0, rect.bottom() - 22.0),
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
        // Indicator pills under the node: up to two labels plus an overflow count.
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
            let galley =
                painter.layout_no_wrap(label, FontId::proportional(10.0), p.on_surface_variant);
            let pill_width = galley.size().x + 14.0;
            if pill_x + pill_width > rect.right() + 8.0 && pill_x > rect.left() {
                break;
            }
            let pill = Rect::from_min_size(Pos2::new(pill_x, pill_y), Vec2::new(pill_width, 18.0));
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

    actions
}
