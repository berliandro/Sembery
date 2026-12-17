//! Theme sets, Material 3 / Material You tokens, procedural matte texture
//! support, high-contrast adjustment, font scaling and egui styling.

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Theme,
    ThemePreference, Vec2,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeSet {
    #[default]
    #[serde(rename = "sembery", alias = "classic")]
    Sembery,
    AshGrey,
    MatteCarbon,
    Nightfall,
    Meteorite,
    Aurora,
    Sage,
    ColorblindDark,
}

impl ThemeSet {
    pub const ALL: [ThemeSet; 8] = [
        ThemeSet::Sembery,
        ThemeSet::AshGrey,
        ThemeSet::MatteCarbon,
        ThemeSet::Nightfall,
        ThemeSet::Meteorite,
        ThemeSet::Aurora,
        ThemeSet::Sage,
        ThemeSet::ColorblindDark,
    ];

    pub fn parse(text: &str) -> Option<Self> {
        let normalized = text.trim().to_lowercase().replace('_', "-");
        match normalized.as_str() {
            "sembery" | "classic" | "light" => Some(ThemeSet::Sembery),
            "ash-grey" | "ashgrey" | "ash" => Some(ThemeSet::AshGrey),
            "matte-carbon" | "mattecarbon" | "carbon" => Some(ThemeSet::MatteCarbon),
            "nightfall" | "dark" => Some(ThemeSet::Nightfall),
            "meteorite" => Some(ThemeSet::Meteorite),
            "aurora" => Some(ThemeSet::Aurora),
            "sage" => Some(ThemeSet::Sage),
            "colorblind-dark" | "colorblind" | "color-blind-dark" => Some(ThemeSet::ColorblindDark),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeSet::Sembery => "Sembery",
            ThemeSet::AshGrey => "Ash grey",
            ThemeSet::MatteCarbon => "Matte carbon",
            ThemeSet::Nightfall => "Nightfall",
            ThemeSet::Meteorite => "Meteorite",
            ThemeSet::Aurora => "Aurora",
            ThemeSet::Sage => "Sage",
            ThemeSet::ColorblindDark => "Colorblind dark",
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(
            self,
            ThemeSet::MatteCarbon
                | ThemeSet::Nightfall
                | ThemeSet::Meteorite
                | ThemeSet::ColorblindDark
        )
    }

    pub fn palette(self, high_contrast: bool) -> Palette {
        let palette = match self {
            ThemeSet::Sembery => Palette::sembery(),
            ThemeSet::AshGrey => Palette::ash_grey(),
            ThemeSet::MatteCarbon => Palette::matte_carbon(),
            ThemeSet::Nightfall => Palette::nightfall(),
            ThemeSet::Meteorite => Palette::meteorite(),
            ThemeSet::Aurora => Palette::aurora(),
            ThemeSet::Sage => Palette::sage(),
            ThemeSet::ColorblindDark => Palette::colorblind_dark(),
        };
        if high_contrast {
            palette.high_contrast()
        } else {
            palette
        }
    }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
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
    pub primary_hover: Color32,
    pub primary_pressed: Color32,
    pub on_primary: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub secondary: Color32,
    pub secondary_container: Color32,
    pub on_secondary_container: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    /// Low-emphasis text and icon tone (muted hints, placeholders).
    pub muted: Color32,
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
    /// Procedural matte grain enabled (Matte carbon / Meteorite).
    pub texture: bool,
    pub high_contrast: bool,
}

impl Palette {
    #[allow(clippy::too_many_arguments)]
    fn build(
        bg: Color32,
        surface: Color32,
        surface_container: Color32,
        surface_high: Color32,
        input_bg: Color32,
        primary: Color32,
        on_primary: Color32,
        primary_container: Color32,
        on_primary_container: Color32,
        secondary: Color32,
        secondary_container: Color32,
        on_secondary_container: Color32,
        on_surface: Color32,
        on_surface_variant: Color32,
        outline: Color32,
        outline_variant: Color32,
        error: Color32,
        error_container: Color32,
        on_error_container: Color32,
        success: Color32,
        success_container: Color32,
        on_success_container: Color32,
        chart_teal: Color32,
        chart_amber: Color32,
        chart_rose: Color32,
        row_alt: Color32,
        shadow: Color32,
        nav_hover: Color32,
        texture: bool,
    ) -> Self {
        Self {
            bg,
            surface,
            surface_container,
            surface_high,
            input_bg,
            primary,
            primary_hover: mix(primary, Color32::BLACK, 0.09),
            primary_pressed: mix(primary, Color32::BLACK, 0.19),
            on_primary,
            primary_container,
            on_primary_container,
            secondary,
            secondary_container,
            on_secondary_container,
            on_surface,
            on_surface_variant,
            muted: mix(on_surface_variant, outline, 0.35),
            outline,
            outline_variant,
            error,
            error_container,
            on_error_container,
            success,
            success_container,
            on_success_container,
            chart_teal,
            chart_amber,
            chart_rose,
            row_alt,
            shadow,
            nav_hover,
            texture,
            high_contrast: false,
        }
    }

