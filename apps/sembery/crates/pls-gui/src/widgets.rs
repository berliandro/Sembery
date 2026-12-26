//! Reusable Material 3 styled widgets and hand-drawn line icons.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Id, Margin, Pos2, Rect, Response,
    RichText, Role, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
};

use crate::theme::{Palette, ThemeSet};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Overview,
    Data,
    Model,
    Results,
    Report,
    Play,
    Open,
    Plus,
    Trash,
    Connect,
    Refresh,
    Check,
    Close,
    Info,
    Warning,
    Download,
    Chart,
    Sparkle,
    Sliders,
    Undo,
    Redo,
    Copy,
    Paste,
    Help,
    ZoomIn,
    ZoomOut,
    Fit,
    Gear,
    Palette,
    Speaker,
    Globe,
    Monitor,
    Keyboard,
    Search,
    Save,
    Columns,
    Sort,
    Group,
    More,
    Eye,
}

/// Standard control height shared by toolbar buttons, icon buttons, popup
/// triggers and search fields.
pub const CONTROL_HEIGHT: f32 = 36.0;

pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32, width: f32) {
    let w = rect.width();
    let h = rect.height();
    let sw = Stroke::new(width, color);
    let p = |x: f32, y: f32| Pos2::new(rect.left() + x * w, rect.top() + y * h);
    let line = |a: Pos2, b: Pos2| {
        painter.line_segment([a, b], sw);
    };
    let square = |x: f32, y: f32, s: f32| {
        painter.rect_stroke(
            Rect::from_min_size(p(x, y), Vec2::new(s * w, s * h)),
            CornerRadius::same(2),
            sw,
            StrokeKind::Inside,
        );
    };
    let dot = |x: f32, y: f32, r: f32| {
        painter.circle_filled(p(x, y), r * w, color);
    };
    match icon {
        Icon::Overview => {
            square(0.12, 0.12, 0.32);
            square(0.56, 0.12, 0.32);
            square(0.12, 0.56, 0.32);
            square(0.56, 0.56, 0.32);
        }
        Icon::Data => {
            painter.rect_stroke(
                Rect::from_min_max(p(0.12, 0.14), p(0.88, 0.86)),
                CornerRadius::same(2),
                sw,
                StrokeKind::Inside,
            );
            line(p(0.12, 0.38), p(0.88, 0.38));
            line(p(0.38, 0.38), p(0.38, 0.86));
            line(p(0.64, 0.38), p(0.64, 0.86));
            line(p(0.12, 0.62), p(0.88, 0.62));
        }
        Icon::Model => {
            painter.circle_stroke(p(0.22, 0.5), 0.09 * w, sw);
            painter.circle_stroke(p(0.78, 0.24), 0.09 * w, sw);
            painter.circle_stroke(p(0.78, 0.76), 0.09 * w, sw);
            line(p(0.3, 0.46), p(0.7, 0.28));
            line(p(0.3, 0.54), p(0.7, 0.72));
        }
        Icon::Results => {
            let bar = |x: f32, top: f32| {
                painter.rect_filled(
                    Rect::from_min_max(p(x, top), p(x + 0.13, 0.84)),
                    CornerRadius::same(2),
                    color,
                );
            };
            bar(0.2, 0.58);
            bar(0.44, 0.36);
            bar(0.68, 0.2);
            line(p(0.12, 0.88), p(0.88, 0.88));
        }
        Icon::Report => {
            painter.rect_stroke(
                Rect::from_min_max(p(0.2, 0.1), p(0.8, 0.9)),
                CornerRadius::same(2),
                sw,
                StrokeKind::Inside,
            );
            line(p(0.32, 0.32), p(0.68, 0.32));
            line(p(0.32, 0.5), p(0.68, 0.5));
            line(p(0.32, 0.68), p(0.58, 0.68));
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![p(0.3, 0.2), p(0.82, 0.5), p(0.3, 0.8)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Open => {
            painter.line(
                vec![
                    p(0.12, 0.78),
                    p(0.12, 0.26),
                    p(0.4, 0.26),
                    p(0.5, 0.38),
                    p(0.88, 0.38),
                    p(0.88, 0.78),
                    p(0.12, 0.78),
                ],
                sw,
            );
        }
        Icon::Plus => {
            line(p(0.5, 0.2), p(0.5, 0.8));
            line(p(0.2, 0.5), p(0.8, 0.5));
        }
        Icon::Trash => {
            line(p(0.18, 0.28), p(0.82, 0.28));
            painter.line(
                vec![p(0.4, 0.28), p(0.4, 0.16), p(0.6, 0.16), p(0.6, 0.28)],
                sw,
            );
            painter.line(
                vec![p(0.26, 0.28), p(0.3, 0.84), p(0.7, 0.84), p(0.74, 0.28)],
                sw,
            );
            line(p(0.42, 0.42), p(0.42, 0.72));
            line(p(0.58, 0.42), p(0.58, 0.72));
        }
        Icon::Connect => {
            painter.circle_stroke(p(0.2, 0.5), 0.09 * w, sw);
            painter.circle_stroke(p(0.8, 0.5), 0.09 * w, sw);
            line(p(0.29, 0.5), p(0.68, 0.5));
            line(p(0.68, 0.5), p(0.58, 0.41));
            line(p(0.68, 0.5), p(0.58, 0.59));
        }
        Icon::Refresh => {
            let points: Vec<Pos2> = (0..=26)
                .map(|i| {
                    let angle = -2.4 + 4.2 * i as f32 / 26.0;
                    p(0.5 + 0.3 * angle.cos(), 0.5 + 0.3 * angle.sin())
                })
                .collect();
            painter.line(points.clone(), sw);
            let last = *points.last().unwrap_or(&p(0.5, 0.5));
            line(last, last + Vec2::new(0.02 * w, -0.16 * h));
            line(last, last + Vec2::new(-0.16 * w, -0.04 * h));
        }
        Icon::Check => {
            painter.line(vec![p(0.2, 0.52), p(0.42, 0.74), p(0.82, 0.28)], sw);
        }
        Icon::Close => {
            line(p(0.22, 0.22), p(0.78, 0.78));
            line(p(0.78, 0.22), p(0.22, 0.78));
        }
        Icon::Info => {
            painter.circle_stroke(p(0.5, 0.5), 0.34 * w, sw);
            line(p(0.5, 0.44), p(0.5, 0.7));
            dot(0.5, 0.3, 0.055);
        }
        Icon::Warning => {
            painter.line(
                vec![p(0.5, 0.12), p(0.92, 0.86), p(0.08, 0.86), p(0.5, 0.12)],
                sw,
            );
            line(p(0.5, 0.38), p(0.5, 0.62));
            dot(0.5, 0.74, 0.045);
        }
        Icon::Download => {
            line(p(0.5, 0.14), p(0.5, 0.64));
            line(p(0.5, 0.64), p(0.34, 0.48));
            line(p(0.5, 0.64), p(0.66, 0.48));
            line(p(0.2, 0.86), p(0.8, 0.86));
        }
        Icon::Chart => {
            painter.line(
                vec![p(0.12, 0.72), p(0.34, 0.46), p(0.54, 0.6), p(0.86, 0.24)],
                sw,
            );
            line(p(0.12, 0.88), p(0.88, 0.88));
        }
        Icon::Sparkle => {
            painter.add(Shape::convex_polygon(
                vec![
                    p(0.5, 0.08),
                    p(0.59, 0.41),
                    p(0.92, 0.5),
                    p(0.59, 0.59),
                    p(0.5, 0.92),
                    p(0.41, 0.59),
                    p(0.08, 0.5),
                    p(0.41, 0.41),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Sliders => {
            for (y, _knob) in [(0.28, 0.38), (0.5, 0.66), (0.72, 0.46)] {
                line(p(0.12, y), p(0.88, y));
            }
            for (y, knob) in [(0.28, 0.38), (0.5, 0.66), (0.72, 0.46)] {
                painter.circle_filled(p(knob, y), 0.085 * w, color);
            }
        }
        Icon::Undo => {
            let points: Vec<Pos2> = (0..=24)
                .map(|i| {
                    let angle = 0.4 + 3.9 * i as f32 / 24.0;
                    p(0.56 + 0.27 * angle.cos(), 0.58 + 0.27 * angle.sin())
                })
                .collect();
            painter.line(points.clone(), sw);
            let first = *points.first().unwrap_or(&p(0.5, 0.5));
            line(first, first + Vec2::new(-0.02 * w, -0.17 * h));
            line(first, first + Vec2::new(0.16 * w, -0.04 * h));
        }
        Icon::Redo => {
            let points: Vec<Pos2> = (0..=24)
                .map(|i| {
                    let angle = std::f32::consts::PI - 0.4 - 3.9 * i as f32 / 24.0;
                    p(0.44 + 0.27 * angle.cos(), 0.58 + 0.27 * angle.sin())
                })
                .collect();
            painter.line(points.clone(), sw);
            let first = *points.first().unwrap_or(&p(0.5, 0.5));
            line(first, first + Vec2::new(0.02 * w, -0.17 * h));
            line(first, first + Vec2::new(-0.16 * w, -0.04 * h));
        }
        Icon::Copy => {
            painter.rect_stroke(
                Rect::from_min_max(p(0.16, 0.12), p(0.62, 0.62)),
                CornerRadius::same(2),
                sw,
                StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_min_max(p(0.38, 0.36), p(0.84, 0.86)),
                CornerRadius::same(2),
                sw,
                StrokeKind::Inside,
            );
        }
        Icon::Paste => {
            painter.rect_stroke(
                Rect::from_min_max(p(0.18, 0.22), p(0.82, 0.88)),
                CornerRadius::same(2),
                sw,
                StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_min_max(p(0.36, 0.1), p(0.64, 0.28)),
                CornerRadius::same(2),
                sw,
                StrokeKind::Inside,
            );
            line(p(0.32, 0.5), p(0.68, 0.5));
            line(p(0.32, 0.66), p(0.6, 0.66));
        }
        Icon::Help => {
            painter.circle_stroke(p(0.5, 0.5), 0.34 * w, sw);
            let points: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let angle = -2.3 + 3.4 * i as f32 / 10.0;
                    p(0.5 + 0.13 * angle.cos(), 0.4 + 0.13 * angle.sin())
                })
                .collect();
            painter.line(points, sw);
            line(p(0.5, 0.53), p(0.5, 0.62));
            dot(0.5, 0.73, 0.05);
        }
        Icon::Gear => {
            painter.circle_stroke(p(0.5, 0.5), 0.16 * w, sw);
            for index in 0..8 {
                let angle = index as f32 * std::f32::consts::TAU / 8.0;
                let inner = p(0.5 + 0.25 * angle.cos(), 0.5 + 0.25 * angle.sin());
                let outer = p(0.5 + 0.38 * angle.cos(), 0.5 + 0.38 * angle.sin());
                line(inner, outer);
            }
        }
        Icon::Palette => {
            painter.rect_stroke(
                Rect::from_min_max(p(0.12, 0.16), p(0.88, 0.84)),
                CornerRadius::same(4),
                sw,
                StrokeKind::Inside,
            );
            dot(0.34, 0.38, 0.06);
            dot(0.62, 0.38, 0.06);
            dot(0.34, 0.63, 0.06);
            dot(0.62, 0.63, 0.06);
        }
        Icon::Speaker => {
            painter.line(
                vec![
                    p(0.14, 0.4),
                    p(0.3, 0.4),
                    p(0.5, 0.22),
                    p(0.5, 0.78),
                    p(0.3, 0.6),
                    p(0.14, 0.6),
                    p(0.14, 0.4),
                ],
                sw,
            );
            let arc: Vec<Pos2> = (0..=10)
                .map(|index| {
                    let angle = -0.9 + 1.8 * index as f32 / 10.0;
                    p(0.55 + 0.26 * angle.cos(), 0.5 + 0.26 * angle.sin())
                })
                .collect();
            painter.line(arc, sw);
        }
        Icon::Globe => {
            painter.circle_stroke(p(0.5, 0.5), 0.36 * w, sw);
            line(p(0.14, 0.5), p(0.86, 0.5));
            let left: Vec<Pos2> = (0..=20)
                .map(|index| {
                    let t = index as f32 / 20.0;
                    p(
                        0.5 - 0.16 * (std::f32::consts::PI * t).sin(),
                        0.14 + 0.72 * t,
                    )
                })
                .collect();
            painter.line(left, sw);
            let right: Vec<Pos2> = (0..=20)
                .map(|index| {
                    let t = index as f32 / 20.0;
                    p(
                        0.5 + 0.16 * (std::f32::consts::PI * t).sin(),
                        0.14 + 0.72 * t,
                    )
                })
                .collect();
            painter.line(right, sw);
        }
        Icon::Monitor => {
            painter.rect_stroke(
                Rect::from_min_max(p(0.12, 0.18), p(0.88, 0.68)),
                CornerRadius::same(2),
                sw,
                StrokeKind::Inside,
            );
            line(p(0.5, 0.68), p(0.5, 0.84));
            line(p(0.32, 0.84), p(0.68, 0.84));
        }
        Icon::Keyboard => {
            painter.rect_stroke(
                Rect::from_min_max(p(0.1, 0.26), p(0.9, 0.74)),
                CornerRadius::same(2),
                sw,
                StrokeKind::Inside,
            );
            for x in [0.24, 0.38, 0.52, 0.66] {
                dot(x, 0.44, 0.035);
            }
            line(p(0.28, 0.6), p(0.72, 0.6));
        }
        Icon::Search => {
            painter.circle_stroke(p(0.43, 0.43), 0.24 * w, sw);
            line(p(0.61, 0.61), p(0.85, 0.85));
        }
        Icon::Save => {
            painter.line(
                vec![
                    p(0.16, 0.84),
                    p(0.16, 0.16),
                    p(0.68, 0.16),
                    p(0.84, 0.32),
                    p(0.84, 0.84),
                    p(0.16, 0.84),
                ],
                sw,
            );
            painter.rect_stroke(
                Rect::from_min_max(p(0.32, 0.16), p(0.62, 0.38)),
                CornerRadius::same(1),
                sw,
                StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_min_max(p(0.28, 0.56), p(0.72, 0.84)),
                CornerRadius::same(1),
                sw,
                StrokeKind::Inside,
            );
        }
        Icon::Columns => {
            for x in [0.16, 0.44, 0.72] {
                painter.rect_stroke(
                    Rect::from_min_max(p(x, 0.16), p(x + 0.16, 0.84)),
                    CornerRadius::same(1),
                    sw,
                    StrokeKind::Inside,
                );
            }
        }
        Icon::Sort => {
            line(p(0.3, 0.16), p(0.3, 0.84));
            line(p(0.18, 0.3), p(0.3, 0.16));
            line(p(0.42, 0.3), p(0.3, 0.16));
            line(p(0.7, 0.84), p(0.7, 0.16));
            line(p(0.58, 0.7), p(0.7, 0.84));
            line(p(0.82, 0.7), p(0.7, 0.84));
        }
        Icon::Group => {
            for y in [0.24, 0.5, 0.76] {
                painter.rect_filled(
                    Rect::from_min_max(p(0.16, y - 0.055), p(0.34, y + 0.055)),
                    CornerRadius::same(1),
                    color,
                );
                line(p(0.46, y), p(0.86, y));
            }
        }
        Icon::More => {
            dot(0.22, 0.5, 0.085);
            dot(0.5, 0.5, 0.085);
            dot(0.78, 0.5, 0.085);
        }
        Icon::Eye => {
            let upper: Vec<Pos2> = (0..=16)
                .map(|index| {
                    let t = index as f32 / 16.0;
                    p(
                        0.08 + 0.84 * t,
                        0.5 - 0.26 * (std::f32::consts::PI * t).sin(),
                    )
                })
                .collect();
            let lower: Vec<Pos2> = (0..=16)
                .map(|index| {
                    let t = index as f32 / 16.0;
                    p(
                        0.08 + 0.84 * t,
                        0.5 + 0.26 * (std::f32::consts::PI * t).sin(),
                    )
                })
                .collect();
            painter.line(upper, sw);
            painter.line(lower, sw);
            painter.circle_stroke(p(0.5, 0.5), 0.12 * w, sw);
            painter.circle_filled(p(0.5, 0.5), 0.055 * w, color);
        }
        Icon::ZoomIn | Icon::ZoomOut | Icon::Fit => {
            if icon == Icon::Fit {
                for (cx, cy, dx, dy) in [
                    (0.16, 0.16, 0.16, 0.16),
                    (0.84, 0.16, -0.16, 0.16),
                    (0.16, 0.84, 0.16, -0.16),
                    (0.84, 0.84, -0.16, -0.16),
                ] {
                    line(p(cx, cy), p(cx + dx, cy));
                    line(p(cx, cy), p(cx, cy + dy));
                }
            } else {
                painter.circle_stroke(p(0.44, 0.44), 0.24 * w, sw);
                line(p(0.62, 0.62), p(0.84, 0.84));
                line(p(0.32, 0.44), p(0.56, 0.44));
                if icon == Icon::ZoomIn {
                    line(p(0.44, 0.32), p(0.44, 0.56));
                }
            }
        }
    }
}

/// Deterministic procedural matte grain (no image assets): sparse light and
/// dark micro-dots seeded from grid coordinates. Used by matte theme sets.
pub fn paint_matte_texture(painter: &egui::Painter, rect: Rect, p: &Palette, strength: f32) {
    if !p.texture || rect.width() < 4.0 || rect.height() < 4.0 {
        return;
    }
    let step = if rect.width() * rect.height() > 400_000.0 {
        19.0
    } else {
        14.0
    };
    let mut row = 0u32;
    let mut y = rect.top();
    while y < rect.bottom() {
        let mut col = 0u32;
        let mut x = rect.left();
        while x < rect.right() {
            let mut h = row
                .wrapping_mul(0x9E37_79B1)
                .wrapping_add(col.wrapping_mul(0x85EB_CA77));
            h ^= h >> 13;
            h = h.wrapping_mul(0xC2B2_AE3D);
            h ^= h >> 16;
            let r1 = (h & 0xFF) as f32 / 255.0;
            let r2 = ((h >> 8) & 0xFF) as f32 / 255.0;
            let light = (h >> 16) & 1 == 0;
            let alpha = ((if light { 16.0 } else { 20.0 }) * strength).clamp(0.0, 60.0) as u8;
            if alpha > 0 {
                let base = if light {
                    Color32::from_rgb(0xFF, 0xFF, 0xFF)
                } else {
                    Color32::from_rgb(0x00, 0x00, 0x00)
                };
                painter.circle_filled(
                    Pos2::new(x + r1 * step, y + r2 * step),
                    if light { 0.9 } else { 1.1 },
                    Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), alpha),
                );
            }
            x += step;
            col += 1;
        }
        y += step;
        row += 1;
    }
}

/// Lightweight hover/press tween respecting the Style animation time (0 = off).
pub fn animate_bool(ui: &Ui, id: egui::Id, value: bool) -> f32 {
    crate::motion::tween_bool(ui, id, value)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}

pub fn card(p: &Palette) -> egui::Frame {
    egui::Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.outline_variant))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(20))
        .shadow(p.card_shadow())
}

