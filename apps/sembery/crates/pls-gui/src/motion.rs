//! Motion system: user-selectable animation levels, intensity and speed,
//! dialog/view tweens, and the Exaggerated-level theme "flipping tiles" sweep.
//!
//! Everything is procedural egui painting. The theme sweep is a single
//! untextured `Mesh` (one draw call) whose grid adapts to screen pixels and
//! the active GUI scale; nothing is loaded from disk.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use eframe::egui::{self, Color32, Id, Mesh, Painter, Pos2, Rect, Shape, Ui};
use serde::{Deserialize, Serialize};

use crate::theme::{Palette, ThemeSet};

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
            AnimationLevel::Minimal => {
                "Quick 50-100 ms fades only; no sliding, scaling or theme sweep."
            }
            AnimationLevel::Balanced => {
                "The default: short fades and slides for buttons, views and dialogs, opening and closing."
            }
            AnimationLevel::Dynamic => {
                "Springier feedback, slightly longer transitions and more pronounced dialog motion."
            }
            AnimationLevel::Exaggerated => {
                "Everything in Dynamic plus stronger feedback and the flipping-tile theme transition."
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

    pub fn easing(self) -> fn(f32) -> f32 {
        match self {
            AnimationLevel::Off | AnimationLevel::Minimal => egui::emath::easing::linear,
            AnimationLevel::Balanced | AnimationLevel::Dynamic => egui::emath::easing::cubic_out,
            AnimationLevel::Exaggerated => egui::emath::easing::exponential_out,
        }
    }

    pub fn show_theme_flip(self) -> bool {
        self == AnimationLevel::Exaggerated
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

/// Active theme-change sweep (Exaggerated level only).
#[derive(Clone, Copy, Debug)]
pub struct ThemeFlip {
    pub from: ThemeSet,
    pub started: f64,
    pub duration: f32,
}

impl ThemeFlip {
    pub fn start(from: ThemeSet, now: f64, level: AnimationLevel, speed: f32) -> Option<Self> {
        if !level.show_theme_flip() || level == AnimationLevel::Off {
            return None;
        }
        let duration = 0.85 / speed.clamp(0.5, 1.5);
        Some(Self {
            from,
            started: now,
            duration,
        })
    }

    pub fn progress(&self, now: f64) -> f32 {
        (((now - self.started) as f32) / self.duration.max(0.1)).clamp(0.0, 1.0)
    }

    pub fn finished(&self, now: f64) -> bool {
        now - self.started >= f64::from(self.duration)
    }
}

fn mix_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}

fn tile_hash(col: usize, row: usize) -> u32 {
    let mut value = (col as u32).wrapping_mul(0x9E37_79B9) ^ (row as u32).wrapping_mul(0x85EB_CA6B);
    value ^= value >> 15;
    value = value.wrapping_mul(0x2C1B_3C6D);
    value ^ (value >> 12)
}

fn old_tile_color(p: &Palette, hash: u32) -> Color32 {
    let colors = [
        p.bg,
        p.surface,
        p.surface_container,
        p.surface_high,
        p.primary_container,
        p.secondary_container,
    ];
    let first = colors[(hash as usize) % colors.len()];
    let second = colors[((hash >> 8) as usize + 1) % colors.len()];
    mix_color(first, second, 0.35)
}

fn new_tile_color(p: &Palette, hash: u32, alpha: u8) -> Color32 {
    let colors = [p.primary, p.secondary, p.primary_container, p.surface_high];
    let base = colors[(hash as usize) % colors.len()];
    Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), alpha)
}

