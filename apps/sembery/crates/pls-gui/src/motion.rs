//! Motion system: user-selectable animation levels, intensity and speed,
//! dialog/view tweens, and the Exaggerated-level theme "flipping tiles" sweep.
//!
//! Everything is procedural egui painting. The theme sweep is a single
//! untextured `Mesh` (one draw call) whose grid adapts to screen pixels and
//! the active GUI scale; nothing is loaded from disk.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use eframe::egui::{
    self, Color32, Id, Mesh, Painter, Pos2, Rect, Shape, TextureHandle, TextureId, Ui,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnimationLevel {
    Off,
    Minimal,
    #[default]
    Balanced,
    Dynamic,
    Exaggerated,
}

impl AnimationLevel {
    pub const ALL: [AnimationLevel; 5] = [
        AnimationLevel::Off,
        AnimationLevel::Minimal,
        AnimationLevel::Balanced,
        AnimationLevel::Dynamic,
        AnimationLevel::Exaggerated,
    ];

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_lowercase().replace('_', "-").as_str() {
            "off" | "none" => Some(AnimationLevel::Off),
            "minimal" | "subtle" | "min" => Some(AnimationLevel::Minimal),
            "balanced" | "default" | "standard" => Some(AnimationLevel::Balanced),
            "dynamic" | "lively" => Some(AnimationLevel::Dynamic),
            "exaggerated" | "max" | "maximum" | "cinematic" => Some(AnimationLevel::Exaggerated),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AnimationLevel::Off => "Off",
            AnimationLevel::Minimal => "Minimal",
            AnimationLevel::Balanced => "Balanced",
            AnimationLevel::Dynamic => "Dynamic",
            AnimationLevel::Exaggerated => "Exaggerated",
        }
    }

    /// One-line description used by the Settings window.
    pub fn description(self) -> &'static str {
        match self {
            AnimationLevel::Off => "No motion at all. Also honours reduce-motion preferences.",
            AnimationLevel::Minimal => "Quick crossfades only; no sliding, scaling or tile flips.",
            AnimationLevel::Balanced => {
                "The default: short fades and slides for buttons, views and dialogs, opening and closing, plus a quick theme crossfade."
            }
            AnimationLevel::Dynamic => {
                "Springier feedback, slightly longer transitions and a coarse triangle tile-flip theme change."
            }
            AnimationLevel::Exaggerated => {
                "Everything in Dynamic plus the full individual-triangle UI flip theme transition."
            }
        }
    }

    /// Duration for small widget tweens, before the speed multiplier.
    pub fn style_time(self) -> f32 {
        match self {
            AnimationLevel::Off => 0.0,
            AnimationLevel::Minimal => 0.05,
            AnimationLevel::Balanced => 0.11,
            AnimationLevel::Dynamic => 0.17,
            AnimationLevel::Exaggerated => 0.24,
        }
    }

    /// Base open/close duration for dialogs, before the speed multiplier.
    pub fn dialog_seconds(self) -> f32 {
        match self {
            AnimationLevel::Off => 0.0,
            AnimationLevel::Minimal => 0.10,
            AnimationLevel::Balanced => 0.20,
            AnimationLevel::Dynamic => 0.28,
            AnimationLevel::Exaggerated => 0.38,
        }
    }

    /// Base view-change fade duration, before the speed multiplier.
    pub fn view_seconds(self) -> f32 {
        match self {
            AnimationLevel::Off => 0.0,
            AnimationLevel::Minimal => 0.08,
            AnimationLevel::Balanced => 0.16,
            AnimationLevel::Dynamic => 0.24,
            AnimationLevel::Exaggerated => 0.34,
        }
    }

    /// How far things travel or scale, relative to Balanced.
    pub fn amplitude(self) -> f32 {
        match self {
            AnimationLevel::Off => 0.0,
            AnimationLevel::Minimal => 0.35,
            AnimationLevel::Balanced => 1.0,
            AnimationLevel::Dynamic => 1.45,
            AnimationLevel::Exaggerated => 2.0,
        }
    }

    /// Base settle duration for the detached GUI-scale slider island.
    pub fn zoom_release_seconds(self) -> f32 {
        match self {
            AnimationLevel::Off => 0.0,
            AnimationLevel::Minimal => 0.08,
            AnimationLevel::Balanced => 0.16,
            AnimationLevel::Dynamic => 0.20,
            AnimationLevel::Exaggerated => 0.26,
        }
    }

    pub fn easing(self) -> fn(f32) -> f32 {
        match self {
            AnimationLevel::Off | AnimationLevel::Minimal => egui::emath::easing::linear,
            AnimationLevel::Balanced | AnimationLevel::Dynamic => egui::emath::easing::cubic_out,
            AnimationLevel::Exaggerated => egui::emath::easing::exponential_out,
        }
    }
}