    /// Sembery cherry light palette. White stays dominant (60-30-10: white,
    /// warm blush neutral surfaces, cherry accent); ink and secondary text
    /// are warm neutral so they sit naturally beside the accent.
    fn sembery() -> Self {
        let mut palette = Self::build(
            // background (#FFFFFF)
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            // surface (#FFFFFF)
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            // subtle surface (#FAF7F6)
            Color32::from_rgb(0xFA, 0xF7, 0xF6),
            // raised warm surface (derived from the soft tint)
            Color32::from_rgb(0xF3, 0xE9, 0xE7),
            // input background (#FAF7F6)
            Color32::from_rgb(0xFA, 0xF7, 0xF6),
            // primary cherry (#C24641)
            Color32::from_rgb(0xC2, 0x46, 0x41),
            // on primary (#FFFFFF)
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            // soft tint / primary container (#F6E5E4)
            Color32::from_rgb(0xF6, 0xE5, 0xE4),
            // ink on soft tint (#221D1C)
            Color32::from_rgb(0x22, 0x1D, 0x1C),
            // secondary text (#6B5F5D)
            Color32::from_rgb(0x6B, 0x5F, 0x5D),
            // secondary container (soft blush)
            Color32::from_rgb(0xF6, 0xE5, 0xE4),
            Color32::from_rgb(0x22, 0x1D, 0x1C),
            // ink (#221D1C)
            Color32::from_rgb(0x22, 0x1D, 0x1C),
            // secondary text (#6B5F5D)
            Color32::from_rgb(0x6B, 0x5F, 0x5D),
            // border (#E7DDDC)
            Color32::from_rgb(0xE7, 0xDD, 0xDC),
            // border tint (#E9CBC9)
            Color32::from_rgb(0xE9, 0xCB, 0xC9),
            Color32::from_rgb(0xB3, 0x26, 0x1E),
            Color32::from_rgb(0xFC, 0xE8, 0xE6),
            Color32::from_rgb(0x6B, 0x14, 0x0F),
            Color32::from_rgb(0x14, 0x6C, 0x43),
            Color32::from_rgb(0xD7, 0xF3, 0xE4),
            Color32::from_rgb(0x08, 0x3A, 0x22),
            Color32::from_rgb(0x2F, 0x7F, 0x76),
            Color32::from_rgb(0xB4, 0x6A, 0x0A),
            Color32::from_rgb(0xB4, 0x3E, 0x6A),
            // alternate row (#FAF7F6)
            Color32::from_rgb(0xFA, 0xF7, 0xF6),
            Color32::from_rgba_unmultiplied(0x22, 0x1D, 0x1C, 0x14),
            Color32::from_rgb(0xF6, 0xE5, 0xE4),
            false,
        );
        palette.primary_hover = Color32::from_rgb(0xA6, 0x3A, 0x36);
        palette.primary_pressed = Color32::from_rgb(0x8C, 0x30, 0x2D);
        palette.muted = Color32::from_rgb(0x9A, 0x8D, 0x8B);
        palette
    }