pub fn soft_card(p: &Palette) -> egui::Frame {
    egui::Frame::NONE
        .fill(p.surface_container)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(16))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Tonal,
    Outlined,
    Danger,
}

fn button_impl(
    ui: &mut Ui,
    p: &Palette,
    icon: Option<Icon>,
    label: &str,
    style: ButtonStyle,
    enabled: bool,
    height: f32,
) -> Response {
    let font = FontId::proportional(14.0);
    let text_width = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), p.on_surface)
        .size()
        .x;
    let width = text_width + if icon.is_some() { 48.0 } else { 32.0 };
    let size = Vec2::new(width.max(64.0), height);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let hover_t = if enabled {
        animate_bool(ui, response.id.with("hover"), response.hovered())
    } else {
        0.0
    };
    let pressed = enabled && response.is_pointer_button_down_on();
    let (fill, border, text_color, icon_color) = match style {
        ButtonStyle::Primary => {
            let fill = if pressed {
                p.primary_pressed
            } else {
                mix(p.primary, p.primary_hover, hover_t)
            };
            (fill, Stroke::NONE, p.on_primary, p.on_primary)
        }
        ButtonStyle::Tonal => {
            let mut fill = mix(p.primary_container, p.primary, 0.13 * hover_t);
            if pressed {
                fill = mix(fill, p.primary, 0.1);
            }
            (
                fill,
                Stroke::NONE,
                p.on_primary_container,
                p.on_primary_container,
            )
        }
        ButtonStyle::Outlined => {
            let fill = mix(p.surface, p.surface_high, hover_t);
            let border = Stroke::new(
                if response.has_focus() {
                    1.8
                } else {
                    1.0 + (0.35 + 0.25 * crate::motion::level().amplitude()) * hover_t
                },
                mix(
                    p.outline,
                    p.primary,
                    if response.has_focus() { 1.0 } else { hover_t },
                ),
            );
            (fill, border, p.on_surface, p.on_surface)
        }
        ButtonStyle::Danger => {
            let fill = mix(p.error_container, p.error, 0.14 * hover_t);
            (
                fill,
                Stroke::NONE,
                p.on_error_container,
                p.on_error_container,
            )
        }
    };
    let press_offset = if pressed {
        if crate::motion::active() {
            1.0 + (crate::motion::level().amplitude() - 0.4).max(0.0) * crate::motion::intensity()
        } else {
            1.0
        }
    } else {
        0.0
    };
    let rect = rect.translate(Vec2::new(0.0, press_offset));
    if !enabled {
        let faded = mix(fill, p.surface, 0.55);
        let faded_text = mix(text_color, p.surface, 0.45);
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(12), faded);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            font.clone(),
            faded_text,
        );
        response.widget_info(|| WidgetInfo::labeled(Role::Button, false, label));
        return response;
    }
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(12), fill);
    if border != Stroke::NONE {
        painter.rect_stroke(rect, CornerRadius::same(12), border, StrokeKind::Inside);
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(14),
            Stroke::new(1.5, p.primary),
            StrokeKind::Outside,
        );
    }
    if let Some(icon) = icon {
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 8.0 + 12.0, rect.center().y),
            Vec2::splat(17.0),
        );
        paint_icon(painter, icon_rect, icon, icon_color, 1.7);
        painter.text(
            Pos2::new(rect.left() + 38.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            font,
            text_color,
        );
    } else {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            font,
            text_color,
        );
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    if response.clicked() {
        crate::sounds::play_tap();
    }
    response
}

pub fn primary_button_icon(ui: &mut Ui, p: &Palette, icon: Icon, label: &str) -> Response {
    button_impl(
        ui,
        p,
        Some(icon),
        label,
        ButtonStyle::Primary,
        true,
        CONTROL_HEIGHT,
    )
}

pub fn tonal_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    button_impl(ui, p, None, label, ButtonStyle::Tonal, true, CONTROL_HEIGHT)
}

pub fn tonal_button_icon(ui: &mut Ui, p: &Palette, icon: Icon, label: &str) -> Response {
    button_impl(
        ui,
        p,
        Some(icon),
        label,
        ButtonStyle::Tonal,
        true,
        CONTROL_HEIGHT,
    )
}

pub fn outlined_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    button_impl(
        ui,
        p,
        None,
        label,
        ButtonStyle::Outlined,
        true,
        CONTROL_HEIGHT,
    )
}

pub fn outlined_button_icon(ui: &mut Ui, p: &Palette, icon: Icon, label: &str) -> Response {
    button_impl(
        ui,
        p,
        Some(icon),
        label,
        ButtonStyle::Outlined,
        true,
        CONTROL_HEIGHT,
    )
}

