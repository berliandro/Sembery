//! Reusable Material 3 styled widgets and hand-drawn line icons.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Margin, Pos2, Rect, Response,
    RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};

use crate::theme::Palette;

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
    Theme,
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
}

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
        Icon::Theme => {
            painter.circle_stroke(p(0.5, 0.5), 0.17 * w, sw);
            for i in 0..8 {
                let angle = std::f32::consts::TAU * i as f32 / 8.0;
                let inner = Pos2::new(0.5 + 0.27 * angle.cos(), 0.5 + 0.27 * angle.sin());
                let outer = Pos2::new(0.5 + 0.38 * angle.cos(), 0.5 + 0.38 * angle.sin());
                line(p(inner.x, inner.y), p(outer.x, outer.y));
            }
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
    let time = ui.style().animation_time;
    if time <= 0.0 {
        return if value { 1.0 } else { 0.0 };
    }
    ui.ctx()
        .animate_bool_with_time(id, value, (time * 1.8).clamp(0.08, 0.22))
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
            let mut fill = mix(p.primary, Color32::BLACK, 0.09 * hover_t);
            if pressed {
                fill = mix(fill, Color32::BLACK, 0.12);
            }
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
                    1.0 + 0.5 * hover_t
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
    let rect = if pressed {
        rect.translate(Vec2::new(0.0, 1.0))
    } else {
        rect
    };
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
    if response.clicked() {
        crate::sounds::play_tap();
    }
    response
}

pub fn primary_button_icon(ui: &mut Ui, p: &Palette, icon: Icon, label: &str) -> Response {
    button_impl(ui, p, Some(icon), label, ButtonStyle::Primary, true, 38.0)
}

pub fn tonal_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    button_impl(ui, p, None, label, ButtonStyle::Tonal, true, 34.0)
}

pub fn tonal_button_icon(ui: &mut Ui, p: &Palette, icon: Icon, label: &str) -> Response {
    button_impl(ui, p, Some(icon), label, ButtonStyle::Tonal, true, 36.0)
}

pub fn outlined_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    button_impl(ui, p, None, label, ButtonStyle::Outlined, true, 34.0)
}

pub fn outlined_button_icon(ui: &mut Ui, p: &Palette, icon: Icon, label: &str) -> Response {
    button_impl(ui, p, Some(icon), label, ButtonStyle::Outlined, true, 36.0)
}

pub fn danger_button(ui: &mut Ui, p: &Palette, icon: Option<Icon>, label: &str) -> Response {
    button_impl(ui, p, icon, label, ButtonStyle::Danger, true, 34.0)
}

pub fn disabled_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    button_impl(ui, p, None, label, ButtonStyle::Outlined, false, 34.0)
}

pub fn icon_button(ui: &mut Ui, p: &Palette, icon: Icon, tooltip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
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
        return response.on_hover_text(tooltip);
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
    if response.clicked() {
        crate::sounds::play_tap();
    }
    response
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

pub fn render_table(
    ui: &mut Ui,
    p: &Palette,
    id: &str,
    headers: &[String],
    rows: &[Vec<String>],
    max_rows: usize,
) {
    if rows.is_empty() {
        ui.label(
            RichText::new("Nothing to show yet.")
                .size(13.0)
                .color(p.on_surface_variant),
        );
        return;
    }
    let shown = rows.len().min(max_rows);
    egui::ScrollArea::horizontal()
        .id_salt((id, "scroll"))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            egui::Grid::new((id, "grid"))
                .striped(true)
                .spacing([20.0, 7.0])
                .show(ui, |ui| {
                    for header in headers {
                        ui.label(
                            RichText::new(header.to_uppercase())
                                .size(11.0)
                                .strong()
                                .color(p.on_surface_variant),
                        );
                    }
                    ui.end_row();
                    for row in rows.iter().take(shown) {
                        for (column, cell) in row.iter().enumerate() {
                            let numeric = cell.parse::<f64>().is_ok()
                                || matches!(cell.as_str(), "n/a" | "NaN" | "true" | "false");
                            if column == 0 && !numeric {
                                ui.label(RichText::new(cell).size(13.5).color(p.on_surface));
                            } else if numeric {
                                ui.label(
                                    RichText::new(cell)
                                        .monospace()
                                        .size(13.0)
                                        .color(p.on_surface),
                                );
                            } else {
                                ui.label(
                                    RichText::new(cell).size(13.5).color(p.on_surface_variant),
                                );
                            }
                        }
                        ui.end_row();
                    }
                });
        });
    if rows.len() > shown {
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("Showing the first {shown} of {} rows.", rows.len()))
                .size(12.0)
                .color(p.on_surface_variant),
        );
    }
}

pub fn field_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(
        RichText::new(text)
            .size(12.0)
            .strong()
            .color(p.on_surface_variant),
    );
}

pub fn stat_tile(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, value: &str, hint: &str) {
    egui::Frame::NONE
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