    fn ash_grey() -> Self {
        Self::build(
            Color32::from_rgb(0xEB, 0xED, 0xEF),
            Color32::from_rgb(0xF9, 0xFA, 0xFB),
            Color32::from_rgb(0xE1, 0xE4, 0xE7),
            Color32::from_rgb(0xD4, 0xD8, 0xDC),
            Color32::from_rgb(0xEF, 0xF1, 0xF3),
            Color32::from_rgb(0x3F, 0x5D, 0x7D),
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            Color32::from_rgb(0xD5, 0xE2, 0xEE),
            Color32::from_rgb(0x1D, 0x33, 0x49),
            Color32::from_rgb(0x5C, 0x6B, 0x73),
            Color32::from_rgb(0xD8, 0xE0, 0xE4),
            Color32::from_rgb(0x25, 0x32, 0x38),
            Color32::from_rgb(0x1B, 0x1E, 0x21),
            Color32::from_rgb(0x58, 0x5F, 0x66),
            Color32::from_rgb(0xA6, 0xAE, 0xB5),
            Color32::from_rgb(0xCE, 0xD4, 0xD9),
            Color32::from_rgb(0xB3, 0x26, 0x1E),
            Color32::from_rgb(0xFA, 0xE7, 0xE5),
            Color32::from_rgb(0x60, 0x14, 0x0F),
            Color32::from_rgb(0x1F, 0x6B, 0x4A),
            Color32::from_rgb(0xD6, 0xF0, 0xE2),
            Color32::from_rgb(0x0B, 0x36, 0x24),
            Color32::from_rgb(0x2F, 0x7F, 0x76),
            Color32::from_rgb(0xA8, 0x74, 0x24),
            Color32::from_rgb(0xA4, 0x48, 0x5C),
            Color32::from_rgb(0xF1, 0xF3, 0xF5),
            Color32::from_rgba_unmultiplied(0x1B, 0x1E, 0x21, 0x18),
            Color32::from_rgb(0xDD, 0xE1, 0xE5),
            false,
        )
    }

    fn matte_carbon() -> Self {
        Self::build(
            Color32::from_rgb(0x14, 0x16, 0x18),
            Color32::from_rgb(0x1D, 0x20, 0x23),
            Color32::from_rgb(0x26, 0x2A, 0x2E),
            Color32::from_rgb(0x30, 0x35, 0x3A),
            Color32::from_rgb(0x22, 0x25, 0x29),
            Color32::from_rgb(0xD6, 0xF0, 0x6E),
            Color32::from_rgb(0x18, 0x20, 0x04),
            Color32::from_rgb(0x32, 0x40, 0x1C),
            Color32::from_rgb(0xE7, 0xF8, 0xBD),
            Color32::from_rgb(0x9C, 0xCF, 0xD8),
            Color32::from_rgb(0x1F, 0x3F, 0x45),
            Color32::from_rgb(0xD2, 0xF3, 0xF7),
            Color32::from_rgb(0xEC, 0xEE, 0xF0),
            Color32::from_rgb(0xB1, 0xB7, 0xBD),
            Color32::from_rgb(0x7A, 0x83, 0x8A),
            Color32::from_rgb(0x3B, 0x41, 0x47),
            Color32::from_rgb(0xFF, 0xB4, 0xAB),
            Color32::from_rgb(0x4A, 0x1A, 0x16),
            Color32::from_rgb(0xFF, 0xDA, 0xD6),
            Color32::from_rgb(0x8A, 0xDF, 0xAE),
            Color32::from_rgb(0x12, 0x3F, 0x2B),
            Color32::from_rgb(0xD7, 0xF3, 0xE4),
            Color32::from_rgb(0x7F, 0xD4, 0xC1),
            Color32::from_rgb(0xE8, 0xC4, 0x68),
            Color32::from_rgb(0xE8, 0x9A, 0xB0),
            Color32::from_rgb(0x22, 0x25, 0x29),
            Color32::from_rgba_unmultiplied(0, 0, 0, 0x52),
            Color32::from_rgb(0x2B, 0x30, 0x35),
            true,
        )
    }

