//! The ViceForge mark: a forged dual-wing V (electric cyan left wing, electric coral right
//! wing) with an ice-white forge spark suspended in its valley, drawn from convex polygons so
//! that it stays sharp at any size; and the window's icon rasterised from the same pieces.

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke};

/// Electric cyan, electric coral, ice white, and midnight slate of the ViceForge mark.
pub(super) const CYAN: Color32 = Color32::from_rgb(0x00, 0xC2, 0xEE);
pub(super) const CORAL: Color32 = Color32::from_rgb(0xFF, 0x4D, 0x6D);
pub(super) const ICE: Color32 = Color32::from_rgb(0xEE, 0xF4, 0xFA);
pub(super) const MIDNIGHT: Color32 = Color32::from_rgb(0x08, 0x0C, 0x12);

/// The mark's pieces in a 1024 square, each convex and clockwise (y down):
/// left cyan wing, right coral wing, and the top ice-white forge diamond spark.
const PIECES: [(Color32, &[(f32, f32)]); 3] = [
    (CYAN, &[(160.0, 170.0), (348.0, 170.0), (496.0, 608.0), (496.0, 876.0)]),
    (CORAL, &[(676.0, 170.0), (864.0, 170.0), (528.0, 876.0), (528.0, 608.0)]),
    (ICE, &[(512.0, 200.0), (586.0, 310.0), (512.0, 420.0), (438.0, 310.0)]),
];
/// The bounding box of the mark without its outer margin.
const BOUNDS: (f32, f32, f32, f32) = (160.0, 170.0, 864.0, 876.0);

/// The mark's pieces placed in `rect` (kept square, centred), each a
/// convex polygon of its colour.
pub(super) fn mark_shapes(rect: Rect) -> Vec<Shape> {
    let (x0, y0, x1, y1) = BOUNDS;
    let scale = (rect.width() / (x1 - x0)).min(rect.height() / (y1 - y0));
    let origin = rect.center() - egui::vec2((x1 - x0) * scale / 2.0, (y1 - y0) * scale / 2.0);
    PIECES
        .iter()
        .map(|(color, points)| {
            let points: Vec<Pos2> = points.iter().map(|&(x, y)| origin + egui::vec2((x - x0) * scale, (y - y0) * scale)).collect();
            Shape::convex_polygon(points, *color, Stroke::NONE)
        })
        .collect()
}

/// Paints the mark in `rect`.
pub(super) fn paint_mark(painter: &egui::Painter, rect: Rect) {
    painter.extend(mark_shapes(rect));
}

/// Whether `(x, y)` lies in the convex clockwise polygon `points`.
fn inside(points: &[(f32, f32)], x: f32, y: f32) -> bool {
    (0..points.len()).all(|i| {
        let (ax, ay) = points[i];
        let (bx, by) = points[(i + 1) % points.len()];
        (bx - ax) * (y - ay) - (by - ay) * (x - ax) >= 0.0
    })
}

/// The window's icon, `n` pixels square: the ViceForge V emblem on a midnight rounded
/// square, each pixel the mean of 4 x 4 samples.
pub(super) fn icon_rgba(n: usize) -> Vec<u8> {
    const SAMPLES: usize = 4;
    let full = 1024.0;
    let radius = 170.0;
    let mut rgba = vec![0u8; n * n * 4];
    for py in 0..n {
        for px in 0..n {
            let mut sum = [0.0f32; 4];
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let x = (px as f32 + (sx as f32 + 0.5) / SAMPLES as f32) / n as f32 * full;
                    let y = (py as f32 + (sy as f32 + 0.5) / SAMPLES as f32) / n as f32 * full;
                    // The rounded square: inside unless past a corner's circle.
                    let (cx, cy) = (x.clamp(10.0 + radius, full - 10.0 - radius), y.clamp(10.0 + radius, full - 10.0 - radius));
                    if !(10.0..=full - 10.0).contains(&x)
                        || !(10.0..=full - 10.0).contains(&y)
                        || (x - cx).powi(2) + (y - cy).powi(2) > radius * radius
                    {
                        continue;
                    }
                    let colour = PIECES
                        .iter()
                        .find(|(_, points)| inside(points, x, y))
                        .map_or(MIDNIGHT, |(color, _)| *color);
                    for (s, c) in sum.iter_mut().zip([colour.r(), colour.g(), colour.b(), 255]) {
                        *s += f32::from(c);
                    }
                }
            }
            let i = (py * n + px) * 4;
            let count = (SAMPLES * SAMPLES) as f32;
            let alpha = sum[3] / count;
            for k in 0..3 {
                rgba[i + k] = if sum[3] > 0.0 { (sum[k] / sum[3] * 255.0).round() as u8 } else { 0 };
            }
            rgba[i + 3] = alpha.round() as u8;
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_is_convex_and_clockwise() {
        for (n, (_, points)) in PIECES.iter().enumerate() {
            for i in 0..points.len() {
                let (ax, ay) = points[i];
                let (bx, by) = points[(i + 1) % points.len()];
                let (cx, cy) = points[(i + 2) % points.len()];
                let turn = (bx - ax) * (cy - by) - (by - ay) * (cx - bx);
                assert!(turn >= 0.0, "piece {n} turns the wrong way at point {}", (i + 1) % points.len());
            }
        }
    }

    #[test]
    fn the_icon_has_the_mark_on_its_square_and_clear_corners() {
        let n = 64;
        let rgba = icon_rgba(n);
        let at = |x: usize, y: usize| &rgba[(y * n + x) * 4..(y * n + x) * 4 + 4];
        let px = |v: f32| (v / 1024.0 * n as f32) as usize;
        assert_eq!(at(0, 0)[3], 0, "a corner stays clear");
        assert_eq!(at(px(512.0), px(310.0)), &[ICE.r(), ICE.g(), ICE.b(), 255], "the centre spark is ice white");
        assert_eq!(at(px(300.0), px(300.0)), &[CYAN.r(), CYAN.g(), CYAN.b(), 255], "the left wing is cyan");
        assert_eq!(at(px(724.0), px(300.0)), &[CORAL.r(), CORAL.g(), CORAL.b(), 255], "the right wing is coral");
        assert_eq!(at(px(512.0), px(740.0)), &[MIDNIGHT.r(), MIDNIGHT.g(), MIDNIGHT.b(), 255], "the bevel gap is midnight");
    }
}