/// Builds the single-mesh overlay for the theme sweep at normalized `progress`.
/// Tiles are triangles in a grid sized from physical screen pixels (logical
/// size times GUI scale) so the effect stays proportionate on high-DPI screens.
pub fn theme_flip_mesh(
    rect: Rect,
    from: ThemeSet,
    to: ThemeSet,
    progress: f32,
    high_contrast: bool,
    pixels_per_point: f32,
) -> Mesh {
    let mut mesh = Mesh::default();
    let progress = progress.clamp(0.0, 1.0);
    if progress >= 1.0 || rect.width() <= 1.0 || rect.height() <= 1.0 {
        return mesh;
    }
    let ppp = pixels_per_point.max(0.5);
    let physical_w = rect.width() * ppp;
    let physical_h = rect.height() * ppp;
    let cols = ((physical_w / 52.0).round() as usize).clamp(10, 46);
    let rows = ((physical_h / 52.0).round() as usize).clamp(8, 34);
    let cell_w = rect.width() / cols as f32;
    let cell_h = rect.height() / rows as f32;
    let old_palette = from.palette(high_contrast);
    let new_palette = to.palette(high_contrast);
    // Wavefront: 62% of the timeline staggers tiles by distance from the
    // top-right corner, each tile then flips for the remaining 38%.
    let stagger_span = 0.62;
    let flip_span = 1.0 - stagger_span;
    mesh.reserve_vertices(cols * rows * 6);
    mesh.reserve_triangles(cols * rows * 2);
    for row in 0..rows {
        for col in 0..cols {
            let nx = (col as f32 + 0.5) / cols as f32;
            let ny = (row as f32 + 0.5) / rows as f32;
            // Start in the top-right corner and sweep diagonally across.
            let distance = ((1.0 - nx) * 0.62 + ny * 0.38).clamp(0.0, 1.0);
            let local = (progress - distance * stagger_span) / flip_span;
            if local >= 1.0 {
                continue;
            }
            let left = rect.left() + col as f32 * cell_w;
            let right = left + cell_w;
            let top = rect.top() + row as f32 * cell_h;
            let bottom = top + cell_h;
            let scale_y = if local <= 0.0 {
                1.0
            } else {
                (1.0 - 2.0 * local).abs().max(0.04)
            };
            let tint_pair = |hash: u32| -> (Color32, Color32) {
                if local < 0.5 {
                    let base = old_tile_color(&old_palette, hash);
                    (base, mix_color(base, Color32::BLACK, 0.07))
                } else {
                    let phase = (local - 0.5) * 2.0;
                    let alpha = (175.0 * (1.0 - phase).powf(1.45)).round().clamp(0.0, 255.0) as u8;
                    let base = new_tile_color(&new_palette, hash, alpha);
                    (mix_color(base, Color32::WHITE, 0.10), base)
                }
            };
            let (top_left, bottom_left) = tint_pair(tile_hash(col, row));
            let (top_right, bottom_right) =
                tint_pair(tile_hash(col.wrapping_add(23), row.wrapping_add(11)));
            let center_y = (top + bottom) * 0.5;
            let half = cell_h * 0.5 * scale_y;
            let y0 = center_y - half;
            let y1 = center_y + half;
            let a = Pos2::new(left, y0);
            let b = Pos2::new(right, y0);
            let c = Pos2::new(right, y1);
            let d = Pos2::new(left, y1);
            if (col + row) % 2 == 0 {
                mesh.colored_vertex(a, top_left);
                mesh.colored_vertex(b, top_left);
                mesh.colored_vertex(c, bottom_left);
                let base = mesh.vertices.len() as u32 - 3;
                mesh.add_triangle(base, base + 1, base + 2);
                mesh.colored_vertex(a, top_right);
                mesh.colored_vertex(c, bottom_right);
                mesh.colored_vertex(d, bottom_right);
                let base = mesh.vertices.len() as u32 - 3;
                mesh.add_triangle(base, base + 1, base + 2);
            } else {
                mesh.colored_vertex(a, top_right);
                mesh.colored_vertex(b, top_right);
                mesh.colored_vertex(d, bottom_right);
                let base = mesh.vertices.len() as u32 - 3;
                mesh.add_triangle(base, base + 1, base + 2);
                mesh.colored_vertex(b, top_left);
                mesh.colored_vertex(c, bottom_left);
                mesh.colored_vertex(d, bottom_left);
                let base = mesh.vertices.len() as u32 - 3;
                mesh.add_triangle(base, base + 1, base + 2);
            }
        }
    }
    mesh
}

/// Paints the flip-tile sweep overlay; returns `true` if more frames are needed.
pub fn paint_theme_flip(
    painter: &Painter,
    rect: Rect,
    from: ThemeSet,
    to: ThemeSet,
    progress: f32,
    high_contrast: bool,
    pixels_per_point: f32,
) -> bool {
    if progress >= 1.0 {
        return false;
    }
    let mesh = theme_flip_mesh(rect, from, to, progress, high_contrast, pixels_per_point);
    if mesh.is_empty() {
        return false;
    }
    painter.add(Shape::mesh(mesh));
    true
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
        assert!(AnimationLevel::Exaggerated.show_theme_flip());
        assert!(!AnimationLevel::Dynamic.show_theme_flip());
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
    fn theme_flip_mesh_spans_then_clears() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(1440.0, 920.0));
        let start = theme_flip_mesh(
            rect,
            ThemeSet::Classic,
            ThemeSet::Nightfall,
            0.0,
            false,
            1.5,
        );
        let mid = theme_flip_mesh(
            rect,
            ThemeSet::Classic,
            ThemeSet::Nightfall,
            0.35,
            false,
            1.5,
        );
        let end = theme_flip_mesh(
            rect,
            ThemeSet::Classic,
            ThemeSet::Nightfall,
            1.0,
            false,
            1.5,
        );
        assert!(!start.is_empty());
        assert!(!mid.is_empty());
        assert!(mid.vertices.len() <= start.vertices.len());
        assert!(end.is_empty());
        // The mesh must be light enough for a single frame.
        assert!(start.vertices.len() <= 46 * 34 * 6);
        // Higher GUI scale changes tile grid density but still fills the screen.
        let scaled = theme_flip_mesh(rect, ThemeSet::Aurora, ThemeSet::Sage, 0.0, true, 2.5);
        assert!(!scaled.is_empty());
    }
    #[test]
    fn theme_flip_starts_only_at_exaggerated_level() {
        let flip = ThemeFlip::start(ThemeSet::Classic, 10.0, AnimationLevel::Exaggerated, 1.0)
            .expect("exaggerated should start a flip");
        assert!((flip.progress(10.0) - 0.0).abs() < 0.001);
        assert!(!flip.finished(10.0));
        assert!(!flip.finished(10.5));
        assert!(flip.finished(11.0));
        assert!(ThemeFlip::start(ThemeSet::Classic, 0.0, AnimationLevel::Dynamic, 1.0).is_none());
        assert!(ThemeFlip::start(ThemeSet::Classic, 0.0, AnimationLevel::Off, 1.0).is_none());
    }
}