    fn nightfall() -> Self {
        Self::build(
            Color32::from_rgb(0x0D, 0x12, 0x21),
            Color32::from_rgb(0x15, 0x1C, 0x30),
            Color32::from_rgb(0x1D, 0x26, 0x40),
            Color32::from_rgb(0x27, 0x32, 0x51),
            Color32::from_rgb(0x1A, 0x22, 0x38),
            Color32::from_rgb(0x9C, 0xB9, 0xFF),
            Color32::from_rgb(0x0B, 0x1A, 0x45),
            Color32::from_rgb(0x27, 0x3C, 0x77),
            Color32::from_rgb(0xDC, 0xE6, 0xFF),
            Color32::from_rgb(0x7F, 0xD3, 0xE0),
            Color32::from_rgb(0x17, 0x3F, 0x4B),
            Color32::from_rgb(0xCF, 0xF5, 0xFA),
            Color32::from_rgb(0xE6, 0xEC, 0xFA),
            Color32::from_rgb(0xAE, 0xB9, 0xD4),
            Color32::from_rgb(0x77, 0x84, 0xA6),
            Color32::from_rgb(0x2E, 0x3A, 0x5A),
            Color32::from_rgb(0xFF, 0xB4, 0xAB),
            Color32::from_rgb(0x5A, 0x1D, 0x18),
            Color32::from_rgb(0xFF, 0xDA, 0xD6),
            Color32::from_rgb(0x8C, 0xE0, 0xB8),
            Color32::from_rgb(0x12, 0x40, 0x2D),
            Color32::from_rgb(0xD6, 0xF5, 0xE6),
            Color32::from_rgb(0x6F, 0xD2, 0xC4),
            Color32::from_rgb(0xF0, 0xC0, 0x6A),
            Color32::from_rgb(0xF0, 0x9D, 0xB7),
            Color32::from_rgb(0x19, 0x21, 0x35),
            Color32::from_rgba_unmultiplied(0, 0, 0, 0x55),
            Color32::from_rgb(0x20, 0x2A, 0x46),
            false,
        )
    }

    fn meteorite() -> Self {
        Self::build(
            Color32::from_rgb(0x10, 0x0F, 0x0E),
            Color32::from_rgb(0x1B, 0x19, 0x17),
            Color32::from_rgb(0x24, 0x21, 0x1E),
            Color32::from_rgb(0x2F, 0x2B, 0x27),
            Color32::from_rgb(0x20, 0x1D, 0x1A),
            Color32::from_rgb(0xE3, 0xB3, 0x8A),
            Color32::from_rgb(0x3F, 0x24, 0x12),
            Color32::from_rgb(0x4C, 0x33, 0x22),
            Color32::from_rgb(0xFB, 0xE1, 0xCC),
            Color32::from_rgb(0xA7, 0xB5, 0xA4),
            Color32::from_rgb(0x2F, 0x3B, 0x2F),
            Color32::from_rgb(0xDC, 0xE9, 0xD8),
            Color32::from_rgb(0xEF, 0xE8, 0xE1),
            Color32::from_rgb(0xBE, 0xB2, 0xA7),
            Color32::from_rgb(0x88, 0x7B, 0x6F),
            Color32::from_rgb(0x40, 0x39, 0x32),
            Color32::from_rgb(0xFF, 0xB4, 0xAB),
            Color32::from_rgb(0x4A, 0x1A, 0x16),
            Color32::from_rgb(0xFF, 0xDA, 0xD6),
            Color32::from_rgb(0x9A, 0xD6, 0xB0),
            Color32::from_rgb(0x1E, 0x3D, 0x2B),
            Color32::from_rgb(0xDD, 0xF3, 0xE4),
            Color32::from_rgb(0x86, 0xC7, 0xBB),
            Color32::from_rgb(0xE4, 0xB2, 0x6C),
            Color32::from_rgb(0xD8, 0x94, 0x9C),
            Color32::from_rgb(0x20, 0x1D, 0x1A),
            Color32::from_rgba_unmultiplied(0, 0, 0, 0x5A),
            Color32::from_rgb(0x2A, 0x25, 0x21),
            true,
        )
    }

