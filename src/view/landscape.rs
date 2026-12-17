//! The sky, lake and ridges use a 96 × 46 coordinate system. The sun,
//! lookout and clock are drawn at the terminal's own resolution so their
//! proportions survive a resize. Two square pixels fit in one terminal cell.

mod details;

use super::clock;
use crate::motion::Motion;
use crate::theme::{self, ColorDepth, Palette};
use crate::timer::{Phase, Progress, State, Timer};
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Color;
use std::time::Duration;

pub(super) struct Scene<'a> {
    pub(super) timer: &'a Timer,
    pub(super) time: &'a str,
    pub(super) progress: Progress,
    pub(super) colors: Palette,
    pub(super) motion: Motion,
    pub(super) depth: ColorDepth,
    pub(super) large: bool,
}

/// Store the upper and lower pixels in the cell's foreground and background
/// until the scene is complete. No second screen-sized buffer is needed.
pub(super) struct Pixels<'a> {
    buffer: &'a mut Buffer,
    area: Rect,
    pub(super) width: i32,
    pub(super) height: i32,
}

impl Pixels<'_> {
    pub(super) fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        for j in y.max(0)..(y + h).min(self.height) {
            for i in x.max(0)..(x + w).min(self.width) {
                if let Some(pixel) = self.pixel(i, j) {
                    *pixel = color;
                }
            }
        }
    }

    fn cell(&mut self, x: i32, row: i32) -> Option<&mut ratatui::buffer::Cell> {
        self.buffer.cell_mut(Position::new(
            self.area.x.checked_add(u16::try_from(x).ok()?)?,
            self.area.y.checked_add(u16::try_from(row).ok()?)?,
        ))
    }

    fn pixel(&mut self, x: i32, y: i32) -> Option<&mut Color> {
        let cell = self.cell(x, y / 2)?;
        Some(if y % 2 == 0 {
            &mut cell.fg
        } else {
            &mut cell.bg
        })
    }

    /// Keep bright clouds and mountain tops from merging with the numbers.
    /// Feather the mask outward at the edges of the clock.
    fn shade(&mut self, side: i32, scale: i32, p: Palette, mono: bool) {
        let top = clock::top(self.height, scale);
        let bottom = top + 7 * scale;
        for y in top - 4..bottom + 4 {
            for x in side - 4..self.width - side + 4 {
                let dx = (side - x).max(x - (self.width - side)).max(0);
                let dy = (top - y).max(y - bottom).max(0);
                let distance = dx + dy;
                let Some(pixel) = self.pixel(x, y) else {
                    continue;
                };
                if mono {
                    if distance <= 1 {
                        *pixel = p.night;
                    }
                } else if *pixel != p.disc {
                    let shade = (y - top + 5).clamp(0, 12) * (4 - distance).max(0);
                    *pixel = theme::mix(*pixel, p.top, weight(shade * 3));
                }
            }
        }
    }

    fn finish(&mut self, night: Color, ink: Color, mono: bool) {
        for y in 0..self.height / 2 {
            for x in 0..self.width {
                let Some(cell) = self.cell(x, y) else {
                    continue;
                };
                let symbol = if mono {
                    match (cell.fg != night, cell.bg != night) {
                        (true, true) => "█",
                        (true, false) => "▀",
                        (false, true) => "▄",
                        (false, false) => " ",
                    }
                } else if cell.fg != cell.bg {
                    "▀"
                } else if cell.fg == ink {
                    "█"
                } else {
                    " "
                };
                cell.set_symbol(symbol);
            }
        }
    }
}