pub fn danger_button(ui: &mut Ui, p: &Palette, icon: Option<Icon>, label: &str) -> Response {
    button_impl(
        ui,
        p,
        icon,
        label,
        ButtonStyle::Danger,
        true,
        CONTROL_HEIGHT,
    )
}

pub fn disabled_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    button_impl(
        ui,
        p,
        None,
        label,
        ButtonStyle::Outlined,
        false,
        CONTROL_HEIGHT,
    )
}

/// Subtle vertical rule for separating logical toolbar groups.
pub fn toolbar_divider(ui: &mut Ui, p: &Palette) {
    ui.add_space(2.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, 22.0), Sense::hover());
    ui.painter().line_segment(
        [rect.center_top(), rect.center_bottom()],
        Stroke::new(1.0, p.outline_variant),
    );
    ui.add_space(2.0);
}

/// Frame used for all toolbar and overflow popovers.
pub fn popup_frame(p: &Palette) -> egui::Frame {
    egui::Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.outline_variant))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(8))
        .shadow(p.card_shadow())
}

/// Toolbar popover trigger: a 36px pill with optional leading icon and a
/// trailing chevron. Callers attach an `egui::Popup` to the returned response.
pub fn toolbar_popup_button(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    icon: Option<Icon>,
    active: bool,
    tooltip: impl Into<String>,
) -> Response {
    let tooltip: String = tooltip.into();
    let font = FontId::proportional(13.5);
    let text_width = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), p.on_surface)
        .size()
        .x;
    let leading = if icon.is_some() { 22.0 } else { 0.0 };
    let width = (text_width + 18.0 + leading + 22.0).max(64.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, CONTROL_HEIGHT), Sense::click());
    let popup_id = egui::Popup::default_response_id(&response);
    let is_open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    let hover_t = animate_bool(ui, response.id.with("popup_btn_hover"), response.hovered());
    if response.hovered() || is_open {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let fill = if active {
        mix(p.primary_container, p.primary, 0.10 * hover_t)
    } else {
        mix(
            p.surface,
            p.surface_high,
            hover_t.max(if is_open { 1.0 } else { 0.0 }),
        )
    };
    let border = if active || is_open || response.has_focus() {
        p.primary
    } else {
        mix(p.outline_variant, p.outline, hover_t)
    };
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(10), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(
            if active || is_open || response.has_focus() {
                1.4
            } else {
                1.0
            },
            border,
        ),
        StrokeKind::Inside,
    );
    let text_color = if active {
        p.on_primary_container
    } else {
        p.on_surface
    };
    let mut text_left = rect.left() + 11.0;
    if let Some(icon) = icon {
        paint_icon(
            &painter,
            Rect::from_center_size(
                Pos2::new(rect.left() + 20.0, rect.center().y),
                Vec2::splat(16.0),
            ),
            icon,
            if active {
                p.primary
            } else {
                p.on_surface_variant
            },
            1.7,
        );
        text_left += leading;
    }
    painter.text(
        Pos2::new(text_left, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        text_color,
    );
    let cx = rect.right() - 14.0;
    let cy = rect.center().y;
    let direction = if is_open { -1.0 } else { 1.0 };
    painter.line_segment(
        [
            Pos2::new(cx - 4.5, cy - 2.0 * direction),
            Pos2::new(cx, cy + 2.5 * direction),
        ],
        Stroke::new(1.5, p.on_surface_variant),
    );
    painter.line_segment(
        [
            Pos2::new(cx, cy + 2.5 * direction),
            Pos2::new(cx + 4.5, cy - 2.0 * direction),
        ],
        Stroke::new(1.5, p.on_surface_variant),
    );
    let response = if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    };
    // (tooltip is owned so callers can pass formatted strings)
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    if response.clicked() {
        crate::sounds::play_tap();
    }
    response
}

/// Icon-only toggle button (36px) with a pressed/active state and tooltip.
pub fn toolbar_toggle_button(
    ui: &mut Ui,
    p: &Palette,
    icon: Icon,
    tooltip: &str,
    active: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(CONTROL_HEIGHT), Sense::click());
    let hover_t = animate_bool(
        ui,
        response.id.with("toolbar_toggle_hover"),
        response.hovered(),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let painter = ui.painter().clone();
    if active || hover_t > 0.01 {
        let fill = if active {
            mix(p.primary_container, p.primary, 0.10 * hover_t)
        } else {
            mix(p.surface, p.surface_high, hover_t)
        };
        painter.rect_filled(
            rect,
            CornerRadius::same(10),
            if active && hover_t <= 0.01 {
                fill
            } else {
                Color32::from_rgba_unmultiplied(
                    fill.r(),
                    fill.g(),
                    fill.b(),
                    if active { 255 } else { (hover_t * 255.0) as u8 },
                )
            },
        );
    }
    if active || response.has_focus() {
        painter.rect_stroke(
            rect,
            CornerRadius::same(10),
            Stroke::new(
                if response.has_focus() { 1.6 } else { 1.2 },
                if active { p.primary } else { p.outline_variant },
            ),
            StrokeKind::Inside,
        );
    }
    paint_icon(
        &painter,
        Rect::from_center_size(rect.center(), Vec2::splat(18.0)),
        icon,
        if active {
            p.primary
        } else {
            p.on_surface_variant
        },
        1.7,
    );
    let response = response.on_hover_text(tooltip);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, tooltip));
    if response.clicked() {
        crate::sounds::play_tap();
    }
    response
}

/// Small non-interactive hint icon; shows `tooltip` on hover so gesture and
/// copy hints stay discoverable without occupying a permanent line.
pub fn hint_icon(ui: &mut Ui, p: &Palette, tooltip: impl Into<String>) -> Response {
    let tooltip: String = tooltip.into();
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
    let color = if response.hovered() {
        p.primary
    } else {
        p.on_surface_variant
    };
    paint_icon(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(15.0)),
        Icon::Info,
        color,
        1.6,
    );
    let response = response.on_hover_text(tooltip.as_str());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, tooltip.clone()));
    response
}

/// Rounded 36px search/filter field with leading search icon and clear button.
/// Returns the inner `TextEdit` response (changed/focused state).
pub fn search_field(
    ui: &mut Ui,
    p: &Palette,
    id_salt: &str,
    value: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, CONTROL_HEIGHT), Sense::hover());
    let text_id = ui.make_persistent_id(("search_text", &id_salt));
    let focused = ui.memory(|memory| memory.has_focus(text_id));
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(10), p.input_bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(
            if focused { 1.5 } else { 1.0 },
            if focused {
                p.primary
            } else {
                p.outline_variant
            },
        ),
        StrokeKind::Inside,
    );
    paint_icon(
        &painter,
        Rect::from_center_size(
            Pos2::new(rect.left() + 17.0, rect.center().y),
            Vec2::splat(15.0),
        ),
        Icon::Search,
        p.on_surface_variant,
        1.6,
    );
    let has_value = !value.is_empty();
    let text_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 32.0, rect.top()),
        Pos2::new(
            rect.right() - if has_value { 30.0 } else { 8.0 },
            rect.bottom(),
        ),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(text_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let response = child.add(
        egui::TextEdit::singleline(value)
            .id(text_id)
            .frame(egui::Frame::NONE)
            .desired_width(f32::INFINITY)
            .font(FontId::proportional(13.0))
            .text_color(p.on_surface)
            .margin(Margin::symmetric(0, 6))
            .hint_text(RichText::new(hint).size(13.0).color(p.on_surface_variant)),
    );
    if has_value {
        let clear_rect = Rect::from_center_size(
            Pos2::new(rect.right() - 16.0, rect.center().y),
            Vec2::splat(20.0),
        );
        let clear_response = ui.interact(
            clear_rect,
            ui.make_persistent_id(("search_clear", &id_salt)),
            Sense::click(),
        );
        if clear_response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            painter.circle_filled(clear_rect.center(), 9.0, p.surface_container);
        }
        paint_icon(
            &painter,
            Rect::from_center_size(clear_rect.center(), Vec2::splat(11.0)),
            Icon::Close,
            if clear_response.hovered() {
                p.on_surface
            } else {
                p.on_surface_variant
            },
            1.6,
        );
        if clear_response.clicked() {
            value.clear();
            crate::sounds::play_tap();
        }
        clear_response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Clear search"));
    }
    response
}

pub fn icon_button(ui: &mut Ui, p: &Palette, icon: Icon, tooltip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(CONTROL_HEIGHT), Sense::click());
    let hover_t = animate_bool(ui, response.id.with("icon_hover"), response.hovered());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if hover_t > 0.01 {
        let fill = mix(p.surface, p.nav_hover, hover_t);
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(12),
            Color32::from_rgba_unmultiplied(fill.r(), fill.g(), fill.b(), (hover_t * 255.0) as u8),
        );
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.5),
            CornerRadius::same(13),
            Stroke::new(1.5, p.primary),
            StrokeKind::Outside,
        );
    }
    paint_icon(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(18.0)),
        icon,
        if response.hovered() {
            p.primary
        } else {
            p.on_surface_variant
        },
        1.7,
    );
    let response = response.on_hover_text(tooltip);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, tooltip));
    if response.clicked() {
        crate::sounds::play_tap();
    }
    response
}

pub fn icon_button_enabled(
    ui: &mut Ui,
    p: &Palette,
    icon: Icon,
    tooltip: &str,
    enabled: bool,
) -> Response {
    if !enabled {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
        let faded = mix(p.on_surface_variant, p.bg, 0.45);
        paint_icon(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(18.0)),
            icon,
            faded,
            1.7,
        );
        let response = response.on_hover_text(tooltip);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, false, tooltip));
        return response;
    }
    icon_button(ui, p, icon, tooltip)
}

pub fn nav_item(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, selected: bool) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let selected_t = animate_bool(ui, response.id.with("nav_selected"), selected);
    let hover_t = animate_bool(
        ui,
        response.id.with("nav_hover"),
        response.hovered() && !selected,
    );
    let painter = ui.painter();
    if hover_t > 0.01 {
        let fill = mix(p.surface, p.nav_hover, hover_t);
        painter.rect_filled(
            rect,
            CornerRadius::same(14),
            Color32::from_rgba_unmultiplied(fill.r(), fill.g(), fill.b(), (hover_t * 255.0) as u8),
        );
    }
    if selected_t > 0.01 {
        let fill = mix(p.surface, p.primary_container, selected_t);
        painter.rect_filled(
            rect,
            CornerRadius::same(14),
            Color32::from_rgba_unmultiplied(
                fill.r(),
                fill.g(),
                fill.b(),
                (selected_t * 255.0) as u8,
            ),
        );
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect,
            CornerRadius::same(14),
            Stroke::new(1.5, p.primary),
            StrokeKind::Inside,
        );
    }
    let color = if selected {
        p.on_primary_container
    } else {
        p.on_surface_variant
    };
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 26.0, rect.center().y),
        Vec2::splat(19.0),
    );
    paint_icon(
        painter,
        icon_rect,
        icon,
        if selected { p.primary } else { color },
        1.8,
    );
    painter.text(
        Pos2::new(rect.left() + 48.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.0),
        color,
    );
    if selected {
        painter.circle_filled(
            Pos2::new(rect.right() - 16.0, rect.center().y),
            3.5,
            p.primary,
        );
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    if response.clicked() {
        crate::sounds::play_tap();
    }
    response
}

