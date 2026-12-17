//! Native-styled "Quit to Desktop" row painted in the bottom-left of the
//! title's Pause Menu dark sidebar (`Place::BottomLeft`).
//!
//! Only re-rasterised when state changes (hidden / idle / armed / pad vs KB),
//! so steady-state CPU cost while paused is zero.

use std::sync::Arc;

use super::painted::canvas::{Align, Canvas, Face, Type, measure};
use super::painted::straight;

/// Reference height (`1080p`): layout dimensions scale linearly from this.
const REF_H: f32 = 1080.0;
/// Sidebar width at 1080p (matches the 16:9 pause menu's left column).
const BAR_W: f32 = 504.0;
/// Row height at 1080p (matches the selected pause menu highlight bar).
const BAR_H: f32 = 64.0;
/// Distance from the bottom edge of the output, as a fraction of output height.
pub(super) const BOTTOM_FRAC: f32 = 0.042;

const LABEL_TYPE: Type = Type {
    face: Face::Ui,
    size: 20.5,
    weight: 400,
    tracking: 0.0,
    tabular: false,
};
const CONFIRM_TYPE: Type = Type {
    face: Face::Ui,
    size: 20.5,
    weight: 600,
    tracking: 0.0,
    tabular: false,
};
const BADGE_TYPE: Type = Type {
    face: Face::Ui,
    size: 13.5,
    weight: 700,
    tracking: 0.02,
    tabular: false,
};
const HINT_TYPE: Type = Type {
    face: Face::Ui,
    size: 14.0,
    weight: 600,
    tracking: 0.01,
    tabular: false,
};

/// Whether normalized window coordinates `(nx, ny)` (`0..=1`) fall inside the
/// pause-menu quit row for a window of aspect ratio `width / height`.
pub fn pause_quit_hit(nx: f32, ny: f32, aspect: f32) -> bool {
    if !nx.is_finite() || !ny.is_finite() || !aspect.is_finite() || aspect <= 0.1 {
        return false;
    }
    let sixteen_nine = 16.0 / 9.0;
    let left_frac = ((aspect - sixteen_nine).max(0.0) * 0.5) / aspect;
    let width_frac = ((BAR_W / REF_H) / aspect).min(1.0);
    let height_frac = BAR_H / REF_H;
    let bottom = 1.0 - BOTTOM_FRAC;
    let top = (bottom - height_frac).max(0.0);
    nx >= left_frac && nx <= left_frac + width_frac && ny >= top && ny <= bottom
}

/// Draws a crisp anti-aliased power-off glyph (`⏻`) centred at `(cx, cy)` with radius `r`.
fn draw_power_icon(canvas: &mut Canvas, cx: f32, cy: f32, r: f32, stroke: f32, color: [u8; 3], alpha: f32) {
    let reach = (r + stroke + 2.0).ceil() as i32;
    let half_w = stroke * 0.5;
    // Open arc at the top (~72 degrees gap centred at -PI/2).
    let gap_cos = (36.0f32.to_radians()).cos();
    let x0 = (cx.floor() as i32 - reach).max(0);
    let x1 = (cx.ceil() as i32 + reach).min(canvas.w as i32);
    let y0 = (cy.floor() as i32 - reach).max(0);
    let y1 = (cy.ceil() as i32 + reach).min(canvas.h as i32);

    // Top vertical stem from `cy - r * 1.18` down to `cy - r * 0.05`.
    let stem_top = cy - r * 1.18;
    let stem_bot = cy - r * 0.05;

    for py in y0..y1 {
        let fy = py as f32 + 0.5;
        for px in x0..x1 {
            let fx = px as f32 + 0.5;
            let dx = fx - cx;
            let dy = fy - cy;
            let dist = dx.hypot(dy);
            let mut cov = 0.0f32;

            // Circular ring except inside top opening.
            if dist > 0.001 {
                let is_top_gap = dy < 0.0 && (-dy / dist) > gap_cos;
                if !is_top_gap {
                    let ring_d = (dist - r).abs() - half_w;
                    cov = cov.max((0.5 - ring_d).clamp(0.0, 1.0));
                }
            }

            // Rounded vertical power stem.
            let clamped_y = fy.clamp(stem_top, stem_bot);
            let stem_d = dx.hypot(fy - clamped_y) - half_w;
            cov = cov.max((0.5 - stem_d).clamp(0.0, 1.0));

            if cov > 0.0 {
                canvas.put(px, py, color, alpha * cov);
            }
        }
    }
}