static LEVEL: AtomicU8 = AtomicU8::new(2);
static INTENSITY_BITS: AtomicU32 = AtomicU32::new(0x3F80_0000); // 1.0f32
static SPEED_BITS: AtomicU32 = AtomicU32::new(0x3F80_0000); // 1.0f32
static INSTANT: AtomicBool = AtomicBool::new(false);

/// Installs the active motion profile. `instant` is used by screenshot
/// automation so captures are deterministic.
pub fn configure(level: AnimationLevel, intensity: f32, speed: f32, instant: bool) {
    let level_index = AnimationLevel::ALL
        .iter()
        .position(|item| *item == level)
        .unwrap_or(2) as u8;
    LEVEL.store(level_index, Ordering::Relaxed);
    INTENSITY_BITS.store(intensity.clamp(0.5, 1.5).to_bits(), Ordering::Relaxed);
    SPEED_BITS.store(speed.clamp(0.5, 1.5).to_bits(), Ordering::Relaxed);
    INSTANT.store(instant, Ordering::Relaxed);
}

pub fn level() -> AnimationLevel {
    AnimationLevel::ALL
        .get(LEVEL.load(Ordering::Relaxed) as usize)
        .copied()
        .unwrap_or(AnimationLevel::Balanced)
}

pub fn intensity() -> f32 {
    f32::from_bits(INTENSITY_BITS.load(Ordering::Relaxed))
}

pub fn speed() -> f32 {
    f32::from_bits(SPEED_BITS.load(Ordering::Relaxed))
}

/// True when motion should be rendered (level is not Off and not in instant mode).
pub fn active() -> bool {
    level() != AnimationLevel::Off && !INSTANT.load(Ordering::Relaxed)
}

/// Effective duration after applying the user's speed multiplier.
pub fn seconds(base_seconds: f32) -> f32 {
    if !active() {
        0.0
    } else {
        base_seconds / speed().max(0.5)
    }
}

/// Widget-level animation duration (from the level's base timing).
pub fn style_seconds() -> f32 {
    seconds(level().style_time())
}

/// Dialog open/close animation duration.
pub fn dialog_seconds() -> f32 {
    seconds(level().dialog_seconds())
}

/// View transition duration.
pub fn view_seconds() -> f32 {
    seconds(level().view_seconds())
}

/// Travel/scale amplitude multiplier for the current level and intensity.
pub fn travel(points: f32) -> f32 {
    if !active() {
        0.0
    } else {
        points * level().amplitude() * intensity() * 0.5
    }
}

/// Eased 0..1 dialog progress. Keeps returning values while closing so the
/// dialog can animate out, and requests repaint while in flight.
pub fn dialog_progress(ctx: &egui::Context, id: Id, open: bool) -> f32 {
    let seconds = dialog_seconds();
    if seconds <= 0.0 {
        return if open { 1.0 } else { 0.0 };
    }
    ctx.animate_bool_with_time_and_easing(id, open, seconds, level().easing())
}

/// Eased 0..1 bool tween for widgets, using the level's base widget timing.
pub fn tween_bool(ui: &Ui, id: Id, value: bool) -> f32 {
    let seconds = style_seconds();
    if seconds <= 0.0 {
        return if value { 1.0 } else { 0.0 };
    }
    ui.ctx()
        .animate_bool_with_time_and_easing(id, value, seconds, level().easing())
}