pub(super) fn render(buffer: &mut Buffer, area: Rect, scene: Scene<'_>) {
    let mut canvas = Pixels {
        buffer,
        area,
        width: i32::from(area.width),
        height: 2 * i32::from(area.height),
    };
    let mono = scene.depth == ColorDepth::None;
    let scale = if scene.large {
        (canvas.width / 44).min(canvas.height / 18).max(2)
    } else {
        1
    };
    let side = (canvas.width - clock::WIDTH * scale) / 2;
    let sky = Sky::new(&scene, &canvas, side);
    let p = theme::nightfall(scene.colors, sky.twilight);
    for x in 0..canvas.width {
        for row in 0..canvas.height / 2 {
            let (top, bottom) = sky.background(&canvas, x, row, p);
            if let Some(cell) = canvas.cell(x, row) {
                cell.set_fg(top).set_bg(bottom);
            }
        }
    }
    if !mono {
        clouds(&mut canvas, sky.seconds, p);
    }
    mountains(&mut canvas, p, mono);
    if sky.twilight > 0 {
        village(&mut canvas, &sky, p);
    }
    // Feather the backdrop before adding the foreground silhouettes and lights.
    canvas.shade(side, scale, p, mono);
    if scene.large {
        lookout(&mut canvas, side, scene.colors, &sky, scene.timer.round());
    }
    match sky.phase {
        Phase::Work => details::fireflies(&mut canvas, &sky, p),
        Phase::ShortBreak => details::sailboat(&mut canvas, &sky, p, scene.large),
        Phase::LongBreak => {
            let midpoint = ticks(scene.timer.length() / 2);
            details::shooting_star(&mut canvas, &sky, p, side, sky.ticks - midpoint);
        }
    }
    let ink = if scene.timer.state() == State::Paused {
        theme::mix(p.light, p.dark, 30)
    } else {
        p.light
    };
    clock::render(
        &mut canvas,
        scene.time,
        scale,
        ink,
        if mono { p.night } else { p.dark },
    );
    canvas.finish(p.night, ink, mono);
    sky.stars(&mut canvas, side, p);
}

/// One step per idle frame, independent of how often the terminal repaints.
fn ticks(elapsed: Duration) -> i32 {
    i32::try_from(elapsed.as_millis() / 250).unwrap_or(0)
}

/// A pure function of the phase clock. Pausing freezes every moving part.
/// With motion disabled the entire scene keeps its opening light.
struct Sky {
    phase: Phase,
    mono: bool,
    ticks: i32,
    seconds: i32,
    percent: i32,
    twilight: u8,
    fraction: f64,
    cx: i32,
    cy: i32,
    radius: i32,
}

impl Sky {
    fn new(scene: &Scene<'_>, canvas: &Pixels<'_>, side: i32) -> Self {
        let phase = scene.timer.phase();
        let (ticks, percent, fraction) = match scene.motion {
            Motion::On => (
                ticks(scene.progress.elapsed()),
                i32::try_from(scene.progress.scaled(100)).unwrap_or(0),
                scene.progress.ratio(),
            ),
            Motion::Off => (0, 0, 0.0),
        };
        // The layout reserves at least eleven columns on either side.
        // Keep the disc a pixel clear of the clock and the edge of the window.
        let radius = (canvas.height * 9 / 46).min((side - 2) / 2).max(2);
        let cx = canvas.width - (canvas.width * 13 / 96).clamp(radius + 1, side - radius - 1);
        // The last two fifths of Work take the sky from sunset to indigo.
        let twilight = if phase == Phase::Work && scene.motion == Motion::On {
            let fifths = scene.progress.scaled(5 * 255);
            u8::try_from(fifths.saturating_sub(3 * 255) / 2).unwrap_or(u8::MAX)
        } else {
            0
        };
        let altitude = match phase {
            Phase::Work => 21 + percent / 10 + i32::from(twilight) * 5 / 255,
            Phase::ShortBreak | Phase::LongBreak => 24 - percent / 16,
        };
        Self {
            phase,
            mono: scene.depth == ColorDepth::None,
            ticks,
            seconds: ticks / 4,
            percent,
            twilight,
            fraction,
            cx,
            cy: (canvas.height * altitude / 46).max(8 + radius),
            radius,
        }
    }

    fn background(&self, canvas: &Pixels<'_>, x: i32, row: i32, p: Palette) -> (Color, Color) {
        let u = x * 96 / canvas.width;
        let pixel = |y| self.pixel(x, y, u, y * 46 / canvas.height, p);
        (pixel(row * 2), pixel(row * 2 + 1))
    }