    fn aurora() -> Self {
        Self::build(
            Color32::from_rgb(0xEB, 0xF4, 0xF3),
            Color32::from_rgb(0xFC, 0xFF, 0xFE),
            Color32::from_rgb(0xDE, 0xEE, 0xEB),
            Color32::from_rgb(0xCF, 0xE4, 0xE0),
            Color32::from_rgb(0xE7, 0xF2, 0xF0),
            Color32::from_rgb(0x25, 0x63, 0xA8),
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            Color32::from_rgb(0xD3, 0xE7, 0xFB),
            Color32::from_rgb(0x0B, 0x2C, 0x50),
            Color32::from_rgb(0x3B, 0x8A, 0x7A),
            Color32::from_rgb(0xCF, 0xF0, 0xE7),
            Color32::from_rgb(0x0E, 0x3B, 0x33),
            Color32::from_rgb(0x0F, 0x22, 0x24),
            Color32::from_rgb(0x4F, 0x64, 0x68),
            Color32::from_rgb(0x8F, 0xA7, 0xAA),
            Color32::from_rgb(0xC6, 0xD9, 0xDA),
            Color32::from_rgb(0xB3, 0x26, 0x1E),
            Color32::from_rgb(0xFC, 0xE8, 0xE6),
            Color32::from_rgb(0x6B, 0x14, 0x0F),
            Color32::from_rgb(0x14, 0x6C, 0x43),
            Color32::from_rgb(0xD7, 0xF3, 0xE4),
            Color32::from_rgb(0x08, 0x3A, 0x22),
            Color32::from_rgb(0x2A, 0x91, 0x82),
            Color32::from_rgb(0xC0, 0x8A, 0x2E),
            Color32::from_rgb(0xB5, 0x52, 0x77),
            Color32::from_rgb(0xE7, 0xF2, 0xF0),
            Color32::from_rgba_unmultiplied(0x0F, 0x22, 0x24, 0x14),
            Color32::from_rgb(0xE1, 0xEF, 0xED),
            false,
        )
    }

    fn sage() -> Self {
        Self::build(
            Color32::from_rgb(0xF1, 0xF4, 0xED),
            Color32::from_rgb(0xFC, 0xFD, 0xF9),
            Color32::from_rgb(0xE6, 0xEC, 0xE1),
            Color32::from_rgb(0xDA, 0xE3, 0xD4),
            Color32::from_rgb(0xED, 0xF1, 0xE8),
            Color32::from_rgb(0x4E, 0x6E, 0x4A),
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            Color32::from_rgb(0xD6, 0xE9, 0xD1),
            Color32::from_rgb(0x17, 0x30, 0x1A),
            Color32::from_rgb(0x7B, 0x6A, 0x4B),
            Color32::from_rgb(0xEF, 0xE4, 0xCF),
            Color32::from_rgb(0x3A, 0x2E, 0x15),
            Color32::from_rgb(0x1C, 0x23, 0x1A),
            Color32::from_rgb(0x57, 0x63, 0x53),
            Color32::from_rgb(0x97, 0xA5, 0x91),
            Color32::from_rgb(0xCF, 0xD9, 0xC9),
            Color32::from_rgb(0xB3, 0x26, 0x1E),
            Color32::from_rgb(0xFC, 0xE8, 0xE6),
            Color32::from_rgb(0x6B, 0x14, 0x0F),
            Color32::from_rgb(0x14, 0x6C, 0x43),
            Color32::from_rgb(0xD7, 0xF3, 0xE4),
            Color32::from_rgb(0x08, 0x3A, 0x22),
            Color32::from_rgb(0x3C, 0x85, 0x7A),
            Color32::from_rgb(0xB7, 0x82, 0x32),
            Color32::from_rgb(0xB0, 0x5D, 0x74),
            Color32::from_rgb(0xF4, 0xF7, 0xF0),
            Color32::from_rgba_unmultiplied(0x1C, 0x23, 0x1A, 0x14),
            Color32::from_rgb(0xE9, 0xF0, 0xE4),
            false,
        )
    }

