//! The Afterglow palette and how a frame is fitted to the terminal's colours.
//!
//! Everything is designed in 24-bit colour. The last step of every frame fits each
//! cell's colours to the tier the terminal shows. Only this module owns RGB values.

use crate::environment::Environment;
use crate::timer::Phase;
use ratatui::buffer::Buffer;
use ratatui::style::Color;

/// Painted behind every cell.
pub(crate) const BACKGROUND: Color = Color::from_u32(0x0011_0F29);
/// Behind panels and popups.
pub(crate) const SURFACE: Color = Color::from_u32(0x001F_1935);
/// The empty part of a bar.
pub(crate) const TRACK: Color = Color::from_u32(0x0037_284B);
/// Primary text.
pub(crate) const TEXT: Color = Color::from_u32(0x00FF_EFD4);
/// Secondary text: labels and key help.
pub(crate) const DIM: Color = Color::from_u32(0x00CD_C1D6);
/// Work: apricot.
pub(crate) const WORK: Color = Color::from_u32(0x00FF_AC6B);
/// Short break: mint.
pub(crate) const SHORT_BREAK: Color = Color::from_u32(0x0074_EDCD);
/// Long break: lavender.
pub(crate) const LONG_BREAK: Color = Color::from_u32(0x00CF_ADFF);
/// The phase-end alert: amber.
pub(crate) const ALERT: Color = Color::from_u32(0x00FF_C94D);
/// Done: green.
pub(crate) const SUCCESS: Color = Color::from_u32(0x007B_D88F);
/// Drop shadows, and what the screen fades towards behind a popup.
pub(crate) const SHADOW: Color = Color::from_u32(0x0007_080C);
/// Cottage silhouettes and alternating window colours at nightfall.
pub(crate) const COTTAGE: Color = Color::from_u32(0x0021_1C43);
pub(crate) const LAMPLIGHT: Color = Color::from_u32(0x00FF_DD8D);
pub(crate) const FIRELIGHT: Color = Color::from_u32(0x00FA_9872);
/// The lookout cat needs its own shade in a 16-colour sky.
pub(crate) const FUR: Color = Color::from_u32(0x000D_1026);
/// Small highlights in the landscape.
pub(crate) const AMBER_EYES: Color = Color::from_u32(0x00FF_D886);
pub(crate) const PENNANT: Color = Color::from_u32(0x00FF_695B);
pub(crate) const STARDUST: Color = Color::from_u32(0x00FF_FFED);
pub(crate) const FIREFLY: Color = Color::from_u32(0x00FF_EF90);

/// Sky gradient, receding silhouettes and lights, from the zenith down.
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub(crate) top: Color,
    pub(crate) mid: Color,
    pub(crate) low: Color,
    pub(crate) haze: Color,
    pub(crate) far: Color,
    pub(crate) near: Color,
    pub(crate) dark: Color,
    pub(crate) night: Color,
    pub(crate) light: Color,
    pub(crate) disc: Color,
    pub(crate) accent: Color,
}

/// Each phase has its own light source and horizon.
pub(crate) fn palette(phase: Phase) -> Palette {
    match phase {
        Phase::Work => Palette {
            top: Color::from_u32(0x0019_1431),
            mid: Color::from_u32(0x0058_306B),
            low: Color::from_u32(0x00E2_5D78),
            haze: Color::from_u32(0x00FF_B975),
            far: Color::from_u32(0x00AA_4B73),
            near: Color::from_u32(0x0050_295C),
            dark: Color::from_u32(0x0027_1C46),
            night: BACKGROUND,
            light: TEXT,
            disc: Color::from_u32(0x00FF_E5A1),
            accent: WORK,
        },
        Phase::ShortBreak => Palette {
            top: Color::from_u32(0x0006_1733),
            mid: Color::from_u32(0x0015_3F67),
            low: Color::from_u32(0x0049_9EB2),
            haze: Color::from_u32(0x00A4_EBD2),
            far: Color::from_u32(0x004C_8FA7),
            near: Color::from_u32(0x0025_5270),
            dark: Color::from_u32(0x0008_223A),
            night: Color::from_u32(0x0006_1224),
            light: Color::from_u32(0x00E4_FFF2),
            disc: Color::from_u32(0x00C8_FFE4),
            accent: SHORT_BREAK,
        },
        Phase::LongBreak => Palette {
            top: Color::from_u32(0x000B_0E2C),
            mid: Color::from_u32(0x0032_2773),
            low: Color::from_u32(0x0082_61C7),
            haze: Color::from_u32(0x00E9_A8EF),
            far: Color::from_u32(0x0068_46A1),
            near: Color::from_u32(0x0038_2D78),
            dark: Color::from_u32(0x001B_1C4B),
            night: Color::from_u32(0x000D_1029),
            light: Color::from_u32(0x00F6_EDFF),
            disc: Color::from_u32(0x00FD_E3FF),
            accent: LONG_BREAK,
        },
    }
}

