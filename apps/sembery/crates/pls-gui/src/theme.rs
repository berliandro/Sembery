//! Material 3 / Material You design tokens and egui styling.

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Theme,
    ThemePreference, Vec2,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn is_dark(self) -> bool {
        matches!(self, ThemeMode::Dark)
    }

    pub fn palette(self) -> Palette {
        if self.is_dark() {
            Palette::dark()
        } else {
            Palette::light()
        }
    }
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub surface_container: Color32,
    pub surface_high: Color32,
    pub input_bg: Color32,
    pub primary: Color32,
    pub on_primary: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub secondary: Color32,
    pub secondary_container: Color32,
    pub on_secondary_container: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    pub outline: Color32,
    pub outline_variant: Color32,
    pub error: Color32,
    pub error_container: Color32,
    pub on_error_container: Color32,
    pub success: Color32,
    pub success_container: Color32,
    pub on_success_container: Color32,
    pub chart_teal: Color32,
    pub chart_amber: Color32,
    pub chart_rose: Color32,
    pub row_alt: Color32,
    pub shadow: Color32,
    pub nav_hover: Color32,
}

impl Palette {
    pub fn light() -> Self {
        Self {
            bg: Color32::from_rgb(0xF6, 0xF4, 0xFA),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_container: Color32::from_rgb(0xEF, 0xEC, 0xF5),
            surface_high: Color32::from_rgb(0xE7, 0xE3, 0xF0),
            input_bg: Color32::from_rgb(0xF3, 0xF1, 0xF8),
            primary: Color32::from_rgb(0x4A, 0x4B, 0xD8),
            on_primary: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            primary_container: Color32::from_rgb(0xE2, 0xE1, 0xFF),
            on_primary_container: Color32::from_rgb(0x1B, 0x1B, 0x6F),
            secondary: Color32::from_rgb(0x0F, 0x76, 0x6E),
            secondary_container: Color32::from_rgb(0xC9, 0xF2, 0xEC),
            on_secondary_container: Color32::from_rgb(0x06, 0x40, 0x3B),
            on_surface: Color32::from_rgb(0x1B, 0x1B, 0x23),
            on_surface_variant: Color32::from_rgb(0x5E, 0x5C, 0x6B),
            outline: Color32::from_rgb(0xB9, 0xB5, 0xC7),
            outline_variant: Color32::from_rgb(0xD9, 0xD5, 0xE3),
            error: Color32::from_rgb(0xB3, 0x26, 0x1E),
            error_container: Color32::from_rgb(0xFC, 0xE8, 0xE6),
            on_error_container: Color32::from_rgb(0x6B, 0x14, 0x0F),
            success: Color32::from_rgb(0x14, 0x6C, 0x43),
            success_container: Color32::from_rgb(0xD7, 0xF3, 0xE4),
            on_success_container: Color32::from_rgb(0x08, 0x3A, 0x22),
            chart_teal: Color32::from_rgb(0x0E, 0x8A, 0x7E),
            chart_amber: Color32::from_rgb(0xB4, 0x6A, 0x0A),
            chart_rose: Color32::from_rgb(0xB4, 0x3E, 0x6A),
            row_alt: Color32::from_rgb(0xF7, 0xF5, 0xFB),
            shadow: Color32::from_rgba_unmultiplied(0x1B, 0x1B, 0x23, 0x14),
            nav_hover: Color32::from_rgb(0xEC, 0xE9, 0xF6),
        }
    }

