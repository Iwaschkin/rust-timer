//! Five by seven numerals. Each bit expands to a square of half-cell pixels.
//! Paint the entire shadow first so adjacent strokes never cut into one another.

use super::landscape::Pixels;
use ratatui::style::Color;

const DIGITS: [[u8; 7]; 10] = [
    [14, 17, 17, 17, 17, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [30, 1, 1, 14, 1, 1, 30],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 16, 30, 1, 1, 30],
    [14, 16, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 1, 14],
];

/// The fixed width of MM:SS, including the space around the colon.
pub(super) const WIDTH: i32 = 26;

pub(super) fn top(height: i32, scale: i32) -> i32 {
    ((height * 4 / 5 - 7 * scale) / 2).max(9)
}

pub(super) fn render(canvas: &mut Pixels<'_>, time: &str, scale: i32, ink: Color, shadow: Color) {
    let left = (canvas.width - WIDTH * scale) / 2;
    let top = top(canvas.height, scale);
    for (offset, color) in [(1, shadow), (0, ink)] {
        let mut x = left + offset;
        let y = top + offset;
        for ch in time.bytes() {
            if ch == b':' {
                for row in [2, 4] {
                    canvas.rect(x + scale / 2, y + row * scale, scale, scale, color);
                }
                x += 3 * scale;
            } else if let Some(bits) = DIGITS.get(usize::from(ch.wrapping_sub(b'0'))) {
                for (row, mask) in (0..).zip(bits) {
                    for col in 0..5 {
                        if mask & (16 >> col) != 0 {
                            canvas.rect(x + col * scale, y + row * scale, scale, scale, color);
                        }
                    }
                }
                x += 6 * scale;
            }
        }
    }
}