pub fn chip(ui: &mut Ui, p: &Palette, label: &str, selected: bool) -> Response {
    let response = ui.add(
        egui::Button::new(RichText::new(label).size(12.5).color(if selected {
            p.on_primary_container
        } else {
            p.on_surface_variant
        }))
        .fill(if selected {
            p.primary_container
        } else {
            p.surface_container
        })
        .stroke(if selected {
            Stroke::new(1.0, p.primary)
        } else {
            Stroke::NONE
        })
        .corner_radius(CornerRadius::same(10))
        .min_size(Vec2::new(0.0, 28.0)),
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    if response.clicked() {
        crate::sounds::play_tap();
    }
    response
}

/// A compact chip that supports both click toggling and drag-and-drop.
pub fn draggable_chip(ui: &mut Ui, p: &Palette, label: &str, selected: bool) -> Response {
    let text_color = if selected {
        p.on_primary_container
    } else {
        p.on_surface_variant
    };
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), FontId::proportional(12.5), text_color);
    let desired = Vec2::new((galley.size().x + 24.0).max(36.0), 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click_and_drag());
    let fill = if selected {
        p.primary_container
    } else {
        p.surface_container
    };
    ui.painter().rect_filled(rect, CornerRadius::same(10), fill);
    if selected {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(10),
            Stroke::new(1.0, p.primary),
            StrokeKind::Inside,
        );
    } else if response.hovered() {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(10),
            Stroke::new(1.0, p.outline_variant),
            StrokeKind::Inside,
        );
    }
    let text_pos = Pos2::new(
        rect.center().x - galley.size().x / 2.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(text_pos, galley, text_color);
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(if response.dragged() {
            CursorIcon::Grabbing
        } else {
            CursorIcon::Grab
        });
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    if response.clicked() {
        crate::sounds::play_tap();
    }
    response
}

/// Compact custom dropdown (used for per-event sound choices). Returns the
/// newly picked option index when the selection changes.
pub fn dropdown(
    ui: &mut Ui,
    p: &Palette,
    labels: &[&str],
    selected_index: usize,
    width: f32,
    force_open: bool,
) -> Option<usize> {
    let selected_text = labels.get(selected_index).copied().unwrap_or("");
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
    let hover_t = animate_bool(ui, response.id.with("dropdown_hover"), response.hovered());
    let popup_id = egui::Popup::default_response_id(&response);
    let mut is_open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    if force_open && !is_open {
        egui::Popup::open_id(ui.ctx(), popup_id);
        is_open = true;
    }
    if response.hovered() || is_open {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let painter = ui.painter().clone();
    let fill = mix(
        mix(p.surface_container, p.surface_high, hover_t),
        p.primary_container,
        if is_open { 0.30 } else { 0.0 },
    );
    painter.rect_filled(rect, CornerRadius::same(10), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(
            if is_open || response.has_focus() {
                1.6
            } else {
                1.0
            },
            if is_open || response.has_focus() {
                p.primary
            } else {
                mix(p.outline_variant, p.primary, hover_t)
            },
        ),
        StrokeKind::Inside,
    );
    painter.text(
        Pos2::new(rect.left() + 11.0, rect.center().y),
        Align2::LEFT_CENTER,
        selected_text,
        FontId::proportional(13.0),
        p.on_surface,
    );
    let cx = rect.right() - 14.0;
    let cy = rect.center().y;
    let direction = if is_open { -1.0 } else { 1.0 };
    painter.line_segment(
        [
            Pos2::new(cx - 4.5, cy - 2.0 * direction),
            Pos2::new(cx, cy + 2.5 * direction),
        ],
        Stroke::new(1.5, p.on_surface_variant),
    );
    painter.line_segment(
        [
            Pos2::new(cx, cy + 2.5 * direction),
            Pos2::new(cx + 4.5, cy - 2.0 * direction),
        ],
        Stroke::new(1.5, p.on_surface_variant),
    );
    response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, selected_text));
    if response.clicked() {
        crate::sounds::play_tap();
    }
    let mut chosen = None;
    let frame = egui::Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.outline_variant))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(6))
        .shadow(p.card_shadow());
    let _ = egui::Popup::menu(&response)
        .width(width.max(170.0))
        .gap(4.0)
        .frame(frame)
        .show(|ui| {
            ui.set_min_width(width.max(170.0) - 12.0);
            for (index, label) in labels.iter().enumerate() {
                let (row_rect, row_response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
                let row_hover = animate_bool(
                    ui,
                    row_response.id.with("dropdown_option_hover"),
                    row_response.hovered(),
                );
                if row_response.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let selected = index == selected_index;
                let row_painter = ui.painter().clone();
                if selected || row_hover > 0.01 {
                    let fill = if selected {
                        p.primary_container
                    } else {
                        mix(p.surface, p.surface_container, row_hover)
                    };
                    row_painter.rect_filled(row_rect, CornerRadius::same(8), fill);
                }
                row_painter.text(
                    Pos2::new(row_rect.left() + 10.0, row_rect.center().y),
                    Align2::LEFT_CENTER,
                    *label,
                    FontId::proportional(13.0),
                    if selected {
                        p.on_primary_container
                    } else {
                        p.on_surface
                    },
                );
                if selected {
                    paint_icon(
                        &row_painter,
                        Rect::from_center_size(
                            Pos2::new(row_rect.right() - 16.0, row_rect.center().y),
                            Vec2::splat(13.0),
                        ),
                        Icon::Check,
                        p.primary,
                        2.0,
                    );
                }
                row_response.widget_info(|| WidgetInfo::labeled(Role::Button, true, *label));
                if row_response.clicked() {
                    crate::sounds::play_tap();
                    chosen = Some(index);
                    ui.close();
                }
            }
        });
    chosen
}

/// State for the GUI-scale "detached island" slider interaction. While the
/// pointer is held the slider pins to its physical screen position/size as a
/// floating rounded island, while the rest of the window scales live. On
/// release it scales into its new place and lowers/glues back into the surface.
///
/// Pointer coordinates and the pinned track are stored in physical pixels so a
/// live zoom change (which changes logical points-per-point) never feeds back
/// into the drag value.
#[derive(Clone, Debug, Default)]
pub struct ZoomSliderState {
    dragging: bool,
    drag_started_at: f64,
    start_ppp: f32,
    start_row: Option<Rect>,
    physical_track: (f32, f32),
    pointer_phys_x: Option<f32>,
    /// Pixels-per-point used to build the pointer events delivered to the
    /// current pass (the backend converts cursor positions with the zoom
    /// factor in effect before this pass's zoom update).
    last_ppp: Option<f32>,
    release_at: Option<f64>,
    release_row: Option<Rect>,
    release_scale: f32,
    release_lift: f32,
    release_duration: f32,
}

impl ZoomSliderState {
    pub fn is_active(&self) -> bool {
        self.dragging || self.release_at.is_some()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

fn with_alpha(color: Color32, factor: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (f32::from(color.a()) * factor.clamp(0.0, 1.0)).round() as u8,
    )
}

fn scale_rect(rect: Rect, scale: f32) -> Rect {
    Rect::from_min_max(
        Pos2::new(rect.min.x * scale, rect.min.y * scale),
        Pos2::new(rect.max.x * scale, rect.max.y * scale),
    )
}

fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    Rect::from_min_max(
        Pos2::new(lerp(a.min.x, b.min.x), lerp(a.min.y, b.min.y)),
        Pos2::new(lerp(a.max.x, b.max.x), lerp(a.max.y, b.max.y)),
    )
}

#[derive(Clone, Copy)]
struct ScaleControlsLayout {
    minus: Rect,
    value: Rect,
    plus: Rect,
}

/// Shared row geometry for both scale sliders: label on the left, rail in the
/// middle, then minus / value / plus step controls on the right.
fn scale_row_layout(row: Rect, scale: f32) -> (f32, f32, ScaleControlsLayout) {
    let s = scale.max(0.2);
    let center_y = row.center().y;
    let button_w = 28.0 * s;
    let button_h = 26.0 * s;
    let badge_w = 62.0 * s;
    let gap = 4.0 * s;
    let total = button_w * 2.0 + badge_w + gap * 2.0;
    let group_left = row.right() - total;
    let top = center_y - button_h * 0.5;
    let minus = Rect::from_min_size(Pos2::new(group_left, top), Vec2::new(button_w, button_h));
    let value_rect = Rect::from_min_size(
        Pos2::new(minus.right() + gap, top),
        Vec2::new(badge_w, button_h),
    );
    let plus = Rect::from_min_size(
        Pos2::new(value_rect.right() + gap, top),
        Vec2::new(button_w, button_h),
    );
    let track_left = row.left() + 144.0 * s;
    let track_right = (group_left - 16.0 * s).max(track_left + 24.0 * s);
    (
        track_left,
        track_right,
        ScaleControlsLayout {
            minus,
            value: value_rect,
            plus,
        },
    )
}

fn zoom_radius(value: f32) -> CornerRadius {
    CornerRadius::same(value.round().clamp(1.0, 255.0) as u8)
}

fn quantize_scale(raw: f32, min: f32, max: f32, step: f32) -> f32 {
    let step = step.max(0.0001);
    ((((raw - min) / step).round() * step + min).clamp(min, max) * 1000.0).round() / 1000.0
}

fn snap_pointer_x(pointer_x: f32, left: f32, right: f32, min: f32, max: f32, step: f32) -> f32 {
    let t = ((pointer_x - left) / (right - left).max(1.0)).clamp(0.0, 1.0);
    quantize_scale(min + t * (max - min), min, max, step)
}

fn step_value(value: f32, delta: f32, min: f32, max: f32, step: f32) -> f32 {
    quantize_scale((value + delta).clamp(min, max), min, max, step)
}

/// Latest pointer position carried by this pass's raw events, plus whether a
/// primary button press event is present. Using the raw events lets the zoom
/// slider convert positions with the zoom factor that produced them.
fn latest_pointer_event(ui: &Ui) -> (Option<Pos2>, bool, bool) {
    let mut latest = None;
    let mut primary_pressed = false;
    let mut primary_released = false;
    ui.input(|input| {
        for event in &input.raw.events {
            match event {
                egui::Event::PointerMoved(pos) => latest = Some(*pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    ..
                } => {
                    latest = Some(*pos);
                    if *pressed {
                        primary_pressed = true;
                    } else {
                        primary_released = true;
                    }
                }
                _ => {}
            }
        }
    });
    (latest, primary_pressed, primary_released)
}

#[derive(Clone, Copy)]
struct ScalePaintState {
    slider_hover: f32,
    slider_focus: bool,
    minus_hover: f32,
    minus_focus: bool,
    plus_hover: f32,
    plus_focus: bool,
    enabled: bool,
}

