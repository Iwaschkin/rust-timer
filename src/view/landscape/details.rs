//! Small scenes tied to phase time. A pixel is half a terminal cell.

use super::{Pixels, Sky, weight};
use crate::theme::{self, Palette};
use ratatui::style::Color;

/// The cat sits astride the ridge of the lookout roof. A slow tail flick
/// every minute and a half is independent of the much shorter blink.
pub(super) fn cat(canvas: &mut Pixels<'_>, ticks: i32, x: i32, roof: i32, fur: Color, eyes: Color) {
    let flick = ticks % 360;
    let ears = roof - 7 + i32::from((83..=85).contains(&flick));
    for dx in [-2, 2] {
        canvas.rect(x + dx, ears, 1, 1, fur);
    }
    canvas.rect(x - 2, ears + 1, 5, 3, fur);
    canvas.rect(x - 1, ears + 4, 3, 1, fur);
    canvas.rect(x - 1, ears + 5, 4, roof - ears - 4, fur);
    if ticks % 76 != 68 {
        for dx in [-1, 1] {
            canvas.rect(x + dx, ears + 2, 1, 1, eyes);
        }
    }
    let curl = match flick {
        80..=82 | 88..=90 => 0,
        83..=87 => -1,
        _ => 1,
    };
    canvas.rect(x + 3, roof - 1, 2, 1, fur);
    canvas.rect(x + 4, roof - 4, 1, 3, fur);
    canvas.rect(x + 4 + curl, roof - 5, 1, 2, fur);
}

/// The open water runs from column 53 to 83 in the 96-column landscape.
/// Leave space for the bow at each end. A smaller rig clears the clock shadow
/// on the shortest screens.
pub(super) fn sailboat(canvas: &mut Pixels<'_>, sky: &Sky, p: Palette, large: bool) {
    let (half, mast) = if large { (4, 6) } else { (2, 4) };
    let left = 53 * canvas.width / 96 + half;
    let right = 83 * canvas.width / 96 - half;
    let x = left + ((right - left) * sky.percent + 50) / 100;
    let bob = i32::from(canvas.height >= 36 && sky.ticks % 16 >= 12);
    let y = 41 * canvas.height / 46 + bob;
    let timber = if sky.mono { p.light } else { p.night };
    let mast_color = if sky.mono { p.night } else { p.dark };
    canvas.rect(x, y - mast, 1, mast, mast_color);
    for row in 1..mast {
        let width = (mast - row + 1) / 2;
        canvas.rect(x + 1, y - row, width, 1, theme::TEXT);
        let port = (mast - row) / 2;
        canvas.rect(x - port, y - row, port, 1, p.haze);
    }
    canvas.rect(x - half / 2, y - mast, half / 2, 1, theme::PENNANT);
    canvas.rect(x - half, y, 2 * half + 1, 1, timber);
    if large {
        canvas.rect(x - half + 1, y + 1, 2 * half - 1, 1, timber);
        canvas.rect(x - 3, y - 1, 1, 1, p.disc);
    }
    if !sky.mono {
        for k in 0..half {
            let wake = x - half - 1 - 2 * k;
            if wake >= left - half {
                let ripple = theme::mix(p.near, p.accent, weight(165 - 34 * k));
                canvas.rect(wake, y + (sky.seconds + k) % 2, 1, 1, ripple);
            }
        }
        let glint = theme::mix(p.near, p.disc, 130);
        canvas.rect(x - 1, y + 1 + i32::from(large), 3, 1, glint);
    }
}

/// Start at the middle of the long break. The trail follows the head off
/// the left edge, never crossing the time or the caption.
pub(super) fn shooting_star(canvas: &mut Pixels<'_>, sky: &Sky, p: Palette, side: i32, age: i32) {
    let start = (side - 2).min(22);
    if age < 0 || 2 * age > start + 12 {
        return;
    }
    let x = start - 2 * age;
    let y = 5 + age;
    for step in 1..=(age * 2).min(if sky.mono { 5 } else { 12 }) {
        let light = theme::mix(p.mid, p.light, weight(255 - step * 19));
        canvas.rect(x + step, y - step / 2, 1, 1, light);
    }
    canvas.rect(x - 1, y, 3, 1, theme::LAMPLIGHT);
    canvas.rect(x, y - 1, 1, 3, theme::LAMPLIGHT);
    canvas.rect(x, y, 1, 1, theme::STARDUST);
}

/// Fade into the actual background so each glow follows the trees and water.
fn glow(canvas: &mut Pixels<'_>, x: i32, y: i32, light: Color, amount: u8) {
    if let Some(pixel) = canvas.pixel(x, y) {
        *pixel = theme::mix(*pixel, light, amount);
    }
}

pub(super) fn fireflies(canvas: &mut Pixels<'_>, sky: &Sky, p: Palette) {
    if sky.percent < 80 {
        return;
    }
    // Stagger short glows along the near bank, away from the cottage windows.
    for (u, v, delay) in [
        (6, 35, 0),
        (13, 38, 15),
        (23, 34, 8),
        (28, 38, 2),
        (35, 41, 21),
        (41, 36, 27),
        (49, 42, 12),
        (87, 41, 1),
        (92, 35, 19),
    ] {
        let beat = sky.ticks + delay;
        let level = 7 - ((beat + 16) % 32 - 16).abs();
        if level <= 0 {
            continue;
        }
        let dx = ((beat % 48 - 24).abs() - 12) / 8;
        let dy = ((beat % 24 - 12).abs() - 6) / 5;
        let x = u * canvas.width / 96 + dx;
        let y = (v * canvas.height / 46 + dy).max(18);
        if sky.mono {
            if level >= 6 {
                canvas.rect(x, y, 1, 1, p.light);
            }
        } else {
            glow(canvas, x, y, theme::FIREFLY, weight(level * 43));
            if level > 3 && canvas.width >= 80 {
                for (i, j) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    glow(canvas, x + i, y + j, theme::WORK, weight(18 * (level - 3)));
                }
            }
        }
    }
}