    fn pixel(&self, x: i32, y: i32, u: i32, v: i32, p: Palette) -> Color {
        if v >= 36 {
            // Ripples catch the light in turn, without moving the shoreline.
            let ripple = ((u / 3 + v + self.seconds) % 12 - 6).abs();
            let glint = weight(i32::from(noise(u / 3, v)) + 54 - ripple * 18);
            if (u - 76).abs() < 48 - v && glint > 110 {
                let reflection = theme::mix(p.low, p.disc, glint);
                return theme::mix(reflection, p.near, self.twilight / 2);
            }
            return if self.mono {
                p.night
            } else if glint < 50 {
                p.near
            } else {
                theme::mix(p.near, p.low, 72 + glint / 4)
            };
        }
        let (dx, dy) = (x - self.cx, y - self.cy);
        let distance = i64::from(dx).pow(2) + i64::from(dy).pow(2);
        let r = self.radius;
        let visible = match self.phase {
            Phase::Work => dy < 1 || dy % 3 != 2,
            Phase::ShortBreak => {
                i64::from(dx + r / 3).pow(2) + i64::from(dy + r / 3).pow(2)
                    > i64::from(r).pow(2) * 2 / 3
            }
            Phase::LongBreak => true,
        };
        if distance < i64::from(r).pow(2) && visible {
            return p.disc;
        }
        if self.mono {
            return p.night;
        }

        let mut color = match v {
            0..17 => theme::mix(p.top, p.mid, weight(v * 255 / 17)),
            17..29 => theme::mix(p.mid, p.low, weight((v - 17) * 255 / 12)),
            _ => theme::mix(p.low, p.haze, weight((v - 29) * 255 / 7)),
        };
        // The setting sun darkens the sky, leaving the band of light on the horizon.
        let fade = (self.percent - 30).max(0) * (36 - v).min(15) / 7;
        color = theme::mix(
            color,
            p.top,
            weight(fade * i32::from(255 - self.twilight) / 255),
        );
        let glow = 115 - i32::try_from(distance.isqrt()).unwrap_or(0) * 40 / r;
        color = theme::mix(color, p.haze, weight(glow));
        if self.phase == Phase::LongBreak {
            let curtain = (u + self.seconds / 3).rem_euclid(44);
            let crest = 9 + (curtain - 22).abs() / 3;
            let ray = 110 - (v - crest).abs() * 14 + i32::from(noise(u, 4)) / 8;
            color = theme::mix(color, theme::SHORT_BREAK, weight(ray * (u - 48).abs() / 48));
        }
        // Keep the highest part of the sky dark behind the header and caption,
        // even when the aurora or the moon is close to the text on short screens.
        theme::mix(color, p.top, weight((11 - y) * 28))
    }

    fn stars(&self, canvas: &mut Pixels<'_>, side: i32, p: Palette) {
        for y in 2..canvas.height / 6 {
            for x in 1..canvas.width - 1 {
                if (side - 1..=canvas.width - side).contains(&x) || y == 3 {
                    continue;
                }
                let seed = noise(x + 22, y);
                let threshold = 238.0 - self.fraction * 34.0;
                if f64::from(seed) < threshold || y * 2 >= self.cy - self.radius {
                    continue;
                }
                let pulse = ((self.seconds + x + y) % 8 - 4).abs();
                // A text star takes both half-pixels. Leave the foreground intact.
                let sky = self.background(canvas, x, y, p);
                if let Some(cell) = canvas.cell(x, y) {
                    if (cell.fg, cell.bg) != sky {
                        continue;
                    }
                    let star = if noise(x, y) > 210 { "+" } else { "·" };
                    let light = theme::mix(p.light, p.mid, weight(pulse * 32));
                    cell.set_symbol(star).set_fg(light);
                }
            }
        }
    }
}

fn weight(value: i32) -> u8 {
    u8::try_from(value.clamp(0, 255)).unwrap_or(0)
}

