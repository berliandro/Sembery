//! Code-drawn application icon (no raster assets): a rounded indigo-teal tile
//! with the Sembery path-model glyph, generated once at startup for the
//! taskbar and window title bar.

use eframe::egui::IconData;

const SIZE: usize = 256;
const SAMPLES: usize = 3;

fn rounded_rect_distance(x: f32, y: f32, half: f32, radius: f32) -> f32 {
    let dx = (x.abs() - (half - radius)).max(0.0);
    let dy = (y.abs() - (half - radius)).max(0.0);
    (dx * dx + dy * dy).sqrt() - radius
}

fn circle_distance(px: f32, py: f32, cx: f32, cy: f32, radius: f32) -> f32 {
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - radius
}

fn segment_distance(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let length_sq = dx * dx + dy * dy;
    let t = if length_sq > 0.0 {
        (((px - ax) * dx + (py - ay) * dy) / length_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (qx, qy) = (ax + dx * t, ay + dy * t);
    ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
}

fn sample(u: f32, v: f32) -> [f32; 4] {
    // Coordinates in 0..1 with origin at top-left.
    let x = u - 0.5;
    let y = v - 0.5;
    let tile = rounded_rect_distance(x, y, 0.44, 0.15);
    let tile_alpha = (-tile * SIZE as f32 * 1.2).clamp(0.0, 1.0);
    if tile_alpha <= 0.0 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    let diagonal = ((u * 0.55 + v * 0.45) - 0.25).clamp(0.0, 1.0);
    let mut r = 0.29 + (0.06 - 0.29) * diagonal;
    let mut g = 0.29 + (0.46 - 0.29) * diagonal;
    let mut b = 0.85 + (0.43 - 0.85) * diagonal;
    // Subtle top-left sheen.
    let sheen = (1.0 - (u + v) * 0.9).clamp(0.0, 1.0).powi(2) * 0.16;
    r += (1.0 - r) * sheen;
    g += (1.0 - g) * sheen;
    b += (1.0 - b) * sheen;
    // Glyph: three nodes and two structural paths.
    let aa = 1.0 / SIZE as f32 * 1.5;
    let strokes = [
        segment_distance(u, v, 0.31, 0.38, 0.72, 0.28),
        segment_distance(u, v, 0.31, 0.38, 0.68, 0.72),
        segment_distance(u, v, 0.72, 0.28, 0.68, 0.72),
    ];
    let mut glyph = 0.0f32;
    for distance in strokes {
        glyph = glyph.max((0.022 - distance) / aa);
    }
    for (cx, cy) in [(0.31, 0.38), (0.72, 0.28), (0.68, 0.72)] {
        let distance = circle_distance(u, v, cx, cy, 0.072);
        glyph = glyph.max((-distance) / aa);
    }
    let glyph = glyph.clamp(0.0, 1.0);
    r += (0.98 - r) * glyph;
    g += (0.98 - g) * glyph;
    b += (1.0 - b) * glyph;
    [r * tile_alpha, g * tile_alpha, b * tile_alpha, tile_alpha]
}

/// Builds the 256x256 RGBA app icon procedurally with supersampling.
pub fn app_icon() -> IconData {
    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);
    let step = 1.0 / (SIZE * SAMPLES) as f32;
    for py in 0..SIZE {
        for px in 0..SIZE {
            let mut sum = [0.0f32; 4];
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let u = (px * SAMPLES + sx) as f32 * step;
                    let v = (py * SAMPLES + sy) as f32 * step;
                    let s = sample(u, v);
                    for index in 0..4 {
                        sum[index] += s[index];
                    }
                }
            }
            let count = (SAMPLES * SAMPLES) as f32;
            let alpha = (sum[3] / count).clamp(0.0, 1.0);
            let inv = if alpha > 0.001 {
                1.0 / (sum[3] / count)
            } else {
                0.0
            };
            // sample() returns premultiplied-like color only for tile interior; straight alpha avg:
            let (r, g, b) = if alpha > 0.001 {
                (
                    (sum[0] / count * inv).clamp(0.0, 1.0),
                    (sum[1] / count * inv).clamp(0.0, 1.0),
                    (sum[2] / count * inv).clamp(0.0, 1.0),
                )
            } else {
                (0.0, 0.0, 0.0)
            };
            rgba.push((r * 255.0).round() as u8);
            rgba.push((g * 255.0).round() as u8);
            rgba.push((b * 255.0).round() as u8);
            rgba.push((alpha * 255.0).round() as u8);
        }
    }
    IconData {
        rgba,
        width: SIZE as u32,
        height: SIZE as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_icon_has_expected_shape() {
        let icon = app_icon();
        assert_eq!(icon.width as usize, SIZE);
        assert_eq!(icon.height as usize, SIZE);
        assert_eq!(icon.rgba.len(), SIZE * SIZE * 4);
        let alpha = |x: usize, y: usize| icon.rgba[(y * SIZE + x) * 4 + 3];
        assert_eq!(alpha(0, 0), 0, "corners are transparent");
        assert!(alpha(SIZE / 2, SIZE / 2) > 240, "center is opaque");
    }
}