/// The far bank cools as the last strip of sunlight meets the hills.
pub(crate) fn nightfall(p: Palette, amount: u8) -> Palette {
    Palette {
        top: mix(p.top, Color::from_u32(0x000D_1334), amount),
        mid: mix(p.mid, Color::from_u32(0x0049_3075), amount),
        low: mix(p.low, Color::from_u32(0x00B8_4680), amount),
        haze: mix(p.haze, Color::from_u32(0x00FF_9467), amount),
        far: mix(p.far, Color::from_u32(0x006E_417E), amount),
        near: mix(p.near, Color::from_u32(0x0032_275A), amount),
        disc: mix(p.disc, Color::from_u32(0x00FF_B258), amount),
        ..p
    }
}

/// `from` moved towards `to` by `weight` out of 255. A colour that is not RGB
/// yields `to`.
pub(crate) fn mix(from: Color, to: Color, weight: u8) -> Color {
    let (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) = (from, to) else {
        return to;
    };
    let blend = |start: u8, end: u8| {
        let total = u16::from(start) * u16::from(255 - weight) + u16::from(end) * u16::from(weight);
        // At most 255 × 255 / 255, so it always fits.
        u8::try_from(total / 255).unwrap_or(u8::MAX)
    };
    Color::Rgb(blend(r1, r2), blend(g1, g2), blend(b1, b2))
}

/// The start of the compact gradient and completed cycle segments.
pub(crate) fn faded(color: Color) -> Color {
    mix(color, BACKGROUND, 140)
}

/// Dims every cell of `buffer` towards the shadow colour, behind a popup.
pub(crate) fn veil(buffer: &mut Buffer) {
    for cell in &mut buffer.content {
        cell.fg = mix(cell.fg, SHADOW, 150);
        cell.bg = mix(cell.bg, SHADOW, 150);
    }
}

/// The colour of `phase`.
pub(crate) fn accent(phase: Phase) -> Color {
    match phase {
        Phase::Work => WORK,
        Phase::ShortBreak => SHORT_BREAK,
        Phase::LongBreak => LONG_BREAK,
    }
}

/// How many colours the terminal shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ColorDepth {
    /// 24-bit colour.
    TrueColor,
    /// The xterm 256-colour palette.
    Ansi256,
    /// The 16 colours of the user's theme.
    Ansi16,
    /// No colour: the terminal's own foreground and background.
    None,
}

impl ColorDepth {
    /// The tier the environment describes (P01).
    pub(crate) fn detect(environment: &Environment) -> Self {
        if environment.no_color() || environment.dumb() {
            Self::None
        } else if environment.announces_truecolor()
            || environment.windows_terminal()
            || environment.console_truecolor()
        {
            Self::TrueColor
        } else if environment.announces_256() {
            Self::Ansi256
        } else {
            Self::Ansi16
        }
    }
}

/// Fits every colour in `buffer` to `depth`. The last step of every frame.
///
/// In tier none every colour becomes `Reset`, so the terminal's own colours show and
/// no colour code is written. Left to crossterm's own no-colour handling instead, each
/// colour change would write an attribute reset that drops bold (research 3.1).
pub(crate) fn quantize(buffer: &mut Buffer, depth: ColorDepth) {
    if depth == ColorDepth::TrueColor {
        return;
    }
    for cell in &mut buffer.content {
        cell.fg = fit(cell.fg, depth);
        cell.bg = fit(cell.bg, depth);
        cell.underline_color = fit(cell.underline_color, depth);
    }
}

fn fit(color: Color, depth: ColorDepth) -> Color {
    match depth {
        ColorDepth::TrueColor => color,
        ColorDepth::Ansi256 => to_256(color),
        ColorDepth::Ansi16 => to_16(color),
        ColorDepth::None => Color::Reset,
    }
}

/// The palette's own 256-colour and 16-colour choices, which keep its contrast
/// (research 6.5 and 6.6). Other colours, from gradients and effects, take the
/// nearest match.
const PALETTE: [(Color, u8, Color); 12] = [
    (FUR, 232, Color::DarkGray),
    (BACKGROUND, 233, Color::Black),
    (SURFACE, 234, Color::Black),
    (TRACK, 237, Color::Black),
    (TEXT, 230, Color::White),
    (DIM, 251, Color::Gray),
    (WORK, 215, Color::LightRed),
    (SHORT_BREAK, 122, Color::LightCyan),
    (LONG_BREAK, 183, Color::LightBlue),
    (ALERT, 221, Color::LightYellow),
    (SUCCESS, 114, Color::LightGreen),
    (SHADOW, 232, Color::Black),
];