#[allow(clippy::too_many_arguments)]
fn paint_scale_button(
    painter: &egui::Painter,
    rect: Rect,
    plus: bool,
    enabled: bool,
    hover_t: f32,
    focus: bool,
    p: &Palette,
    scale: f32,
) {
    let s = scale.max(0.2);
    let fill = if enabled {
        mix(p.surface_container, p.surface_high, hover_t)
    } else {
        mix(p.surface, p.surface_container, 0.45)
    };
    painter.rect_filled(rect, zoom_radius(8.0 * s), fill);
    let border = if focus && enabled {
        p.primary
    } else if enabled {
        mix(p.outline_variant, p.primary, 0.35 * hover_t)
    } else {
        mix(p.outline_variant, p.surface, 0.55)
    };
    painter.rect_stroke(
        rect,
        zoom_radius(8.0 * s),
        Stroke::new(if focus && enabled { 1.5 } else { 1.0 }, border),
        StrokeKind::Inside,
    );
    let glyph = if enabled {
        mix(p.on_surface_variant, p.primary, hover_t)
    } else {
        mix(p.on_surface_variant, p.surface, 0.55)
    };
    let stroke = Stroke::new(1.6 * s, glyph);
    let center = rect.center();
    let arm = 4.5 * s;
    painter.line_segment(
        [center - Vec2::new(arm, 0.0), center + Vec2::new(arm, 0.0)],
        stroke,
    );
    if plus {
        painter.line_segment(
            [center - Vec2::new(0.0, arm), center + Vec2::new(0.0, arm)],
            stroke,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_scale_row(
    painter: &egui::Painter,
    row: Rect,
    scale: f32,
    value: f32,
    min: f32,
    max: f32,
    suffix: &str,
    label: &str,
    p: &Palette,
    paint: ScalePaintState,
) {
    let s = scale.max(0.2);
    let center_y = row.center().y;
    let label_color = if paint.enabled {
        p.on_surface
    } else {
        mix(p.on_surface_variant, p.surface, 0.45)
    };
    painter.text(
        Pos2::new(row.left(), center_y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0 * s),
        label_color,
    );
    let (track_left, track_right, controls) = scale_row_layout(row, scale);
    let t = ((value - min) / (max - min).max(0.0001)).clamp(0.0, 1.0);
    let track_height = 6.0 * s;
    let track_rect = Rect::from_min_max(
        Pos2::new(track_left, center_y - track_height * 0.5),
        Pos2::new(track_right, center_y + track_height * 0.5),
    );
    let rail_color = if paint.enabled {
        mix(p.surface_container, p.outline_variant, 0.55)
    } else {
        mix(p.surface, p.surface_container, 0.6)
    };
    painter.rect_filled(track_rect, zoom_radius(3.0 * s), rail_color);
    let knob_x = track_left + (track_right - track_left) * t;
    let fill_right = (knob_x - 2.0 * s).max(track_left);
    if fill_right > track_left + 0.5 * s {
        let fill_rect = Rect::from_min_max(track_rect.min, Pos2::new(fill_right, track_rect.max.y));
        painter.rect_filled(
            fill_rect,
            zoom_radius(3.0 * s),
            if paint.enabled { p.primary } else { p.outline },
        );
    }
    let hover = paint.slider_hover;
    let radius = (7.5 + 1.5 * hover) * s;
    let knob_center = Pos2::new(knob_x, center_y);
    let knob_color = if paint.enabled {
        mix(p.primary, Color32::WHITE, 0.06 * hover)
    } else {
        p.outline
    };
    painter.circle_filled(knob_center, radius, knob_color);
    if paint.enabled && hover > 0.01 {
        painter.circle_stroke(
            knob_center,
            radius + 1.0 * s,
            Stroke::new(
                2.0 * s,
                Color32::from_rgba_unmultiplied(
                    p.primary.r(),
                    p.primary.g(),
                    p.primary.b(),
                    (70.0 * hover) as u8,
                ),
            ),
        );
    }
    if paint.slider_focus {
        painter.circle_stroke(knob_center, radius + 3.0 * s, Stroke::new(1.5, p.primary));
    }
    painter.rect_filled(controls.value, zoom_radius(8.0 * s), p.surface_container);
    painter.text(
        controls.value.center(),
        Align2::CENTER_CENTER,
        format!("{:.0}{suffix}", value),
        FontId::monospace(12.5 * s),
        label_color,
    );
    let can_decrease = paint.enabled && value > min + 1e-4;
    let can_increase = paint.enabled && value < max - 1e-4;
    paint_scale_button(
        painter,
        controls.minus,
        false,
        can_decrease,
        paint.minus_hover,
        paint.minus_focus,
        p,
        s,
    );
    paint_scale_button(
        painter,
        controls.plus,
        true,
        can_increase,
        paint.plus_hover,
        paint.plus_focus,
        p,
        s,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_zoom_contents(
    painter: &egui::Painter,
    row: Rect,
    scale: f32,
    value: f32,
    p: &Palette,
    hover_t: f32,
    focus: bool,
    min: f32,
    max: f32,
) {
    paint_scale_row(
        painter,
        row,
        scale,
        value,
        min,
        max,
        "%",
        crate::i18n::tr("Interface zoom"),
        p,
        ScalePaintState {
            slider_hover: hover_t,
            slider_focus: focus,
            minus_hover: 0.0,
            minus_focus: false,
            plus_hover: 0.0,
            plus_focus: false,
            enabled: true,
        },
    );
}

fn paint_zoom_hole(painter: &egui::Painter, row: Rect, scale: f32, p: &Palette, opacity: f32) {
    let s = scale.max(0.2);
    let panel = row.expand2(Vec2::new(10.0 * s, 7.0 * s));
    let radius = zoom_radius(14.0 * s);
    // Fill with the window surface so the cut-out matches the modal cleanly.
    painter.rect_filled(panel, radius, p.surface);
    painter.rect_stroke(
        panel,
        radius,
        Stroke::new(1.0, with_alpha(p.outline_variant, 0.85 * opacity)),
        StrokeKind::Inside,
    );
    painter.rect_stroke(
        panel.shrink(1.5 * s),
        zoom_radius(12.5 * s),
        Stroke::new(1.5 * s, with_alpha(p.shadow, 0.35 * opacity)),
        StrokeKind::Inside,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_zoom_shadow(painter: &egui::Painter, panel: Rect, scale: f32, p: &Palette, strength: f32) {
    if strength <= 0.01 {
        return;
    }
    let s = scale.max(0.2);
    let shadow = p.shadow;
    for (expand_phys, alpha) in [(3.0, 24.0), (5.5, 17.0), (8.0, 11.0), (11.0, 5.0)] {
        let expand = expand_phys * s;
        let offset_y = 2.0 * s * (0.7 + 0.3 * strength);
        let rect = panel.expand(expand).translate(Vec2::new(0.0, offset_y));
        let color = Color32::from_rgba_unmultiplied(
            shadow.r(),
            shadow.g(),
            shadow.b(),
            (alpha * strength).clamp(0.0, 255.0) as u8,
        );
        painter.rect_filled(rect, zoom_radius((14.0 + expand_phys) * s), color);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_zoom_island(
    painter: &egui::Painter,
    row: Rect,
    scale: f32,
    value: f32,
    p: &Palette,
    hover_t: f32,
    focus: bool,
    min: f32,
    max: f32,
    lift: f32,
    opacity: f32,
    shadow_strength: f32,
) {
    let s = scale.max(0.2);
    let panel = row
        .expand2(Vec2::new(10.0 * s, 7.0 * s))
        .translate(Vec2::new(0.0, -lift));
    paint_zoom_shadow(painter, panel, s, p, shadow_strength * opacity);
    let radius = zoom_radius(14.0 * s);
    painter.rect_filled(panel, radius, p.surface);
    painter.rect_stroke(
        panel,
        radius,
        Stroke::new(1.0, with_alpha(p.outline_variant, opacity)),
        StrokeKind::Inside,
    );
    paint_zoom_contents(
        painter,
        row.translate(Vec2::new(0.0, -lift)),
        s,
        value,
        p,
        hover_t,
        focus,
        min,
        max,
    );
}

/// Interface-zoom slider with a detached "island" micro-animation and
/// minus/value/plus step controls. While dragging, the slider pins to its
/// physical screen position and size while the rest of the app scales live;
/// the drag value is computed entirely in physical pixels so the live zoom
/// change never causes coordinate feedback or flicker. On release it scales
/// smoothly back into its new place and lowers/glues back, respecting the
/// active motion level, intensity and speed.
#[allow(clippy::too_many_arguments)]
pub fn zoom_slider(
    ui: &mut Ui,
    p: &Palette,
    value: &mut f32,
    state: &mut ZoomSliderState,
    min: f32,
    max: f32,
    step: f32,
    button_step: f32,
) -> bool {
    let mut changed = false;
    let ppp = ui.ctx().pixels_per_point().max(0.25);
    let event_ppp = state.last_ppp.unwrap_or(ppp).max(0.25);
    let now = ui.input(|input| input.time);
    let (row_rect, row_slot) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    let (track_left, track_right, controls) = scale_row_layout(row_rect, 1.0);
    let rail_hit = Rect::from_min_max(
        Pos2::new(track_left - 14.0, row_rect.top()),
        Pos2::new(track_right + 14.0, row_rect.bottom()),
    );
    let rail_response = ui.interact(
        rail_hit,
        row_slot.id.with("zoom_rail"),
        Sense::click_and_drag(),
    );
    let minus_response = ui.interact(
        controls.minus,
        row_slot.id.with("zoom_minus"),
        Sense::click(),
    );
    let plus_response = ui.interact(controls.plus, row_slot.id.with("zoom_plus"), Sense::click());
    let pointer_down = ui.input(|input| input.pointer.primary_down());
    let (pointer_event_pos, primary_pressed, primary_released) = latest_pointer_event(ui);
    let pointer_phys_event =
        pointer_event_pos.map(|pos| Pos2::new(pos.x * event_ppp, pos.y * event_ppp));

    let style_seconds = crate::motion::style_seconds();
    let lift_height = crate::motion::travel(8.0);
    let shadow_strength = if crate::motion::active() {
        crate::motion::level().amplitude() * crate::motion::intensity()
    } else {
        0.0
    };
    let lift_t = |state: &ZoomSliderState, now: f64| -> f32 {
        if style_seconds <= 0.0 {
            return 1.0;
        }
        let progress = (((now - state.drag_started_at) as f32) / style_seconds).clamp(0.0, 1.0);
        1.0 - (1.0 - progress).powi(3)
    };

    if state.dragging {
        if let Some(phys) = pointer_phys_event {
            state.pointer_phys_x = Some(phys.x);
        }
        if pointer_down && !primary_released {
            if let Some(pointer_x) = state.pointer_phys_x {
                let (left, right) = state.physical_track;
                let snapped = snap_pointer_x(pointer_x, left, right, min, max, step);
                if (snapped - *value).abs() > 1e-4 {
                    *value = snapped;
                    changed = true;
                }
            }
            ui.ctx().request_repaint();
        } else {
            let k = (state.start_ppp / ppp).max(0.2);
            let island_row = state.start_row.map(|row| scale_rect(row, k));
            state.release_row = island_row;
            state.release_scale = k;
            state.release_lift = lift_height * lift_t(state, now);
            state.release_duration =
                crate::motion::seconds(crate::motion::level().zoom_release_seconds());
            state.dragging = false;
            state.start_row = None;
            state.pointer_phys_x = None;
            if state.release_duration <= 0.0 {
                state.release_at = None;
                state.release_row = None;
            } else {
                state.release_at = Some(now);
                ui.ctx().request_repaint();
            }
        }
    } else if pointer_down && (primary_pressed || state.release_at.is_some()) {
        let press_phys = pointer_phys_event.or_else(|| {
            ui.input(|input| input.pointer.press_origin())
                .map(|origin| Pos2::new(origin.x * ppp, origin.y * ppp))
        });
        if let Some(phys) = press_phys {
            let press_logical = Pos2::new(phys.x / ppp, phys.y / ppp);
            // Only react when the press actually lands on this control's layer:
            // an open popup or modal backdrop above the rail owns the click and
            // must never pass it through to the slider underneath.
            let on_top_layer = ui.ctx().layer_id_at(press_logical) == Some(ui.layer_id());
            if on_top_layer && rail_hit.contains(press_logical) {
                state.dragging = true;
                state.drag_started_at = now;
                state.start_ppp = ppp;
                state.start_row = Some(row_rect);
                state.physical_track = (track_left * ppp, track_right * ppp);
                state.pointer_phys_x = Some(phys.x);
                state.release_at = None;
                state.release_row = None;
                let snapped = snap_pointer_x(
                    phys.x,
                    state.physical_track.0,
                    state.physical_track.1,
                    min,
                    max,
                    step,
                );
                if (snapped - *value).abs() > 1e-4 {
                    *value = snapped;
                    changed = true;
                }
                ui.ctx().request_repaint();
            }
        }
    }

    if !state.is_active() && rail_response.has_focus() {
        let mut delta = 0.0;
        ui.input(|input| {
            if input.key_pressed(egui::Key::ArrowLeft) || input.key_pressed(egui::Key::ArrowDown) {
                delta -= step;
            }
            if input.key_pressed(egui::Key::ArrowRight) || input.key_pressed(egui::Key::ArrowUp) {
                delta += step;
            }
        });
        if delta != 0.0 {
            let next = step_value(*value, delta, min, max, step);
            if (next - *value).abs() > 1e-4 {
                *value = next;
                changed = true;
            }
        }
    }

    let can_decrease = *value > min + 1e-4;
    let can_increase = *value < max - 1e-4;
    if !state.dragging && can_decrease && minus_response.clicked() {
        let next = step_value(*value, -button_step, min, max, step);
        if (next - *value).abs() > 1e-4 {
            *value = next;
            changed = true;
        }
        crate::sounds::play_tap();
    }
    if !state.dragging && can_increase && plus_response.clicked() {
        let next = step_value(*value, button_step, min, max, step);
        if (next - *value).abs() > 1e-4 {
            *value = next;
            changed = true;
        }
        crate::sounds::play_tap();
    }

    let slider_hover = animate_bool(
        ui,
        rail_response.id.with("zoom_hover"),
        rail_response.hovered() || state.is_active() || rail_response.has_focus(),
    );
    let minus_hover = animate_bool(
        ui,
        minus_response.id.with("zoom_minus_hover"),
        can_decrease && minus_response.hovered(),
    );
    let plus_hover = animate_bool(
        ui,
        plus_response.id.with("zoom_plus_hover"),
        can_increase && plus_response.hovered(),
    );
    if rail_response.hovered()
        || (can_decrease && minus_response.hovered())
        || (can_increase && plus_response.hovered())
        || state.dragging
    {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    rail_response.widget_info(|| {
        WidgetInfo::labeled(
            Role::Slider,
            true,
            format!("Interface zoom: {:.0}%", *value),
        )
    });
    minus_response.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            can_decrease,
            crate::i18n::tr("Decrease interface zoom"),
        )
    });
    plus_response.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            can_increase,
            crate::i18n::tr("Increase interface zoom"),
        )
    });
    let layout_painter = ui.painter().clone();

    if state.dragging {
        paint_zoom_hole(&layout_painter, row_rect, 1.0, p, 1.0);
        if let Some(start_row) = state.start_row {
            let k = (state.start_ppp / ppp).max(0.2);
            let island_row = scale_rect(start_row, k);
            let lift = lift_height * lift_t(state, now);
            let painter = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                Id::unique("zoom_island_layer"),
            ));
            paint_zoom_island(
                &painter,
                island_row,
                k,
                *value,
                p,
                slider_hover,
                false,
                min,
                max,
                lift,
                1.0,
                shadow_strength,
            );
        }
    } else if let Some(release_at) = state.release_at {
        let duration = state.release_duration.max(0.0001);
        let progress = (((now - release_at) as f32) / duration).clamp(0.0, 1.0);
        if progress >= 1.0 {
            state.release_at = None;
            state.release_row = None;
        } else {
            let eased = 1.0 - (1.0 - progress).powi(3);
            let release_row = state.release_row.unwrap_or(row_rect);
            let row = lerp_rect(release_row, row_rect, eased);
            let scale = state.release_scale + (1.0 - state.release_scale) * eased;
            let opacity = (1.0 - eased).powf(0.8);
            paint_zoom_hole(&layout_painter, row_rect, 1.0, p, (1.0 - eased).powf(0.7));
            let lift = state.release_lift * (1.0 - eased).powi(2);
            let painter = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                Id::unique("zoom_island_layer"),
            ));
            paint_zoom_island(
                &painter,
                row,
                scale,
                *value,
                p,
                slider_hover,
                false,
                min,
                max,
                lift,
                opacity,
                shadow_strength,
            );
            ui.ctx().request_repaint();
        }
    }

    if !state.is_active() {
        paint_scale_row(
            &layout_painter,
            row_rect,
            1.0,
            *value,
            min,
            max,
            "%",
            crate::i18n::tr("Interface zoom"),
            p,
            ScalePaintState {
                slider_hover,
                slider_focus: rail_response.has_focus(),
                minus_hover,
                minus_focus: minus_response.has_focus(),
                plus_hover,
                plus_focus: plus_response.has_focus(),
                enabled: true,
            },
        );
    }
    state.last_ppp = Some(ppp);
    changed
}