/// Paints the pause-menu quit row into straight-alpha RGBA for an output of `width` × `height`.
pub(super) fn paint(
    width: u32,
    height: u32,
    armed: bool,
    label: &str,
    confirm: &str,
    key_hint: &str,
    cancel_hint: &str,
) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    if width < 320 || height < 240 {
        return None;
    }
    let k = (height as f32 / REF_H).max(0.5);
    let w = ((BAR_W * k).round() as u32).min(width.saturating_sub(16)).max(180);
    let h = ((BAR_H * k).round() as u32).max(32);
    let mut canvas = Canvas::new(w, h);
    let wf = w as f32;
    let hf = h as f32;

    if armed {
        // Horizontal highlight gradient echoing the title's selection bar with coral warning edge.
        for py in 0..h as i32 {
            for px in 0..w as i32 {
                let t = (px as f32 / wf.max(1.0)).clamp(0.0, 1.0);
                let r = (244.0 + (224.0 - 244.0) * t).round() as u8;
                let g = (240.0 + (54.0 - 240.0) * t).round() as u8;
                let b = (244.0 + (86.0 - 244.0) * t).round() as u8;
                let a = 0.96 - 0.06 * t;
                canvas.put(px, py, [r, g, b], a);
            }
        }
        // Crisp 3px accent strip at the left edge.
        canvas.round_rect((0.0, 0.0, (4.0 * k).max(2.0), hf), 0.0, [224, 48, 78], 1.0);

        let icon_cx = 32.0 * k;
        let icon_cy = hf * 0.5;
        draw_power_icon(&mut canvas, icon_cx, icon_cy, 9.5 * k, (2.2 * k).max(1.5), [22, 22, 30], 0.96);

        let text_x = 60.0 * k;
        let base_y = hf * 0.5 + 7.2 * k;
        canvas.write(text_x, base_y, CONFIRM_TYPE.at(k), [18, 18, 26], 0.98, Align::Left, confirm);

        // Right-aligned confirmation pills: [key_hint]  [cancel_hint]
        let badge_t = BADGE_TYPE.at(k);
        let hint_t = HINT_TYPE.at(k);
        let pill_h = 26.0 * k;
        let pill_y = (hf - pill_h) * 0.5;
        let pad_x = 9.0 * k;
        let radius = 4.0 * k;
        let badge_base = pill_y + pill_h * 0.72;

        let mut rx = wf - 14.0 * k;
        if !cancel_hint.is_empty() {
            let cw = measure(hint_t, cancel_hint) + pad_x * 2.0;
            let cx = rx - cw;
            canvas.round_rect((cx, pill_y, cw, pill_h), radius, [24, 20, 28], 0.72);
            canvas.round_ring((cx, pill_y, cw, pill_h), radius, (1.0 * k).max(1.0), [255, 255, 255], 0.35);
            canvas.write(cx + pad_x, badge_base, hint_t, [246, 246, 250], 0.95, Align::Left, cancel_hint);
            rx = cx - 8.0 * k;
        }
        if !key_hint.is_empty() {
            let kw = measure(badge_t, key_hint) + pad_x * 2.0;
            let kx = rx - kw;
            canvas.round_rect((kx, pill_y, kw, pill_h), radius, [248, 248, 252], 0.98);
            canvas.write(kx + pad_x, badge_base, badge_t, [18, 18, 26], 0.98, Align::Left, key_hint);
        }
    } else {
        // Blends seamlessly into the pause menu's dark left sidebar (#1A1A24).
        canvas.round_rect((0.0, 0.0, wf, hf), 0.0, [24, 24, 34], 0.88);
        // Subtle top divider separating this action from the native menu items above.
        let line_h = (1.0 * k).max(1.0);
        canvas.round_rect((20.0 * k, 0.0, (wf - 40.0 * k).max(10.0), line_h), 0.0, [255, 255, 255], 0.14);

        let icon_cx = 32.0 * k;
        let icon_cy = hf * 0.5;
        draw_power_icon(&mut canvas, icon_cx, icon_cy, 9.5 * k, (2.0 * k).max(1.5), [232, 236, 242], 0.92);

        let text_x = 60.0 * k;
        let base_y = hf * 0.5 + 7.2 * k;
        canvas.write(text_x, base_y, LABEL_TYPE.at(k), [234, 238, 244], 0.95, Align::Left, label);

        // Crisp white keycap matching the bottom-right prompt badges of the pause menu.
        if !key_hint.is_empty() {
            let badge_t = BADGE_TYPE.at(k);
            let pill_h = 24.0 * k;
            let pill_y = (hf - pill_h) * 0.5;
            let pad_x = 8.5 * k;
            let kw = measure(badge_t, key_hint) + pad_x * 2.0;
            let kx = wf - 18.0 * k - kw;
            let radius = 3.5 * k;
            canvas.round_rect((kx, pill_y, kw, pill_h), radius, [238, 241, 246], 0.94);
            canvas.write(kx + pad_x, pill_y + pill_h * 0.72, badge_t, [20, 20, 28], 0.98, Align::Left, key_hint);
        }
    }

    Some((w, h, straight(&canvas.px)))
}