/// Fixed spatial noise. Repainting the same instant produces the same pixels.
fn noise(x: i32, y: i32) -> u8 {
    let seed = x
        .cast_unsigned()
        .wrapping_mul(0x772343)
        .wrapping_add(y.cast_unsigned().wrapping_mul(0xbbeef));
    let n = (seed ^ (seed >> 9)).wrapping_mul(0x6d2b79f5);
    let [byte, ..] = (n ^ (n >> 16)).to_le_bytes();
    byte
}

fn clouds(canvas: &mut Pixels<'_>, seconds: i32, p: Palette) {
    let color = theme::mix(p.low, p.haze, 115);
    for (x, y, width) in [
        (0, 21, 10),
        (9, 22, 8),
        (48, 26, 17),
        (54, 24, 6),
        (84, 21, 10),
        (91, 20, 6),
        (82, 28, 16),
        (24, 28, 16),
        (0, 26, 7),
    ] {
        let start = (x + seconds / 6) % 96;
        for u in [start, start - 96] {
            canvas.rect(
                u * canvas.width / 96,
                y * canvas.height / 46,
                width * canvas.width / 96,
                1,
                color,
            );
        }
    }
}

const FAR: &[(i32, i32)] = &[
    (0, 31),
    (11, 27),
    (23, 32),
    (32, 26),
    (40, 32),
    (49, 29),
    (59, 34),
    (65, 31),
    (74, 35),
    (90, 26),
    (96, 29),
];
const NEAR: &[(i32, i32)] = &[
    (0, 31),
    (8, 33),
    (16, 29),
    (27, 34),
    (34, 32),
    (47, 37),
    (56, 39),
    (63, 36),
    (68, 36),
    (77, 40),
    (87, 32),
    (96, 28),
];
const FOREST: &[(i32, i32)] = &[
    (0, 34),
    (11, 32),
    (21, 35),
    (33, 38),
    (40, 41),
    (55, 43),
    (63, 47),
    (75, 49),
    (96, 33),
];
const SHORE: &[(i32, i32)] = &[
    (0, 35),
    (12, 35),
    (20, 37),
    (35, 42),
    (42, 44),
    (63, 46),
    (78, 45),
    (92, 40),
    (96, 40),
];

fn ridge(points: &[(i32, i32)], x: i32) -> i32 {
    for &[(a, b), (c, d)] in points.array_windows() {
        if (a..=c).contains(&x) {
            return ((c - x) * b + (x - a) * d + (c - a) / 2) / (c - a);
        }
    }
    46
}

fn mountains(canvas: &mut Pixels<'_>, p: Palette, mono: bool) {
    let height = canvas.height;
    for x in 0..canvas.width {
        let u = x * 96 / canvas.width;
        let far = (ridge(FAR, u) + i32::from(noise(u, 13) > 150)) * height / 46;
        let near = ridge(NEAR, u) * height / 46;
        let trees = ridge(FOREST, u) * height / 46;
        let shore = ridge(SHORE, u) * height / 46;
        if mono {
            canvas.rect(x, near, 1, 1, p.light);
            canvas.rect(x, shore, 1, height - shore, p.night);
        } else {
            canvas.rect(x, far, 1, 37 * height / 46 - far, p.far);
            canvas.rect(x, near, 1, 40 * height / 46 - near, p.near);
            if !(53..=83).contains(&u) {
                canvas.rect(x, trees, 1, height - trees, p.dark);
            }
            canvas.rect(x, shore, 1, height - shore, p.night);
        }
        if !(10..=89).contains(&u) {
            let h = 2 + i32::from(noise(x, 5)) * height / (46 * 40);
            pine(
                canvas,
                x,
                shore + 1,
                h,
                if mono { p.light } else { p.night },
            );
        }
    }
}

