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

/// Blends RGB toward `target` while keeping `base`'s alpha.
fn tint_color(base: Color32, target: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(base.r(), target.r()),
        f(base.g(), target.g()),
        f(base.b(), target.b()),
        base.a(),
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
    if progress <= 0.0 || progress >= 1.0 || rect.width() <= 1.0 || rect.height() <= 1.0 {
        return mesh;
    }
    let ppp = pixels_per_point.max(0.5);
    let physical_w = rect.width() * ppp;
    let physical_h = rect.height() * ppp;
    let cols = ((physical_w / 32.0).round() as usize).clamp(14, 72);
    let rows = ((physical_h / 32.0).round() as usize).clamp(10, 48);
    let cell_w = rect.width() / cols as f32;
    let cell_h = rect.height() / rows as f32;
    let old_palette = from.palette(high_contrast);
    let new_palette = to.palette(high_contrast);
    // Non-blocking wavefront: each small triangle flips in place for only 18%
    // of the timeline; stagger 82% across the diagonal from the top-right
    // corner. Tiles before or after their flip are not drawn, so only a narrow
    // band (roughly a fifth of the screen at any moment) is covered and the
    // interface underneath stays visible and interactive throughout.
    let stagger_span = 0.82;
    let flip_span = 1.0 - stagger_span;
    mesh.reserve_vertices(cols * rows * 6);
    mesh.reserve_triangles(cols * rows * 2);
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
                // Spread from the top-right corner across the window.
                let distance = ((1.0 - nx) * 0.62 + ny * 0.38).clamp(0.0, 1.0);
                let hash = tile_hash(col * 2 + triangle_index, row);
                let jitter = ((hash % 100) as f32 / 100.0 - 0.5) * 0.025;
                let start = (distance * stagger_span + jitter).max(0.0);
                let local = (progress - start) / flip_span;
                if local <= 0.0 || local >= 1.0 {
                    continue;
                }
                let scale_y = (1.0 - 2.0 * local).abs().max(0.045);
                let (base, light, dark) = if local < 0.5 {
                    // Front face: a small patch of the current (outgoing) theme.
                    let base = old_tile_color(&old_palette, hash);
                    (
                        base,
                        tint_color(base, Color32::WHITE, 0.08),
                        tint_color(base, Color32::BLACK, 0.07),
                    )
                } else {
                    // Back face: a small patch of the newly selected theme,
                    // fading out at the end of the flip to settle into the UI.
                    let phase = (local - 0.5) * 2.0;
                    let alpha = if phase <= 0.62 {
                        235
                    } else {
                        (((1.0 - phase) / 0.38) * 235.0).round().clamp(0.0, 235.0) as u8
                    };
                    if alpha == 0 {
                        continue;
                    }
                    let base = new_tile_color(&new_palette, hash, alpha);
                    (
                        base,
                        tint_color(base, Color32::WHITE, 0.16),
                        tint_color(base, Color32::BLACK, 0.08),
                    )
                };
                let center = Pos2::new(cx, cy);
                for vertex in triangle {
                    let flipped = Pos2::new(vertex.x, center.y + (vertex.y - center.y) * scale_y);
                    let color = if vertex.y < cy - 0.5 {
                        light
                    } else if vertex.y > cy + 0.5 {
                        dark
                    } else {
                        base
                    };
                    mesh.colored_vertex(flipped, color);
                }
                let base_index = mesh.vertices.len() as u32 - 3;
                mesh.add_triangle(base_index, base_index + 1, base_index + 2);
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
        let early = theme_flip_mesh(
            rect,
            ThemeSet::Classic,
            ThemeSet::Nightfall,
            0.16,
            false,
            1.5,
        );
        let mid = theme_flip_mesh(
            rect,
            ThemeSet::Classic,
            ThemeSet::Nightfall,
            0.38,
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
        assert!(start.is_empty(), "nothing is drawn before the wave starts");
        assert!(!early.is_empty());
        assert!(!mid.is_empty());
        assert!(end.is_empty(), "nothing is drawn after the wave clears");
        // The mesh must stay light enough for a single draw call per frame.
        assert!(mid.vertices.len() <= 72 * 48 * 6);
        // Only a narrow wavefront band of tiles is emitted, not the full screen.
        assert!(mid.vertices.len() < 72 * 48 * 6 / 2);
        // Higher GUI scale changes tile grid density but still fills the wave.
        let scaled = theme_flip_mesh(rect, ThemeSet::Aurora, ThemeSet::Sage, 0.30, true, 2.5);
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