/// Shows the pause-menu quit row in the bottom-left of the output.
pub fn show(armed: bool, label: String, confirm: String, key_hint: String, cancel_hint: String) {
    let painter: super::Painter = Arc::new(move |w, h| {
        paint(w, h, armed, &label, &confirm, &key_hint, &cancel_hint)
    });
    super::show_painted_bottom_left(painter);
}

/// Hides the pause-menu quit row.
pub fn hide() {
    super::hide_bottom_left();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hitbox_matches_bottom_left_sidebar_on_16_9_and_ultrawide() {
        // Inside bottom-left row on 16:9 (1920x1080): x=12%, y=93%.
        assert!(pause_quit_hit(0.12, 0.93, 16.0 / 9.0));
        // Above the row (e.g. "Configurações" at y=56%).
        assert!(!pause_quit_hit(0.12, 0.56, 16.0 / 9.0));
        // Right side of screen (x=60%).
        assert!(!pause_quit_hit(0.60, 0.93, 16.0 / 9.0));
        // Ultrawide 21:9 (3440x1440): centered 16:9 sidebar starts near x=12.8%.
        assert!(!pause_quit_hit(0.02, 0.93, 3440.0 / 1440.0));
        assert!(pause_quit_hit(0.20, 0.93, 3440.0 / 1440.0));
    }

    #[test]
    fn paint_produces_valid_rgba_for_idle_and_armed_states() {
        let (w1, h1, px1) = paint(1920, 1080, false, "Sair para a área de trabalho", "Confirmar saída?", "End", "Esc").unwrap();
        assert_eq!((w1, h1), (504, 64));
        assert_eq!(px1.len(), (w1 * h1) as usize);
        assert!(px1.iter().any(|p| p[3] > 200));

        let (w2, h2, px2) = paint(1920, 1080, true, "Sair para a área de trabalho", "Confirmar saída?", "End", "Esc").unwrap();
        assert_eq!((w2, h2), (504, 64));
        assert_eq!(px2.len(), (w2 * h2) as usize);
        assert_ne!(px1, px2);
    }
}