/// Cottages follow the far bank. In a small landscape a single light stands
/// for a whole house. Each light comes on in turn during the last fifth.
fn village(canvas: &mut Pixels<'_>, sky: &Sky, p: Palette) {
    let lamps = (i32::from(sky.twilight) * 2 - 255).max(0);
    let scale = (canvas.width / 80).min(canvas.height / 36);
    let size = scale.max(1);
    let wall = theme::mix(p.near, theme::COTTAGE, sky.twilight);
    for (index, u) in (0..).zip([54, 58, 62, 65, 70, 74, 79, 83]) {
        let x = u * canvas.width / 96;
        let base = ridge(NEAR, u) * canvas.height / 46;
        if scale > 0 && !sky.mono {
            canvas.rect(x - scale, base - 2 * scale, 3 * scale, 3 * scale, wall);
            canvas.rect(x, base - 3 * scale, scale, scale, wall);
        }
        // Fade up in the first half of each interval, then hold.
        let brightness = weight((lamps - index * 32) * 16);
        if brightness == 0 {
            continue;
        }
        let light = if index % 3 == 0 {
            theme::LAMPLIGHT
        } else {
            theme::FIRELIGHT
        };
        let window = theme::mix(wall, light, brightness);
        canvas.rect(x, base - size, size, size, window);
        if (58..=80).contains(&u) && !sky.mono {
            let water = 40 * canvas.height / 46;
            let ripple = ((sky.seconds + u) % 8 - 4).abs();
            let glint = theme::mix(p.near, window, weight(104 + ripple * 14));
            canvas.rect(x, water, size, 1, glint);
            if index % 2 == 0 && scale > 0 {
                canvas.rect(
                    x - size,
                    water + 2 * size,
                    size,
                    1,
                    theme::mix(p.near, glint, 155),
                );
            }
        }
    }
}

fn pine(canvas: &mut Pixels<'_>, x: i32, base: i32, h: i32, color: Color) {
    canvas.rect(x, base - h, 1, h, color);
    for j in 2..h - 1 {
        let radius = (j * 23 + (j % 4) * 44 - 80).max(0) / 100;
        canvas.rect(x - radius, base - h + j, 2 * radius + 1, 1, color);
    }
}

fn lookout(canvas: &mut Pixels<'_>, side: i32, p: Palette, sky: &Sky, round: u8) {
    let mono = sky.mono;
    let width = canvas.width;
    let height = canvas.height;
    let dark = if mono { p.light } else { p.dark };
    for (u, h) in [
        (0, 14),
        (4, 9),
        (8, 7),
        (23, 6),
        (27, 8),
        (31, 4),
        (37, 6),
        (43, 4),
        (87, 6),
        (94, 13),
        (91, 7),
    ] {
        let base = ridge(SHORE, u) * height / 46;
        let x = u * width / 96;
        if x < side || x >= width - side || (!mono && base - h > height * 2 / 3) {
            pine(canvas, x, base, h * height / 46, dark);
        }
    }
    let x = (width * 15 / 96).min(side - 7);
    let base = ridge(SHORE, x * 96 / width) * height / 46;
    let deck = base - 7;
    let timber = if mono { p.light } else { p.night };
    let glass = if mono { p.night } else { p.disc };
    for k in 0..8 {
        for dx in [-3 - k / 5, 3 + k / 5, k - 3, 3 - k] {
            canvas.rect(x + dx, deck + k, 1, 1, timber);
        }
    }
    canvas.rect(x - 6, deck, 13, 1, timber);
    canvas.rect(x - 4, deck - 4, 9, 4, timber);
    canvas.rect(x - 3, deck - 3, 7, 2, glass);
    for dx in [-1, 2] {
        canvas.rect(x + dx, deck - 3, 1, 2, timber);
    }
    for j in 0..3 {
        canvas.rect(x - 1 - j * 2, deck - 6 + j, 3 + j * 4, 1, timber);
    }
    canvas.rect(x - 3, deck - 9, 1, 5, timber);
    if sky.phase == Phase::Work && round == 2 {
        canvas.rect(x - 6, deck - 9, 3, 1, p.accent);
        details::cat(
            canvas,
            sky.ticks,
            x,
            deck - 6,
            if mono { timber } else { theme::FUR },
            if mono { p.night } else { theme::AMBER_EYES },
        );
    } else {
        canvas.rect(x - 2, deck - 9, 3, 1, p.accent);
    }
}