    pub fn dark() -> Self {
        Self {
            bg: Color32::from_rgb(0x12, 0x12, 0x18),
            surface: Color32::from_rgb(0x1B, 0x1B, 0x23),
            surface_container: Color32::from_rgb(0x24, 0x23, 0x2E),
            surface_high: Color32::from_rgb(0x2D, 0x2B, 0x39),
            input_bg: Color32::from_rgb(0x22, 0x21, 0x2B),
            primary: Color32::from_rgb(0xB9, 0xB8, 0xFF),
            on_primary: Color32::from_rgb(0x1D, 0x1D, 0x6B),
            primary_container: Color32::from_rgb(0x30, 0x30, 0x70),
            on_primary_container: Color32::from_rgb(0xE2, 0xE1, 0xFF),
            secondary: Color32::from_rgb(0x7D, 0xD8, 0xCD),
            secondary_container: Color32::from_rgb(0x0B, 0x4B, 0x45),
            on_secondary_container: Color32::from_rgb(0xC9, 0xF2, 0xEC),
            on_surface: Color32::from_rgb(0xE8, 0xE5, 0xF0),
            on_surface_variant: Color32::from_rgb(0xB4, 0xB0, 0xC4),
            outline: Color32::from_rgb(0x6B, 0x68, 0x7C),
            outline_variant: Color32::from_rgb(0x3A, 0x38, 0x48),
            error: Color32::from_rgb(0xFF, 0xB4, 0xAB),
            error_container: Color32::from_rgb(0x4A, 0x18, 0x14),
            on_error_container: Color32::from_rgb(0xFF, 0xDA, 0xD6),
            success: Color32::from_rgb(0x7D, 0xDB, 0xAE),
            success_container: Color32::from_rgb(0x0E, 0x3D, 0x28),
            on_success_container: Color32::from_rgb(0xD7, 0xF3, 0xE4),
            chart_teal: Color32::from_rgb(0x5C, 0xC4, 0xB8),
            chart_amber: Color32::from_rgb(0xE8, 0xB3, 0x5A),
            chart_rose: Color32::from_rgb(0xE8, 0x8B, 0xAE),
            row_alt: Color32::from_rgb(0x20, 0x1F, 0x29),
            shadow: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x40),
            nav_hover: Color32::from_rgb(0x28, 0x27, 0x34),
        }
    }

    pub fn card_shadow(&self) -> Shadow {
        Shadow {
            offset: [0, 2],
            blur: 10,
            spread: 0,
            color: self.shadow,
        }
    }
}

fn build_style(p: Palette, dark: bool) -> egui::Style {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = dark;
    visuals.override_text_color = Some(p.on_surface);
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.surface;
    visuals.extreme_bg_color = p.input_bg;
    visuals.faint_bg_color = p.row_alt;
    visuals.window_stroke = Stroke::new(1.0, p.outline_variant);
    visuals.window_corner_radius = CornerRadius::same(18);
    visuals.menu_corner_radius = CornerRadius::same(14);
    visuals.window_shadow = p.card_shadow();
    visuals.popup_shadow = p.card_shadow();
    visuals.selection = egui::style::Selection {
        bg_fill: p.primary_container,
        stroke: Stroke::new(1.0, p.primary),
    };
    visuals.hyperlink_color = p.primary;
    visuals.error_fg_color = p.error;
    visuals.warn_fg_color = p.chart_amber;

    let radius = CornerRadius::same(12);
    let widgets = &mut visuals.widgets;
    widgets.noninteractive = egui::style::WidgetVisuals {
        bg_fill: p.surface_container,
        weak_bg_fill: p.surface_container,
        bg_stroke: Stroke::new(1.0, p.outline_variant),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, p.on_surface),
        expansion: 0.0,
    };
    widgets.inactive = egui::style::WidgetVisuals {
        bg_fill: p.surface,
        weak_bg_fill: p.surface_container,
        bg_stroke: Stroke::new(1.0, p.outline_variant),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, p.on_surface),
        expansion: 0.0,
    };
    widgets.hovered = egui::style::WidgetVisuals {
        bg_fill: p.surface_high,
        weak_bg_fill: p.surface_high,
        bg_stroke: Stroke::new(1.5, p.primary),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, p.on_surface),
        expansion: 0.0,
    };
    widgets.active = egui::style::WidgetVisuals {
        bg_fill: p.primary_container,
        weak_bg_fill: p.primary_container,
        bg_stroke: Stroke::new(1.5, p.primary),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, p.on_primary_container),
        expansion: 0.0,
    };
    widgets.open = egui::style::WidgetVisuals {
        bg_fill: p.surface_high,
        weak_bg_fill: p.surface_high,
        bg_stroke: Stroke::new(1.0, p.outline),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, p.on_surface),
        expansion: 0.0,
    };

    let mut style = egui::Style {
        visuals,
        ..Default::default()
    };
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.window_margin = Margin::same(18);
    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::new(26.0, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(14.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(12.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        ),
    ]
    .into();
    style
}

/// Installs both Material 3 styles and activates the requested mode.
pub fn apply(ctx: &egui::Context, mode: ThemeMode) {
    ctx.set_style_of(Theme::Light, build_style(Palette::light(), false));
    ctx.set_style_of(Theme::Dark, build_style(Palette::dark(), true));
    ctx.set_theme(if mode.is_dark() {
        ThemePreference::Dark
    } else {
        ThemePreference::Light
    });
}