fn to_256(color: Color) -> Color {
    let Color::Rgb(red, green, blue) = color else {
        return color;
    };
    if let Some((_, index, _)) = PALETTE.iter().find(|(designed, _, _)| *designed == color) {
        return Color::Indexed(*index);
    }
    Color::Indexed(nearest_256([red, green, blue]))
}

fn to_16(color: Color) -> Color {
    let rgb = match color {
        Color::Rgb(red, green, blue) => [red, green, blue],
        Color::Indexed(index) => indexed_rgb(index),
        Color::Reset
        | Color::Black
        | Color::Red
        | Color::Green
        | Color::Yellow
        | Color::Blue
        | Color::Magenta
        | Color::Cyan
        | Color::Gray
        | Color::DarkGray
        | Color::LightRed
        | Color::LightGreen
        | Color::LightYellow
        | Color::LightBlue
        | Color::LightMagenta
        | Color::LightCyan
        | Color::White => return color,
    };
    if let Some((_, _, named)) = PALETTE.iter().find(|(designed, _, _)| *designed == color) {
        return *named;
    }
    ANSI_16
        .iter()
        .min_by_key(|(_, reference)| distance(rgb, *reference))
        .map_or(Color::Reset, |(named, _)| *named)
}

/// The six channel levels of the xterm colour cube, indices 16 to 231.
const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// The nearest xterm colour from the cube or the grey ramp, indices 16 to 255,
/// which the user's theme does not redefine.
fn nearest_256(rgb: [u8; 3]) -> u8 {
    let level = |channel: u8| -> u8 {
        (0_u8..6)
            .zip(CUBE)
            .min_by_key(|(_, value)| value.abs_diff(channel))
            .map_or(0, |(position, _)| position)
    };
    let [red, green, blue] = rgb.map(level);
    let cube = 16 + 36 * red + 6 * green + blue;
    let grey = (0_u8..24)
        .min_by_key(|step| distance(rgb, [8 + 10 * step; 3]))
        .unwrap_or(0);
    if distance(rgb, indexed_rgb(cube)) <= distance(rgb, [8 + 10 * grey; 3]) {
        cube
    } else {
        232 + grey
    }
}

/// The RGB value xterm gives a 256-colour index. The first 16 use the reference
/// colours below; the user's theme may differ.
pub(crate) fn indexed_rgb(index: u8) -> [u8; 3] {
    match index {
        0..=15 => ANSI_16
            .get(usize::from(index))
            .map_or([0; 3], |(_, rgb)| *rgb),
        16..=231 => {
            let offset = index - 16;
            let channel = |step: u8| CUBE.get(usize::from(step)).copied().unwrap_or(0);
            [
                channel(offset / 36),
                channel(offset / 6 % 6),
                channel(offset % 6),
            ]
        }
        232..=255 => [8 + 10 * (index - 232); 3],
    }
}

/// Reference RGB values for the 16 named colours: Windows Terminal's Campbell
/// scheme, used only to choose the nearest one.
const ANSI_16: [(Color, [u8; 3]); 16] = [
    (Color::Black, [12, 12, 12]),
    (Color::Red, [197, 15, 31]),
    (Color::Green, [19, 161, 14]),
    (Color::Yellow, [193, 156, 0]),
    (Color::Blue, [0, 55, 218]),
    (Color::Magenta, [136, 23, 152]),
    (Color::Cyan, [58, 150, 221]),
    (Color::Gray, [204, 204, 204]),
    (Color::DarkGray, [118, 118, 118]),
    (Color::LightRed, [231, 72, 86]),
    (Color::LightGreen, [22, 198, 12]),
    (Color::LightYellow, [249, 241, 165]),
    (Color::LightBlue, [59, 120, 255]),
    (Color::LightMagenta, [180, 0, 158]),
    (Color::LightCyan, [97, 214, 214]),
    (Color::White, [242, 242, 242]),
];

/// Squared distance between two RGB colours.
fn distance(left: [u8; 3], right: [u8; 3]) -> u32 {
    left.iter()
        .zip(right)
        .map(|(left, right)| u32::from(left.abs_diff(right)).pow(2))
        .sum()
}

#[cfg(test)]
pub(crate) mod tests;
