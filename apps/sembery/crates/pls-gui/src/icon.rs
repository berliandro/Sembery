//! Embedded Sembery brand icon.
//!
//! The source mark lives in `assets/sembery-app-icon.svg` (cherry square) and
//! the transparent glyph variants live in `sembery-mark-cherry.svg` and
//! `sembery-mark-white.svg`. A 256 px PNG is pre-rasterized from the square SVG
//! and embedded so the GUI needs no SVG rasterizer at runtime; the Windows
//! `.ico` and `.res` next to it provide the window/taskbar and executable icons.

use eframe::egui::{ColorImage, IconData};

const PNG_BYTES: &[u8] = include_bytes!("../assets/sembery-app-icon-256.png");
pub const SIZE: usize = 256;

fn decode() -> image::RgbaImage {
    image::load_from_memory(PNG_BYTES)
        .expect("embedded Sembery app icon is a valid PNG")
        .to_rgba8()
}

/// Builds the 256x256 RGBA window/taskbar icon from the embedded brand mark.
pub fn app_icon() -> IconData {
    let image = decode();
    let (width, height) = image.dimensions();
    debug_assert_eq!(width as usize, SIZE);
    debug_assert_eq!(height as usize, SIZE);
    IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

/// Egui texture source for in-app uses (nav rail brand and Settings About card).
pub fn app_icon_color_image() -> ColorImage {
    let image = decode();
    let (width, height) = image.dimensions();
    ColorImage::from_rgba_unmultiplied([width as usize, height as usize], image.as_raw())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_icon_matches_new_brand_mark() {
        let icon = app_icon();
        assert_eq!(icon.width as usize, SIZE);
        assert_eq!(icon.height as usize, SIZE);
        assert_eq!(icon.rgba.len(), SIZE * SIZE * 4);
        let pixel = |x: usize, y: usize| {
            let index = (y * SIZE + x) * 4;
            [
                icon.rgba[index],
                icon.rgba[index + 1],
                icon.rgba[index + 2],
                icon.rgba[index + 3],
            ]
        };
        // Square full-bleed cherry background (#C24641 = 194, 70, 65), opaque.
        assert_eq!(pixel(0, 0), [194, 70, 65, 255]);
        assert_eq!(pixel(SIZE - 1, SIZE - 1), [194, 70, 65, 255]);
        // The white node/path mark covers a large part of the tile.
        let white = icon
            .rgba
            .chunks_exact(4)
            .filter(|pixel| pixel[0] > 245 && pixel[1] > 245 && pixel[2] > 245)
            .count();
        assert!(
            white > SIZE * SIZE / 8,
            "expected white brand mark pixels, got {white}"
        );
        let color = app_icon_color_image();
        assert_eq!(color.resolution(), [SIZE, SIZE]);
    }
}