    fn colorblind_dark() -> Self {
        Self::build(
            Color32::from_rgb(0x0C, 0x10, 0x16),
            Color32::from_rgb(0x15, 0x1A, 0x21),
            Color32::from_rgb(0x1E, 0x25, 0x2F),
            Color32::from_rgb(0x29, 0x32, 0x3E),
            Color32::from_rgb(0x1A, 0x21, 0x2B),
            Color32::from_rgb(0x56, 0xB4, 0xE9),
            Color32::from_rgb(0x04, 0x26, 0x3A),
            Color32::from_rgb(0x12, 0x3A, 0x52),
            Color32::from_rgb(0xD8, 0xF0, 0xFF),
            Color32::from_rgb(0xE6, 0x9F, 0x00),
            Color32::from_rgb(0x4A, 0x36, 0x08),
            Color32::from_rgb(0xFF, 0xE8, 0xB8),
            Color32::from_rgb(0xF0, 0xF3, 0xF6),
            Color32::from_rgb(0xB8, 0xC2, 0xCC),
            Color32::from_rgb(0x8A, 0x96, 0xA3),
            Color32::from_rgb(0x3A, 0x45, 0x52),
            Color32::from_rgb(0xD5, 0x5E, 0x00),
            Color32::from_rgb(0x55, 0x1F, 0x00),
            Color32::from_rgb(0xFF, 0xE0, 0xCC),
            Color32::from_rgb(0x00, 0x9E, 0x73),
            Color32::from_rgb(0x0B, 0x3D, 0x2E),
            Color32::from_rgb(0xC9, 0xF5, 0xE4),
            Color32::from_rgb(0x56, 0xB4, 0xE9),
            Color32::from_rgb(0xE6, 0x9F, 0x00),
            Color32::from_rgb(0xCC, 0x79, 0xA7),
            Color32::from_rgb(0x19, 0x20, 0x29),
            Color32::from_rgba_unmultiplied(0, 0, 0, 0x55),
            Color32::from_rgb(0x23, 0x2C, 0x37),
            false,
        )
    }

    /// Strengthens borders, text contrast and shadow for high-contrast use.
    pub fn high_contrast(mut self) -> Self {
        self.high_contrast = true;
        self.on_surface_variant = mix(self.on_surface_variant, self.on_surface, 0.65);
        self.outline = mix(self.outline, self.on_surface, 0.55);
        self.outline_variant = mix(self.outline_variant, self.on_surface, 0.45);
        self.shadow = Color32::from_rgba_unmultiplied(0, 0, 0, 0x80);
        self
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

fn build_style(p: Palette, dark: bool, font_scale: f32) -> egui::Style {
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
    visuals.window_stroke = Stroke::new(if p.high_contrast { 1.6 } else { 1.0 }, p.outline_variant);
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
    let border = if p.high_contrast { 1.5 } else { 1.0 };
    let hover_border = if p.high_contrast { 2.0 } else { 1.5 };
    let widgets = &mut visuals.widgets;
    widgets.noninteractive = egui::style::WidgetVisuals {
        bg_fill: p.surface_container,
        weak_bg_fill: p.surface_container,
        bg_stroke: Stroke::new(border, p.outline_variant),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, p.on_surface),
        expansion: 0.0,
    };
    widgets.inactive = egui::style::WidgetVisuals {
        bg_fill: p.surface,
        weak_bg_fill: p.surface_container,
        bg_stroke: Stroke::new(border, p.outline_variant),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, p.on_surface),
        expansion: 0.0,
    };
    widgets.hovered = egui::style::WidgetVisuals {
        bg_fill: p.surface_high,
        weak_bg_fill: p.surface_high,
        bg_stroke: Stroke::new(hover_border, p.primary),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, p.on_surface),
        expansion: 0.0,
    };
    widgets.active = egui::style::WidgetVisuals {
        bg_fill: p.primary_container,
        weak_bg_fill: p.primary_container,
        bg_stroke: Stroke::new(hover_border, p.primary),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, p.on_primary_container),
        expansion: 0.0,
    };
    widgets.open = egui::style::WidgetVisuals {
        bg_fill: p.surface_high,
        weak_bg_fill: p.surface_high,
        bg_stroke: Stroke::new(border, p.outline),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, p.on_surface),
        expansion: 0.0,
    };

    let scale = font_scale.clamp(0.8, 1.5);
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
            FontId::new(26.0 * scale, FontFamily::Proportional),
        ),
        (
            TextStyle::Body,
            FontId::new(14.0 * scale, FontFamily::Proportional),
        ),
        (
            TextStyle::Button,
            FontId::new(14.0 * scale, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(12.0 * scale, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(13.0 * scale, FontFamily::Monospace),
        ),
    ]
    .into();
    style
}