/// Material-style slider with a visible rail, filled progress, focus ring,
/// keyboard arrows and minus / value / plus step controls. Returns `true` when
/// the value changed.
#[allow(clippy::too_many_arguments)]
pub fn slider(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    step: f32,
    button_step: f32,
    suffix: &str,
    enabled: bool,
) -> bool {
    let mut changed = false;
    let (row_rect, row_slot) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    let (track_left, track_right, controls) = scale_row_layout(row_rect, 1.0);
    let rail_hit = Rect::from_min_max(
        Pos2::new(track_left - 12.0, row_rect.top()),
        Pos2::new(track_right + 12.0, row_rect.bottom()),
    );
    let rail_sense = if enabled {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let rail_response = ui.interact(rail_hit, row_slot.id.with("slider_rail"), rail_sense);
    let can_decrease = enabled && *value > min + 1e-4;
    let can_increase = enabled && *value < max - 1e-4;
    let minus_response = ui.interact(
        controls.minus,
        row_slot.id.with("slider_minus"),
        if can_decrease {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let plus_response = ui.interact(
        controls.plus,
        row_slot.id.with("slider_plus"),
        if can_increase {
            Sense::click()
        } else {
            Sense::hover()
        },
    );

    if enabled
        && (rail_response.dragged()
            || rail_response.clicked()
            || rail_response.is_pointer_button_down_on())
    {
        if let Some(pointer) = rail_response.interact_pointer_pos() {
            let next = snap_pointer_x(pointer.x, track_left, track_right, min, max, step);
            if (next - *value).abs() > 1e-4 {
                *value = next;
                changed = true;
                if rail_response.clicked() {
                    crate::sounds::play_tap();
                }
            }
        }
    }
    if enabled && rail_response.has_focus() {
        let mut delta = 0.0;
        ui.input(|input| {
            if input.key_pressed(egui::Key::ArrowLeft) || input.key_pressed(egui::Key::ArrowDown) {
                delta -= step;
            }
            if input.key_pressed(egui::Key::ArrowRight) || input.key_pressed(egui::Key::ArrowUp) {
                delta += step;
            }
        });
        if delta != 0.0 {
            let next = step_value(*value, delta, min, max, step);
            if (next - *value).abs() > 1e-4 {
                *value = next;
                changed = true;
            }
        }
    }
    if can_decrease && minus_response.clicked() {
        let next = step_value(*value, -button_step, min, max, step);
        if (next - *value).abs() > 1e-4 {
            *value = next;
            changed = true;
        }
        crate::sounds::play_tap();
    }
    if can_increase && plus_response.clicked() {
        let next = step_value(*value, button_step, min, max, step);
        if (next - *value).abs() > 1e-4 {
            *value = next;
            changed = true;
        }
        crate::sounds::play_tap();
    }

    let slider_hover = animate_bool(
        ui,
        rail_response.id.with("slider_hover"),
        enabled
            && (rail_response.hovered() || rail_response.dragged() || rail_response.has_focus()),
    );
    let minus_hover = animate_bool(
        ui,
        minus_response.id.with("slider_minus_hover"),
        can_decrease && minus_response.hovered(),
    );
    let plus_hover = animate_bool(
        ui,
        plus_response.id.with("slider_plus_hover"),
        can_increase && plus_response.hovered(),
    );
    if enabled
        && (rail_response.hovered()
            || (can_decrease && minus_response.hovered())
            || (can_increase && plus_response.hovered()))
    {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    rail_response.widget_info(|| {
        WidgetInfo::labeled(
            Role::Slider,
            enabled,
            format!("{label}: {:.0}{suffix}", *value),
        )
    });
    minus_response.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            can_decrease,
            crate::i18n::tr("Decrease value"),
        )
    });
    plus_response.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            can_increase,
            crate::i18n::tr("Increase value"),
        )
    });
    paint_scale_row(
        ui.painter(),
        row_rect,
        1.0,
        *value,
        min,
        max,
        suffix,
        label,
        p,
        ScalePaintState {
            slider_hover,
            slider_focus: rail_response.has_focus(),
            minus_hover,
            minus_focus: minus_response.has_focus(),
            plus_hover,
            plus_focus: plus_response.has_focus(),
            enabled,
        },
    );
    changed
}

/// Shows a centered modal dialog with a fade/slide/scale open and close
/// animation driven by the active motion level. Returns `None` while hidden,
/// otherwise the content result and whether the backdrop was clicked.
pub fn animated_modal<R>(
    ctx: &egui::Context,
    id: Id,
    open: bool,
    p: &Palette,
    backdrop_alpha: u8,
    close_on_backdrop: bool,
    content: impl FnOnce(&mut Ui) -> R,
) -> (Option<R>, bool) {
    let progress = crate::motion::dialog_progress(ctx, id.with("anim"), open);
    if !open && progress <= 0.001 {
        return (None, false);
    }
    let alpha = (f32::from(backdrop_alpha) * progress)
        .round()
        .clamp(0.0, 255.0) as u8;
    let modal = egui::Modal::new(id)
        .backdrop_color(Color32::from_black_alpha(alpha))
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            let strength = if crate::motion::active() {
                crate::motion::level().amplitude() * crate::motion::intensity()
            } else {
                0.0
            };
            let scale = 1.0 - 0.030 * strength.min(2.6) * (1.0 - progress);
            let offset_y = (1.0 - progress) * 10.0 * strength.min(2.6) * 0.5;
            let center = ctx.content_rect().center();
            let transform = egui::emath::TSTransform::new(
                center.to_vec2() * (1.0 - scale) + Vec2::new(0.0, offset_y),
                scale,
            );
            ui.with_visual_transform(transform, |ui| {
                ui.set_opacity(progress.clamp(0.0, 1.0));
                let frame = egui::Frame::NONE
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0, p.outline_variant))
                    .corner_radius(CornerRadius::same(20))
                    .inner_margin(Margin::same(0))
                    .shadow(p.card_shadow());
                frame.show(ui, content).inner
            })
            .inner
        });
    let backdrop_clicked = close_on_backdrop && modal.backdrop_response.clicked();
    (Some(modal.inner), backdrop_clicked)
}

/// Paints a compact four-colour palette preview for a theme set.
pub fn paint_theme_swatch(
    painter: &egui::Painter,
    rect: Rect,
    theme: ThemeSet,
    high_contrast: bool,
) {
    let palette = theme.palette(high_contrast);
    painter.rect_filled(rect, CornerRadius::same(7), palette.surface);
    painter.rect_stroke(
        rect,
        CornerRadius::same(7),
        Stroke::new(1.0, palette.outline_variant),
        StrokeKind::Inside,
    );
    let inset = 3.5;
    let inner = rect.shrink(inset);
    let gap = 2.0;
    let width = ((inner.width() - gap * 3.0) / 4.0).max(1.0);
    let colors = [
        palette.primary,
        palette.secondary,
        palette.primary_container,
        palette.chart_amber,
    ];
    for (index, color) in colors.into_iter().enumerate() {
        let left = inner.left() + index as f32 * (width + gap);
        let strip = Rect::from_min_size(
            Pos2::new(left, inner.top()),
            Vec2::new(width, inner.height()),
        );
        painter.rect_filled(strip, CornerRadius::same(3), color);
    }
}