/// Visual style of the theme change. Lower animation levels simplify the
/// effect; Exaggerated uses the full fine-grained individual-triangle UI flip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeTransitionKind {
    Crossfade,
    TriangleFlip { cell_px: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeTransitionPlan {
    pub kind: ThemeTransitionKind,
    pub duration: f32,
}

impl ThemeTransitionPlan {
    pub fn progress(&self, started: f64, now: f64) -> f32 {
        (((now - started) as f32) / self.duration.max(0.01)).clamp(0.0, 1.0)
    }

    pub fn finished(&self, started: f64, now: f64) -> bool {
        now - started >= f64::from(self.duration)
    }
}

impl AnimationLevel {
    /// Theme-change effect for this level. Off switches instantly; Minimal and
    /// Balanced crossfade; Dynamic flips coarse triangles; Exaggerated flips
    /// fine individual triangles showing the actual outgoing/incoming UI.
    pub fn theme_transition_plan(self, speed: f32) -> Option<ThemeTransitionPlan> {
        let (kind, base_seconds) = match self {
            AnimationLevel::Off => return None,
            AnimationLevel::Minimal => (ThemeTransitionKind::Crossfade, 0.12),
            AnimationLevel::Balanced => (ThemeTransitionKind::Crossfade, 0.20),
            AnimationLevel::Dynamic => (
                ThemeTransitionKind::TriangleFlip {
                    cell_px: COARSE_FLIP_CELL_PX,
                },
                0.60,
            ),
            AnimationLevel::Exaggerated => (
                ThemeTransitionKind::TriangleFlip {
                    cell_px: FINE_FLIP_CELL_PX,
                },
                0.85,
            ),
        };
        Some(ThemeTransitionPlan {
            kind,
            duration: base_seconds / speed.clamp(0.5, 1.5),
        })
    }
}

pub const FINE_FLIP_CELL_PX: u32 = 32;
pub const COARSE_FLIP_CELL_PX: u32 = 64;

fn tile_hash(col: usize, row: usize) -> u32 {
    let mut value = (col as u32).wrapping_mul(0x9E37_79B9) ^ (row as u32).wrapping_mul(0x85EB_CA6B);
    value ^= value >> 15;
    value = value.wrapping_mul(0x2C1B_3C6D);
    value ^ (value >> 12)
}

fn full_uv() -> Rect {
    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
}

fn flip_grid(rect: Rect, pixels_per_point: f32, cell_px: u32) -> (usize, usize) {
    let ppp = pixels_per_point.max(0.5);
    let physical_w = rect.width() * ppp;
    let physical_h = rect.height() * ppp;
    let cell_px = cell_px.max(8) as f32;
    let cols = ((physical_w / cell_px).round() as usize).clamp(8, 72);
    let rows = ((physical_h / cell_px).round() as usize).clamp(6, 48);
    (cols, rows)
}

fn push_textured_triangle(
    mesh: &mut Mesh,
    triangle: [Pos2; 3],
    rect: Rect,
    y_scale: f32,
    shade: f32,
) {
    let center_y = (triangle[0].y + triangle[1].y + triangle[2].y) / 3.0;
    let gray = (shade.clamp(0.0, 1.0) * 255.0).round() as u8;
    let color = Color32::from_gray(gray);
    let base = mesh.vertices.len() as u32;
    for vertex in triangle {
        let flipped_y = center_y + (vertex.y - center_y) * y_scale;
        let u = ((vertex.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let v = ((vertex.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
        mesh.vertices.push(egui::epaint::Vertex {
            pos: Pos2::new(vertex.x, flipped_y),
            uv: Pos2::new(u, v),
            color,
        });
    }
    mesh.indices.extend_from_slice(&[base, base + 1, base + 2]);
}

/// Two textured meshes that paint the outgoing UI (`old`) and the incoming UI
/// (`new`) during a theme change. Both are single-draw textured meshes.
#[derive(Default)]
pub struct ThemeTransitionMeshes {
    pub old: Mesh,
    pub new: Mesh,
}

impl ThemeTransitionMeshes {
    /// Builds the overlay for `progress` 0..1. For the triangle flip, the old
    /// mesh holds a full old-UI base quad plus the compressed front faces of
    /// triangles currently turning over; the new mesh holds compressed back
    /// faces plus every already-flipped triangle's slice of the new UI so the
    /// pieces glue seamlessly back into the incoming theme.
    pub fn build(
        &mut self,
        rect: Rect,
        plan: ThemeTransitionPlan,
        progress: f32,
        pixels_per_point: f32,
        old_texture: TextureId,
        new_texture: TextureId,
    ) {
        self.old = Mesh::default();
        self.new = Mesh::default();
        self.old.texture_id = old_texture;
        self.new.texture_id = new_texture;
        if rect.width() <= 1.0 || rect.height() <= 1.0 {
            return;
        }
        let progress = progress.clamp(0.0, 1.0);
        match plan.kind {
            ThemeTransitionKind::Crossfade => {
                self.old.add_rect_with_uv(rect, full_uv(), Color32::WHITE);
                let alpha = (progress * 255.0).round() as u8;
                if alpha > 0 {
                    self.new.add_rect_with_uv(
                        rect,
                        full_uv(),
                        Color32::from_rgba_unmultiplied(255, 255, 255, alpha),
                    );
                }
            }
            ThemeTransitionKind::TriangleFlip { cell_px } => {
                let (cols, rows) = flip_grid(rect, pixels_per_point, cell_px);
                let cell_w = rect.width() / cols as f32;
                let cell_h = rect.height() / rows as f32;
                self.old.add_rect_with_uv(rect, full_uv(), Color32::WHITE);
                self.old.reserve_vertices(cols * rows * 3);
                self.new.reserve_vertices(cols * rows * 6);
                self.new.reserve_triangles(cols * rows * 2);
                // Each triangle flips in place for 18% of the timeline; the
                // stagger spreads the flip diagonally from the top-right
                // corner across the other 82%.
                let stagger_span = 0.82_f32;
                let flip_span = 1.0 - stagger_span;
                for row in 0..rows {
                    for col in 0..cols {
                        let left = rect.left() + col as f32 * cell_w;
                        let right = left + cell_w;
                        let top = rect.top() + row as f32 * cell_h;
                        let bottom = top + cell_h;
                        let a = Pos2::new(left, top);
                        let b = Pos2::new(right, top);
                        let c = Pos2::new(right, bottom);
                        let d = Pos2::new(left, bottom);
                        let triangles = if (col + row) % 2 == 0 {
                            [[a, b, c], [a, c, d]]
                        } else {
                            [[a, b, d], [b, c, d]]
                        };
                        for (triangle_index, triangle) in triangles.iter().enumerate() {
                            let cx = (triangle[0].x + triangle[1].x + triangle[2].x) / 3.0;
                            let cy = (triangle[0].y + triangle[1].y + triangle[2].y) / 3.0;
                            let nx = ((cx - rect.left()) / rect.width()).clamp(0.0, 1.0);
                            let ny = ((cy - rect.top()) / rect.height()).clamp(0.0, 1.0);
                            let distance = ((1.0 - nx) * 0.62 + ny * 0.38).clamp(0.0, 1.0);
                            let hash = tile_hash(col * 2 + triangle_index, row);
                            let jitter = ((hash % 100) as f32 / 100.0 - 0.5) * 0.025;
                            // Clamp the jittered start so every triangle starts
                            // before the flip window and therefore finishes by
                            // progress 1.0 (no late dark slivers under a light
                            // theme at the end of the transition).
                            let start = (distance * stagger_span + jitter).clamp(0.0, stagger_span);
                            let local = (progress - start) / flip_span;
                            if local <= 0.0 {
                                // Not started: the old-UI base quad shows through.
                                continue;
                            }
                            if local >= 1.0 {
                                // Finished: glue the new UI slice in place.
                                push_textured_triangle(&mut self.new, *triangle, rect, 1.0, 1.0);
                                continue;
                            }
                            let edge = (1.0 - 2.0 * local).abs();
                            let scale_y = edge.max(0.045);
                            let shade = 0.90 + 0.10 * edge;
                            // Front face = outgoing UI slice while turning away;
                            // back face = incoming UI slice while turning in.
                            if local < 0.5 {
                                push_textured_triangle(
                                    &mut self.old,
                                    *triangle,
                                    rect,
                                    scale_y,
                                    shade,
                                );
                            } else {
                                // Once a tile turns onto its incoming side, lay
                                // the full new-UI slice first so the outgoing
                                // (often dark) base texture can never peek around
                                // the compressed back face as a dark outline or
                                // seam. The compressed face then fades in over it.
                                push_textured_triangle(&mut self.new, *triangle, rect, 1.0, shade);
                                push_textured_triangle(
                                    &mut self.new,
                                    *triangle,
                                    rect,
                                    scale_y,
                                    shade,
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

fn old_ui_cover_mesh(rect: Rect, texture_id: TextureId) -> Mesh {
    let mut mesh = Mesh {
        texture_id,
        ..Default::default()
    };
    mesh.add_rect_with_uv(rect, full_uv(), Color32::WHITE);
    mesh
}

/// Paints the outgoing UI texture full-window. Used on the incoming-theme
/// capture frame so the new theme is never presented before the flip overlay.
pub fn paint_old_ui_cover(painter: &Painter, rect: Rect, old_texture: &TextureHandle) {
    painter.add(Shape::mesh(old_ui_cover_mesh(rect, old_texture.id())));
}

/// Paints the theme-transition overlay for `progress`. Crossfade draws the old
/// UI and blends the new UI on top; the triangle flip draws the textured old
/// base + front faces and the textured new slices as two draw calls.
#[allow(clippy::too_many_arguments)]
pub fn paint_theme_transition(
    painter: &Painter,
    rect: Rect,
    plan: ThemeTransitionPlan,
    progress: f32,
    pixels_per_point: f32,
    old_texture: &TextureHandle,
    new_texture: &TextureHandle,
) {
    let mut meshes = ThemeTransitionMeshes::default();
    meshes.build(
        rect,
        plan,
        progress,
        pixels_per_point,
        old_texture.id(),
        new_texture.id(),
    );
    if !meshes.old.is_empty() {
        painter.add(Shape::mesh(meshes.old));
    }
    if !meshes.new.is_empty() {
        painter.add(Shape::mesh(meshes.new));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_levels_order_and_parsing() {
        assert_eq!(AnimationLevel::default(), AnimationLevel::Balanced);
        assert_eq!(
            AnimationLevel::parse("default"),
            Some(AnimationLevel::Balanced)
        );
        assert_eq!(AnimationLevel::parse("none"), Some(AnimationLevel::Off));
        assert_eq!(
            AnimationLevel::parse("max"),
            Some(AnimationLevel::Exaggerated)
        );
        assert_eq!(AnimationLevel::parse("nope"), None);
        assert_eq!(AnimationLevel::ALL[0], AnimationLevel::Off);
        assert_eq!(
            AnimationLevel::ALL[AnimationLevel::ALL.len() - 1],
            AnimationLevel::Exaggerated
        );
        // Durations increase monotonically across the animated levels.
        let times: Vec<f32> = AnimationLevel::ALL
            .iter()
            .map(|level| level.dialog_seconds())
            .collect();
        assert!(times.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn dialog_progress_honours_instant_profile() {
        let ctx = egui::Context::default();
        configure(AnimationLevel::Off, 1.0, 1.0, false);
        let id = Id::unique("dialog");
        assert_eq!(dialog_progress(&ctx, id, true), 1.0);
        assert_eq!(dialog_progress(&ctx, id, false), 0.0);
        configure(AnimationLevel::Balanced, 1.0, 1.0, false);
        assert_eq!(seconds(0.20), 0.20);
        configure(AnimationLevel::Balanced, 1.0, 2.0, false);
        assert!(seconds(0.20) < 0.20);
        configure(AnimationLevel::Balanced, 1.0, 1.0, true);
        assert_eq!(dialog_progress(&ctx, id, true), 1.0);
        assert_eq!(seconds(0.20), 0.0);
        configure(AnimationLevel::Balanced, 1.0, 1.0, false);
    }

    #[test]
    fn animation_levels_scale_theme_transitions() {
        assert!(AnimationLevel::Off.theme_transition_plan(1.0).is_none());
        assert_eq!(
            AnimationLevel::Minimal
                .theme_transition_plan(1.0)
                .unwrap()
                .kind,
            ThemeTransitionKind::Crossfade
        );
        assert_eq!(
            AnimationLevel::Balanced
                .theme_transition_plan(1.0)
                .unwrap()
                .kind,
            ThemeTransitionKind::Crossfade
        );
        assert_eq!(
            AnimationLevel::Dynamic
                .theme_transition_plan(1.0)
                .unwrap()
                .kind,
            ThemeTransitionKind::TriangleFlip {
                cell_px: COARSE_FLIP_CELL_PX
            }
        );
        assert_eq!(
            AnimationLevel::Exaggerated
                .theme_transition_plan(1.0)
                .unwrap()
                .kind,
            ThemeTransitionKind::TriangleFlip {
                cell_px: FINE_FLIP_CELL_PX
            }
        );
        let base = AnimationLevel::Exaggerated
            .theme_transition_plan(1.0)
            .unwrap();
        let fast = AnimationLevel::Exaggerated
            .theme_transition_plan(1.5)
            .unwrap();
        let slow = AnimationLevel::Exaggerated
            .theme_transition_plan(0.5)
            .unwrap();
        assert!(fast.duration < base.duration);
        assert!(slow.duration > base.duration);
        assert!(!base.finished(10.0, 10.5));
        assert!(base.finished(10.0, 11.0));
        assert!((base.progress(10.0, 10.425) - 0.5).abs() < 0.01);
    }

    #[test]
    fn crossfade_meshes_blend_old_and_new_ui_textures() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0));
        let plan = AnimationLevel::Balanced.theme_transition_plan(1.0).unwrap();
        let old_tex = TextureId::Managed(1);
        let new_tex = TextureId::Managed(2);
        let mut meshes = ThemeTransitionMeshes::default();
        meshes.build(rect, plan, 0.0, 1.0, old_tex, new_tex);
        assert_eq!(meshes.old.texture_id, old_tex);
        assert_eq!(meshes.old.vertices.len(), 4);
        assert!(meshes.new.is_empty(), "new UI starts fully transparent");
        meshes.build(rect, plan, 0.5, 1.0, old_tex, new_tex);
        assert_eq!(meshes.new.texture_id, new_tex);
        assert_eq!(meshes.new.vertices.len(), 4);
        let alpha = meshes.new.vertices[0].color.a();
        assert!((alpha as i32 - 128).abs() <= 2, "alpha was {alpha}");
        meshes.build(rect, plan, 1.0, 1.0, old_tex, new_tex);
        assert_eq!(meshes.new.vertices[0].color.a(), 255);
    }

    #[test]
    fn triangle_flip_meshes_use_textured_ui_slices_and_glue_back() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 920.0));
        let plan = AnimationLevel::Exaggerated
            .theme_transition_plan(1.0)
            .unwrap();
        let old_tex = TextureId::Managed(1);
        let new_tex = TextureId::Managed(2);
        let ppp = 1.5;
        let (cols, rows) = flip_grid(rect, ppp, FINE_FLIP_CELL_PX);
        let mut meshes = ThemeTransitionMeshes::default();

        meshes.build(rect, plan, 0.0, ppp, old_tex, new_tex);
        assert_eq!(meshes.old.texture_id, old_tex);
        assert_eq!(meshes.old.vertices.len(), 4, "progress 0 is the old UI");
        assert!(meshes.new.is_empty());

        let early_progress = 0.16;
        meshes.build(rect, plan, early_progress, ppp, old_tex, new_tex);
        assert_eq!(meshes.new.texture_id, new_tex);
        assert!(
            meshes.old.vertices.len() > 4,
            "front faces are compressed old-UI slices"
        );
        assert!(
            !meshes.new.is_empty(),
            "back faces reveal the new UI as triangles turn over"
        );

        let mid_progress = 0.38;
        meshes.build(rect, plan, mid_progress, ppp, old_tex, new_tex);
        assert!(!meshes.new.is_empty());
        assert!(
            meshes.new.vertices.len() < cols * rows * 12,
            "not every triangle has finished mid-wave"
        );
        // Only the narrow active band contributes compressed old front faces.
        assert!(meshes.old.vertices.len() < 4 + cols * rows * 3);
        for vertex in &meshes.new.vertices {
            assert!(vertex.uv.x >= 0.0 && vertex.uv.x <= 1.0);
            assert!(vertex.uv.y >= 0.0 && vertex.uv.y <= 1.0);
        }

        meshes.build(rect, plan, 1.0, ppp, old_tex, new_tex);
        assert_eq!(meshes.old.vertices.len(), 4, "old base only under new");
        assert_eq!(
            meshes.new.vertices.len(),
            cols * rows * 6,
            "every triangle glues into the seamless new UI"
        );
        assert_eq!(meshes.new.indices.len(), cols * rows * 6);
        // Completed slices keep their exact grid positions and texture UVs.
        let first = &meshes.new.vertices[0];
        let uv0 = Pos2::new(first.pos.x / rect.width(), first.pos.y / rect.height());
        assert!((first.uv.x - uv0.x).abs() < 1e-4);
        assert!((first.uv.y - uv0.y).abs() < 1e-4);
        assert_eq!(first.color, Color32::WHITE);
    }

    #[test]
    fn dark_to_light_flip_has_no_old_theme_outlines_near_the_end() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 920.0));
        let plan = AnimationLevel::Exaggerated
            .theme_transition_plan(1.0)
            .unwrap();
        let old_tex = TextureId::Managed(1);
        let new_tex = TextureId::Managed(2);
        let ppp = 1.5;
        let (cols, rows) = flip_grid(rect, ppp, FINE_FLIP_CELL_PX);
        let mut meshes = ThemeTransitionMeshes::default();
        for progress in [0.92_f32, 0.95, 0.99] {
            meshes.build(rect, plan, progress, ppp, old_tex, new_tex);
            assert_eq!(
                meshes.old.vertices.len(),
                4,
                "no old front faces remain late in the flip ({progress})"
            );
            let new_tris = meshes.new.indices.len() / 3;
            assert!(
                new_tris >= cols * rows * 2,
                "every triangle is covered by incoming UI at {progress} (got {new_tris})"
            );
        }
    }

    #[test]
    fn old_ui_cover_is_opaque_header_to_footer_full_window() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 920.0));
        let texture = TextureId::Managed(7);
        let mesh = old_ui_cover_mesh(rect, texture);
        assert_eq!(mesh.texture_id, texture);
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.indices.len(), 6);
        for vertex in &mesh.vertices {
            assert_eq!(vertex.color, Color32::WHITE, "cover must be fully opaque");
            assert!(rect.contains(vertex.pos));
        }
        assert!(mesh.vertices.iter().any(|v| v.pos == rect.left_top()));
        assert!(mesh.vertices.iter().any(|v| v.pos == rect.right_bottom()));
    }

    #[test]
    fn coarse_dynamic_flip_uses_fewer_triangles_than_exaggerated() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 920.0));
        let old_tex = TextureId::Managed(1);
        let new_tex = TextureId::Managed(2);
        let mut meshes = ThemeTransitionMeshes::default();
        meshes.build(
            rect,
            AnimationLevel::Dynamic.theme_transition_plan(1.0).unwrap(),
            1.0,
            1.5,
            old_tex,
            new_tex,
        );
        let coarse = meshes.new.vertices.len();
        meshes.build(
            rect,
            AnimationLevel::Exaggerated
                .theme_transition_plan(1.0)
                .unwrap(),
            1.0,
            1.5,
            old_tex,
            new_tex,
        );
        let fine = meshes.new.vertices.len();
        assert!(coarse > 0);
        assert!(coarse < fine, "coarse {coarse} vs fine {fine}");
        // Triangle grid also adapts to the normalised rect (no overflow).
        let small = Rect::from_min_size(Pos2::ZERO, egui::vec2(2.0, 2.0));
        meshes.build(
            small,
            AnimationLevel::Exaggerated
                .theme_transition_plan(1.0)
                .unwrap(),
            0.5,
            1.0,
            old_tex,
            new_tex,
        );
        assert!(!meshes.old.is_empty());
    }
}