/// Installs the theme styles (light and dark slots) and activates the
/// requested theme set, contrast mode and font scale.
pub fn apply(ctx: &egui::Context, theme: ThemeSet, high_contrast: bool, font_scale: f32) {
    let dark = theme.is_dark();
    let palette = theme.palette(high_contrast);
    let style = build_style(palette, dark, font_scale);
    if dark {
        ctx.set_style_of(Theme::Dark, style);
        ctx.set_style_of(
            Theme::Light,
            build_style(ThemeSet::Sembery.palette(false), false, font_scale),
        );
        ctx.set_theme(ThemePreference::Dark);
    } else {
        ctx.set_style_of(Theme::Light, style);
        ctx.set_style_of(
            Theme::Dark,
            build_style(ThemeSet::Nightfall.palette(false), true, font_scale),
        );
        ctx.set_theme(ThemePreference::Light);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(color: Color32) -> [u8; 3] {
        [color.r(), color.g(), color.b()]
    }

    #[test]
    fn sembery_theme_is_cherry_and_keeps_legacy_aliases() {
        assert_eq!(ThemeSet::Sembery.label(), "Sembery");
        assert_eq!(ThemeSet::parse("sembery"), Some(ThemeSet::Sembery));
        assert_eq!(ThemeSet::parse("classic"), Some(ThemeSet::Sembery));
        assert_eq!(ThemeSet::parse("light"), Some(ThemeSet::Sembery));
        // Existing preference files stored "classic" before the rename.
        let legacy: ThemeSet = serde_json::from_str("\"classic\"").unwrap();
        assert_eq!(legacy, ThemeSet::Sembery);
        let saved: ThemeSet = serde_json::from_str("\"sembery\"").unwrap();
        assert_eq!(saved, ThemeSet::Sembery);

        let palette = ThemeSet::Sembery.palette(false);
        assert_eq!(rgb(palette.bg), [0xFF, 0xFF, 0xFF]);
        assert_eq!(rgb(palette.surface), [0xFF, 0xFF, 0xFF]);
        assert_eq!(rgb(palette.surface_container), [0xFA, 0xF7, 0xF6]);
        assert_eq!(rgb(palette.primary), [0xC2, 0x46, 0x41]);
        assert_eq!(rgb(palette.primary_hover), [0xA6, 0x3A, 0x36]);
        assert_eq!(rgb(palette.primary_pressed), [0x8C, 0x30, 0x2D]);
        assert_eq!(rgb(palette.primary_container), [0xF6, 0xE5, 0xE4]);
        assert_eq!(rgb(palette.outline_variant), [0xE9, 0xCB, 0xC9]);
        assert_eq!(rgb(palette.on_surface), [0x22, 0x1D, 0x1C]);
        assert_eq!(rgb(palette.on_surface_variant), [0x6B, 0x5F, 0x5D]);
        assert_eq!(rgb(palette.muted), [0x9A, 0x8D, 0x8B]);
        assert_eq!(rgb(palette.outline), [0xE7, 0xDD, 0xDC]);
        assert!(!palette.texture);
    }
}