/// Theme dropdown with a palette swatch beside the selected theme and each
/// option. Returns `Some(theme)` when the user picks a different theme.
pub fn theme_dropdown(
    ui: &mut Ui,
    p: &Palette,
    selected: ThemeSet,
    high_contrast: bool,
    force_open: bool,
) -> Option<ThemeSet> {
    let width = ui.available_width().clamp(260.0, 420.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 42.0), Sense::click());
    let hover_t = animate_bool(ui, response.id.with("theme_dd_hover"), response.hovered());
    let popup_id = egui::Popup::default_response_id(&response);
    let mut is_open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    if force_open && !is_open {
        egui::Popup::open_id(ui.ctx(), popup_id);
        is_open = true;
    }
    if response.hovered() || is_open {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let painter = ui.painter().clone();
    let fill = mix(
        mix(p.surface_container, p.surface_high, hover_t),
        p.primary_container,
        if is_open { 0.35 } else { 0.0 },
    );
    painter.rect_filled(rect, CornerRadius::same(12), fill);
    let border_color = if is_open || response.has_focus() {
        p.primary
    } else {
        mix(p.outline_variant, p.primary, hover_t)
    };
    painter.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(
            if is_open || response.has_focus() {
                1.6
            } else {
                1.0
            },
            border_color,
        ),
        StrokeKind::Inside,
    );
    let swatch = Rect::from_min_size(
        Pos2::new(rect.left() + 11.0, rect.center().y - 11.0),
        Vec2::new(38.0, 22.0),
    );
    paint_theme_swatch(&painter, swatch, selected, high_contrast);
    painter.text(
        Pos2::new(swatch.right() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        selected.label(),
        FontId::proportional(14.0),
        p.on_surface,
    );
    painter.text(
        Pos2::new(rect.right() - 34.0, rect.center().y),
        Align2::RIGHT_CENTER,
        if selected.is_dark() {
            crate::i18n::tr("Dark")
        } else {
            crate::i18n::tr("Light")
        },
        FontId::proportional(11.5),
        p.on_surface_variant,
    );
    // Chevron.
    let cx = rect.right() - 17.0;
    let cy = rect.center().y;
    let chevron = if is_open {
        Vec2::new(0.0, -1.0)
    } else {
        Vec2::new(0.0, 1.0)
    };
    painter.line_segment(
        [
            Pos2::new(cx - 5.0, cy - 2.0 * chevron.y),
            Pos2::new(cx, cy + 3.0 * chevron.y),
        ],
        Stroke::new(1.6, p.on_surface_variant),
    );
    painter.line_segment(
        [
            Pos2::new(cx, cy + 3.0 * chevron.y),
            Pos2::new(cx + 5.0, cy - 2.0 * chevron.y),
        ],
        Stroke::new(1.6, p.on_surface_variant),
    );
    response.widget_info(|| {
        WidgetInfo::labeled(Role::ComboBox, true, format!("Theme: {}", selected.label()))
    });
    if response.clicked() {
        crate::sounds::play_tap();
    }
    let mut chosen = None;
    let frame = egui::Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.outline_variant))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(6))
        .shadow(p.card_shadow());
    let _ = egui::Popup::menu(&response)
        .width(width.max(280.0))
        .gap(4.0)
        .frame(frame)
        .show(|ui| {
            ui.set_min_width(width.max(280.0) - 12.0);
            for theme in ThemeSet::ALL {
                let row_width = ui.available_width();
                let (row_rect, row_response) =
                    ui.allocate_exact_size(Vec2::new(row_width, 44.0), Sense::click());
                let row_hover = animate_bool(
                    ui,
                    row_response.id.with("theme_option_hover"),
                    row_response.hovered(),
                );
                if row_response.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let selected_row = theme == selected;
                let row_painter = ui.painter().clone();
                if row_hover > 0.01 || selected_row {
                    let base = if selected_row {
                        p.primary_container
                    } else {
                        p.surface_container
                    };
                    let fill = if selected_row {
                        base
                    } else {
                        mix(p.surface, p.surface_container, row_hover)
                    };
                    row_painter.rect_filled(row_rect, CornerRadius::same(10), fill);
                }
                let swatch_rect = Rect::from_min_size(
                    Pos2::new(row_rect.left() + 10.0, row_rect.center().y - 11.0),
                    Vec2::new(38.0, 22.0),
                );
                paint_theme_swatch(&row_painter, swatch_rect, theme, high_contrast);
                let text_color = if selected_row {
                    p.on_primary_container
                } else {
                    p.on_surface
                };
                row_painter.text(
                    Pos2::new(swatch_rect.right() + 12.0, row_rect.center().y),
                    Align2::LEFT_CENTER,
                    theme.label(),
                    FontId::proportional(14.0),
                    text_color,
                );
                row_painter.text(
                    Pos2::new(row_rect.right() - 34.0, row_rect.center().y),
                    Align2::RIGHT_CENTER,
                    if theme.is_dark() {
                        crate::i18n::tr("Dark")
                    } else {
                        crate::i18n::tr("Light")
                    },
                    FontId::proportional(11.5),
                    p.on_surface_variant,
                );
                if selected_row {
                    paint_icon(
                        &row_painter,
                        Rect::from_center_size(
                            Pos2::new(row_rect.right() - 18.0, row_rect.center().y),
                            Vec2::splat(14.0),
                        ),
                        Icon::Check,
                        p.primary,
                        2.0,
                    );
                }
                row_response.widget_info(|| WidgetInfo::labeled(Role::Button, true, theme.label()));
                if row_response.clicked() {
                    crate::sounds::play_tap();
                    chosen = Some(theme);
                    ui.close();
                }
            }
        });
    chosen
}

#[derive(Clone, Copy)]
pub enum Tone {
    Info,
    Success,
    Error,
}

pub fn banner(ui: &mut Ui, p: &Palette, tone: Tone, text: &str) {
    let (fill, fg, icon) = match tone {
        Tone::Info => (p.primary_container, p.on_primary_container, Icon::Info),
        Tone::Success => (p.success_container, p.on_success_container, Icon::Check),
        Tone::Error => (p.error_container, p.on_error_container, Icon::Warning),
    };
    egui::Frame::NONE
        .fill(fill)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin {
            left: 14,
            right: 16,
            top: 10,
            bottom: 10,
        })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                paint_icon(ui.painter(), rect, icon, fg, 1.7);
                ui.add_space(4.0);
                ui.label(RichText::new(text).size(13.0).color(fg));
            });
        });
}

pub fn badge(ui: &mut Ui, p: &Palette, text: &str, tone: Tone) {
    let (fill, fg) = match tone {
        Tone::Info => (p.primary_container, p.on_primary_container),
        Tone::Success => (p.success_container, p.on_success_container),
        Tone::Error => (p.error_container, p.on_error_container),
    };
    let font = FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, fg);
    let size = Vec2::new(galley.size().x + 16.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, fg);
    let _ = (fill, fg);
}

/// Compact read-only table: click a header to sort, double-click a cell to
/// copy it, or right-click a cell for Copy cell / Copy row. Returns the copied
/// text when an interaction copied something (so callers can update status).
pub fn render_table_tones(
    ui: &mut Ui,
    p: &Palette,
    id: &str,
    headers: &[String],
    rows: &[Vec<String>],
    max_rows: usize,
    tones: Option<&[Vec<Option<pls_io::report::ThresholdTone>>]>,
) -> Option<String> {
    if rows.is_empty() {
        ui.label(
            RichText::new("Nothing to show yet.")
                .size(13.0)
                .color(p.on_surface_variant),
        );
        return None;
    }
    let sort_id = ui.make_persistent_id((id, "sort"));
    let sort_state: Option<(usize, bool)> = ui.memory(|memory| memory.data.get_temp(sort_id));
    let shown = rows.len().min(max_rows);
    let mut order: Vec<usize> = (0..shown).collect();
    if let Some((column, ascending)) = sort_state {
        order.sort_by(|&left_index, &right_index| {
            let left = rows[left_index]
                .get(column)
                .map(String::as_str)
                .unwrap_or("");
            let right = rows[right_index]
                .get(column)
                .map(String::as_str)
                .unwrap_or("");
            let ord = match (left.parse::<f64>(), right.parse::<f64>()) {
                (Ok(a), Ok(b)) => a.total_cmp(&b),
                _ => left.to_lowercase().cmp(&right.to_lowercase()),
            };
            if ascending {
                ord.then(left_index.cmp(&right_index))
            } else {
                ord.reverse().then(left_index.cmp(&right_index))
            }
        });
    }
    let mut new_sort = sort_state;
    let mut copied: Option<String> = None;
    egui::ScrollArea::horizontal()
        .id_salt((id, "scroll"))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            egui::Grid::new((id, "grid"))
                .striped(true)
                .spacing([20.0, 7.0])
                .show(ui, |ui| {
                    for (index, header) in headers.iter().enumerate() {
                        let arrow = match new_sort {
                            Some((column, true)) if column == index => " ▲",
                            Some((column, false)) if column == index => " ▼",
                            _ => "",
                        };
                        let response = ui
                            .add(
                                egui::Label::new(
                                    RichText::new(format!("{}{arrow}", header.to_uppercase()))
                                        .size(11.0)
                                        .strong()
                                        .color(p.on_surface_variant),
                                )
                                .sense(Sense::click()),
                            )
                            .on_hover_text("Click to sort · double-click a cell to copy");
                        if response.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if response.clicked() {
                            new_sort = Some(match new_sort {
                                Some((column, ascending)) if column == index => (index, !ascending),
                                _ => (index, true),
                            });
                        }
                    }
                    ui.end_row();
                    for &row_index in &order {
                        let row = &rows[row_index];
                        let row_text = row.join("\t");
                        for (column, cell) in row.iter().enumerate() {
                            let tone = tones
                                .and_then(|rows| rows.get(row_index))
                                .and_then(|row| row.get(column))
                                .copied()
                                .flatten();
                            let tone_color = match tone {
                                Some(pls_io::report::ThresholdTone::Good) => {
                                    Some(egui::Color32::from_rgb(21, 128, 61))
                                }
                                Some(pls_io::report::ThresholdTone::Attention) => {
                                    Some(p.on_surface)
                                }
                                Some(pls_io::report::ThresholdTone::Poor) => {
                                    Some(egui::Color32::from_rgb(185, 28, 28))
                                }
                                None => None,
                            };
                            let numeric = cell.parse::<f64>().is_ok()
                                || matches!(cell.as_str(), "n/a" | "NaN" | "true" | "false");
                            let mut text = if column == 0 && !numeric {
                                RichText::new(cell).size(13.5).color(p.on_surface)
                            } else if numeric {
                                RichText::new(cell)
                                    .monospace()
                                    .size(13.0)
                                    .color(p.on_surface)
                            } else {
                                RichText::new(cell).size(13.5).color(p.on_surface_variant)
                            };
                            if let Some(color) = tone_color {
                                text = text.color(color).strong();
                            }
                            let response = ui.add(egui::Label::new(text).sense(Sense::click()));
                            if response.double_clicked() {
                                ui.ctx().copy_text(cell.clone());
                                copied = Some(cell.clone());
                            }
                            let cell_text = cell.clone();
                            let row_copy = row_text.clone();
                            response.context_menu(|ui| {
                                if ui.button("Copy cell").clicked() {
                                    ui.ctx().copy_text(cell_text.clone());
                                    copied = Some(cell_text.clone());
                                    ui.close();
                                }
                                if ui.button("Copy row").clicked() {
                                    ui.ctx().copy_text(row_copy.clone());
                                    copied = Some(row_copy.clone());
                                    ui.close();
                                }
                            });
                        }
                        ui.end_row();
                    }
                });
        });
    if new_sort != sort_state {
        if let Some(state) = new_sort {
            ui.memory_mut(|memory| memory.data.insert_temp(sort_id, state));
        } else {
            ui.memory_mut(|memory| memory.data.remove::<Option<(usize, bool)>>(sort_id));
        }
    }
    if rows.len() > shown {
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("Showing the first {shown} of {} rows.", rows.len()))
                .size(12.0)
                .color(p.on_surface_variant),
        );
    }
    copied
}

pub fn field_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(
        RichText::new(text)
            .size(12.0)
            .strong()
            .color(p.on_surface_variant),
    );
}

/// Clickable overview stat tile. Returns the click response; callers add the
/// destination tooltip and handle the action.
pub fn stat_tile(
    ui: &mut Ui,
    p: &Palette,
    icon: Icon,
    label: &str,
    value: &str,
    hint: &str,
) -> Response {
    let inner = egui::Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.outline_variant))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(18))
        .shadow(p.card_shadow())
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(178.0);
                ui.set_min_height(112.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    ui.painter()
                        .circle_filled(rect.center(), 15.0, p.primary_container);
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(rect.center(), Vec2::splat(16.0)),
                        icon,
                        p.primary,
                        1.7,
                    );
                    ui.add_space(2.0);
                    ui.label(RichText::new(label).size(12.5).color(p.on_surface_variant));
                });
                ui.add_space(4.0);
                ui.label(RichText::new(value).size(26.0).strong().color(p.on_surface));
                ui.label(RichText::new(hint).size(11.5).color(p.on_surface_variant));
            });
        });
    let rect = inner.response.rect;
    let response = ui.interact(
        rect,
        ui.make_persistent_id(("stat_tile", label)),
        Sense::click(),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(18),
            Stroke::new(1.6, p.primary),
            StrokeKind::Inside,
        );
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.5),
            CornerRadius::same(19),
            Stroke::new(1.5, p.primary),
            StrokeKind::Outside,
        );
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{label}: {value}")));
    response
}

/// Draws a rounded tonal panel with a title row (used for empty states).
pub fn empty_state(ui: &mut Ui, p: &Palette, icon: Icon, title: &str, body: &str) {
    egui::Frame::NONE
        .fill(p.surface_container)
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(26))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                ui.painter()
                    .circle_filled(rect.center(), 19.0, p.primary_container);
                paint_icon(
                    ui.painter(),
                    Rect::from_center_size(rect.center(), Vec2::splat(20.0)),
                    icon,
                    p.primary,
                    1.8,
                );
                ui.add_space(8.0);
                ui.label(RichText::new(title).size(16.0).strong().color(p.on_surface));
                ui.label(RichText::new(body).size(13.0).color(p.on_surface_variant));
            });
        });
}

pub fn labeled_combo<T: PartialEq + Clone>(
    ui: &mut Ui,
    p: &Palette,
    id_salt: &str,
    label: &str,
    value: &mut T,
    options: &[T],
    to_text: impl Fn(&T) -> String,
) {
    field_label(ui, p, label);
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(to_text(value))
        .width(220.0)
        .show_ui(ui, |ui| {
            for option in options {
                let text = to_text(option);
                ui.selectable_value(value, option.clone(), text);
            }
        });
}

#[cfg(test)]
mod zoom_tests {
    use super::*;
    use crate::theme::ThemeSet;
    use eframe::egui;

    fn row_rect() -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(500.0, 34.0))
    }

    fn zoom_track_x(value: f32) -> f32 {
        let (left, right, _) = scale_row_layout(row_rect(), 1.0);
        left + (right - left) * ((value - 75.0) / (175.0 - 75.0))
    }

    fn text_track_x(value: f32) -> f32 {
        let (left, right, _) = scale_row_layout(row_rect(), 1.0);
        left + (right - left) * ((value - 80.0) / (140.0 - 80.0))
    }

    fn pointer(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn raw_input(time: f64, events: Vec<egui::Event>) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 600.0))),
            time: Some(time),
            events,
            ..Default::default()
        }
    }

    fn run_zoom_frame(
        ctx: &egui::Context,
        time: f64,
        events: Vec<egui::Event>,
        state: &mut ZoomSliderState,
        value: &mut f32,
    ) -> bool {
        let mut changed = false;
        let palette = ThemeSet::Sembery.palette(false);
        let mut output = ctx.run_ui(raw_input(time, events), |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(500.0, 400.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.set_width(500.0);
                            changed =
                                zoom_slider(ui, &palette, value, state, 75.0, 175.0, 1.0, 5.0);
                        },
                    );
                });
        });
        output.textures_delta.clear();
        changed
    }

    fn run_text_frame(
        ctx: &egui::Context,
        time: f64,
        events: Vec<egui::Event>,
        value: &mut f32,
    ) -> bool {
        let mut changed = false;
        let palette = ThemeSet::Sembery.palette(false);
        let mut output = ctx.run_ui(raw_input(time, events), |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(500.0, 400.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.set_width(500.0);
                            changed = slider(
                                ui,
                                &palette,
                                "Text size",
                                value,
                                80.0,
                                140.0,
                                1.0,
                                5.0,
                                "%",
                                true,
                            );
                        },
                    );
                });
        });
        output.textures_delta.clear();
        changed
    }

    fn click_at(
        ctx: &egui::Context,
        state: &mut ZoomSliderState,
        value: &mut f32,
        pos: Pos2,
        start_time: f64,
    ) -> bool {
        let y = pos.y;
        let _ = run_zoom_frame(ctx, start_time - 0.05, Vec::new(), state, value);
        let pressed = run_zoom_frame(
            ctx,
            start_time,
            vec![egui::Event::PointerMoved(pos), pointer(pos, true)],
            state,
            value,
        );
        let released = run_zoom_frame(
            ctx,
            start_time + 0.02,
            vec![pointer(Pos2::new(pos.x, y), false)],
            state,
            value,
        );
        pressed || released
    }

    #[test]
    fn zoom_slider_drag_is_continuous_in_one_percent_steps() {
        let ctx = egui::Context::default();
        let mut state = ZoomSliderState::default();
        let mut value = 100.0f32;
        let _ = run_zoom_frame(&ctx, -0.1, Vec::new(), &mut state, &mut value);
        let press = Pos2::new(zoom_track_x(125.0), 17.0);
        let changed = run_zoom_frame(
            &ctx,
            0.0,
            vec![egui::Event::PointerMoved(press), pointer(press, true)],
            &mut state,
            &mut value,
        );
        assert!(changed);
        assert!((value - 125.0).abs() < 0.01, "click snapped to {value}");
        assert!(state.dragging);

        // Drag two percent to the right in consecutive frames.
        for (time, target) in [(0.02, 126.0), (0.04, 127.0)] {
            let pos = Pos2::new(zoom_track_x(target), 17.0);
            let changed = run_zoom_frame(
                &ctx,
                time,
                vec![egui::Event::PointerMoved(pos)],
                &mut state,
                &mut value,
            );
            assert!(changed);
            assert!(
                (value - target).abs() < 0.01,
                "expected {target}, got {value}"
            );
        }
        let _ = run_zoom_frame(
            &ctx,
            0.06,
            vec![pointer(Pos2::new(zoom_track_x(127.0), 17.0), false)],
            &mut state,
            &mut value,
        );
        assert!(!state.dragging);
        let _ = run_zoom_frame(&ctx, 1.0, Vec::new(), &mut state, &mut value);
        assert!(!state.is_active());
        assert!((value - 127.0).abs() < 0.01);
    }

    #[test]
    fn zoom_slider_drag_stays_pinned_across_live_zoom_changes() {
        for (start_value, zoom_factor) in [(125.0f32, 1.25f32), (90.0f32, 0.9f32)] {
            let ctx = egui::Context::default();
            let mut state = ZoomSliderState::default();
            let mut value = 100.0f32;
            let _ = run_zoom_frame(&ctx, -0.1, Vec::new(), &mut state, &mut value);
            let press_phys = Pos2::new(zoom_track_x(start_value), 17.0);
            let changed = run_zoom_frame(
                &ctx,
                0.0,
                vec![
                    egui::Event::PointerMoved(press_phys),
                    pointer(press_phys, true),
                ],
                &mut state,
                &mut value,
            );
            assert!(changed);
            assert!((value - start_value).abs() < 0.01);
            assert!(state.dragging);

            // The GUI zooms live after the press. Stale cursor events are still
            // in pre-zoom logical points (the same physical spot); the pinned
            // drag value must not drift or run away to 75/175.
            let _ = run_zoom_frame(
                &ctx,
                0.02,
                vec![egui::Event::PointerMoved(press_phys)],
                &mut state,
                &mut value,
            );
            ctx.set_zoom_factor(zoom_factor);
            for step in 0..6 {
                let _ = run_zoom_frame(
                    &ctx,
                    0.04 + step as f64 * 0.02,
                    Vec::new(),
                    &mut state,
                    &mut value,
                );
                assert!(
                    (value - start_value).abs() < 0.01,
                    "pinned value drifted from {start_value} to {value} at step {step}"
                );
                assert!(state.dragging);
            }

            // Moving the physical cursor after zoom is interpreted with the
            // new points-per-point and still tracks the rail.
            let target = 130.0f32;
            let ppp = ctx.pixels_per_point();
            let physical_x = zoom_track_x(target) * 1.0;
            let logical = Pos2::new(physical_x / ppp, 17.0 / ppp);
            let _ = run_zoom_frame(
                &ctx,
                0.2,
                vec![egui::Event::PointerMoved(logical)],
                &mut state,
                &mut value,
            );
            assert!(
                (value - target).abs() < 0.6,
                "expected about {target}, got {value}"
            );
            let release = Pos2::new(physical_x / ppp, 17.0 / ppp);
            let _ = run_zoom_frame(
                &ctx,
                0.22,
                vec![pointer(release, false)],
                &mut state,
                &mut value,
            );
            assert!(!state.dragging);
            let _ = run_zoom_frame(&ctx, 1.5, Vec::new(), &mut state, &mut value);
            assert!(!state.is_active());
        }
    }

    #[test]
    fn zoom_slider_has_minus_value_plus_step_buttons() {
        let (_, _, controls) = scale_row_layout(row_rect(), 1.0);
        let ctx = egui::Context::default();
        let mut state = ZoomSliderState::default();
        let mut value = 100.0f32;
        let changed = click_at(&ctx, &mut state, &mut value, controls.minus.center(), 0.0);
        assert!(changed);
        assert!((value - 95.0).abs() < 0.01, "minus gave {value}");
        assert!(!state.is_active());
        let changed = click_at(&ctx, &mut state, &mut value, controls.plus.center(), 1.0);
        assert!(changed);
        assert!((value - 100.0).abs() < 0.01, "plus gave {value}");
        // The value badge sits between minus and plus.
        assert!(controls.minus.max.x < controls.value.min.x);
        assert!(controls.value.max.x < controls.plus.min.x);
    }

    #[test]
    fn zoom_slider_ignores_presses_on_label() {
        let ctx = egui::Context::default();
        let mut state = ZoomSliderState::default();
        let mut value = 100.0f32;
        let _ = run_zoom_frame(&ctx, -0.05, Vec::new(), &mut state, &mut value);
        let label_pos = Pos2::new(30.0, 17.0);
        let changed = run_zoom_frame(
            &ctx,
            0.0,
            vec![
                egui::Event::PointerMoved(label_pos),
                pointer(label_pos, true),
            ],
            &mut state,
            &mut value,
        );
        assert!(!changed);
        assert!(!state.is_active());
        assert!((value - 100.0).abs() < 0.01);
    }

    #[test]
    fn text_slider_has_step_buttons_and_fine_drag() {
        let (_, _, controls) = scale_row_layout(row_rect(), 1.0);
        let ctx = egui::Context::default();
        let mut value = 100.0f32;
        let _ = run_text_frame(&ctx, -0.05, Vec::new(), &mut value);
        let minus = controls.minus.center();
        let _ = run_text_frame(
            &ctx,
            -0.02,
            vec![egui::Event::PointerMoved(minus)],
            &mut value,
        );
        let _ = run_text_frame(
            &ctx,
            0.0,
            vec![egui::Event::PointerMoved(minus), pointer(minus, true)],
            &mut value,
        );
        let changed = run_text_frame(&ctx, 0.02, vec![pointer(minus, false)], &mut value);
        assert!(changed);
        assert!((value - 95.0).abs() < 0.01, "minus gave {value}");

        let plus = controls.plus.center();
        let _ = run_text_frame(
            &ctx,
            0.04,
            vec![egui::Event::PointerMoved(plus)],
            &mut value,
        );
        let _ = run_text_frame(
            &ctx,
            0.06,
            vec![egui::Event::PointerMoved(plus), pointer(plus, true)],
            &mut value,
        );
        let changed = run_text_frame(&ctx, 0.08, vec![pointer(plus, false)], &mut value);
        assert!(changed);
        assert!((value - 100.0).abs() < 0.01, "plus gave {value}");

        // Rail drag moves in 1% steps.
        let press = Pos2::new(text_track_x(110.0), 17.0);
        let _ = run_text_frame(
            &ctx,
            0.10,
            vec![egui::Event::PointerMoved(press), pointer(press, true)],
            &mut value,
        );
        assert!((value - 110.0).abs() < 0.01, "rail gave {value}");
        let moved = Pos2::new(text_track_x(111.0), 17.0);
        let changed = run_text_frame(
            &ctx,
            0.12,
            vec![egui::Event::PointerMoved(moved)],
            &mut value,
        );
        assert!(changed);
        assert!((value - 111.0).abs() < 0.01, "drag gave {value}");
    }
}
