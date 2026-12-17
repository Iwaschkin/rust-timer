use super::compact::border_type;
use super::{phase_glyph, phase_label, remaining_label, render};
use crate::glyphs::GlyphTier;
use crate::motion::{Choreography, Cue, Motion};
use crate::options::Appearance;
use crate::settings::Settings;
use crate::theme::{self, ColorDepth};
use crate::timer::{Event, Phase, Timer, Transition};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use std::error::Error;
use std::time::{Duration, Instant};

const TRUECOLOR_EMOJI: Appearance = Appearance {
    depth: ColorDepth::TrueColor,
    glyphs: GlyphTier::Emoji,
};

/// The frame the program draws for `timer` at `now`: rendered, then fitted to the
/// colour tier, as the run loop does.
fn draw(
    size: (u16, u16),
    timer: &Timer,
    now: Instant,
    appearance: Appearance,
) -> Result<Buffer, Box<dyn Error>> {
    draw_at_motion(size, timer, now, appearance, Motion::On)
}

fn draw_at_motion(
    size: (u16, u16),
    timer: &Timer,
    now: Instant,
    appearance: Appearance,
    motion: Motion,
) -> Result<Buffer, Box<dyn Error>> {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1))?;
    terminal.draw(|frame| {
        render(frame, timer, now, appearance, motion);
        theme::quantize(frame.buffer_mut(), appearance.depth);
    })?;
    Ok(terminal.backend().buffer().clone())
}

/// The frame's text as a terminal shows it, one line per row.
fn text(buffer: &Buffer) -> String {
    rows(buffer)
        .map(|row| {
            drawn(row)
                .map(ratatui::buffer::Cell::symbol)
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn rows(buffer: &Buffer) -> impl Iterator<Item = &[ratatui::buffer::Cell]> + '_ {
    buffer.content.chunks(usize::from(buffer.area.width.max(1)))
}

/// The cells of `row` a terminal draws: a wide glyph covers the cell after it,
/// which ratatui resets and the terminal never shows.
fn drawn(row: &[ratatui::buffer::Cell]) -> impl Iterator<Item = &ratatui::buffer::Cell> + '_ {
    let mut hidden = 0_usize;
    row.iter().filter(move |cell| {
        if hidden > 0 {
            hidden -= 1;
            return false;
        }
        hidden = ratatui::text::Span::raw(cell.symbol())
            .width()
            .saturating_sub(1);
        true
    })
}

/// Skips `count` phases ahead of a fresh timer.
fn skipped(count: usize, now: Instant) -> Timer {
    let mut timer = Timer::start(Settings::default(), now);
    for _ in 0..count {
        assert_eq!(timer.apply(Event::Skip, now), Transition::Skipped);
    }
    timer
}

/// A running work phase, a paused one, a ready short break and a ready long break.
fn scenes(now: Instant) -> Vec<Timer> {
    let running = Timer::start(Settings::default(), now);
    let mut paused = Timer::start(Settings::default(), now);
    assert_eq!(
        paused.apply(Event::Toggle, now + Duration::from_secs(90)),
        Transition::Paused
    );
    vec![running, paused, skipped(1, now), skipped(7, now)]
}

/// Every cell a terminal draws.
fn drawn_cells(buffer: &Buffer) -> impl Iterator<Item = &ratatui::buffer::Cell> + '_ {
    rows(buffer).flat_map(drawn)
}

fn colors(buffer: &Buffer) -> impl Iterator<Item = Color> + '_ {
    buffer
        .content
        .iter()
        .flat_map(|cell| [cell.fg, cell.bg, cell.underline_color])
}

#[test]
fn remaining_label_rounds_up_to_whole_seconds() {
    let cases = [
        (Duration::from_secs(25 * 60), "25:00"),
        (Duration::from_millis(24 * 60_000 + 59_001), "25:00"),
        (Duration::from_secs(24 * 60 + 59), "24:59"),
        (Duration::from_millis(1), "00:01"),
        (Duration::ZERO, "00:00"),
        (Duration::from_secs(99 * 60), "99:00"),
    ];
    for (remaining, expected) in cases {
        assert_eq!(remaining_label(remaining), expected, "{remaining:?}");
    }
}

#[test]
fn renders_in_tiny_terminals() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    for timer in scenes(base) {
        for size in [(0, 0), (1, 1), (10, 3), (30, 8)] {
            for glyphs in [GlyphTier::Emoji, GlyphTier::Symbols, GlyphTier::Ascii] {
                let appearance = Appearance {
                    depth: ColorDepth::Ansi256,
                    glyphs,
                };
                draw(size, &timer, base, appearance)?;
            }
        }
    }
    Ok(())
}

#[test]
fn frame_shows_phase_state_round_and_keys() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let mut timer = Timer::start(Settings::default(), base);
    let running = text(&draw((60, 10), &timer, base, TRUECOLOR_EMOJI)?);
    for wanted in [
        "Work",
        "Running",
        "Round 1 of 4",
        "25:00",
        "space",
        "pause",
        "skip",
        "quit",
    ] {
        assert!(running.contains(wanted), "{wanted:?} in\n{running}");
    }
    assert_eq!(
        timer.apply(Event::Toggle, base + Duration::from_secs(61)),
        Transition::Paused
    );
    let paused = text(&draw(
        (60, 10),
        &timer,
        base + Duration::from_secs(61),
        TRUECOLOR_EMOJI,
    )?);
    for wanted in ["Work", "Paused", "23:59"] {
        assert!(paused.contains(wanted), "{wanted:?} in\n{paused}");
    }
    Ok(())
}

#[test]
fn break_shows_round_it_follows() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let short = text(&draw((60, 10), &skipped(3, base), base, TRUECOLOR_EMOJI)?);
    for wanted in ["Short break", "Ready", "Round 2 of 4"] {
        assert!(short.contains(wanted), "{wanted:?} in\n{short}");
    }
    let long = text(&draw((60, 10), &skipped(7, base), base, TRUECOLOR_EMOJI)?);
    for wanted in ["Long break", "Ready", "Round 4 of 4"] {
        assert!(long.contains(wanted), "{wanted:?} in\n{long}");
    }
    Ok(())
}

#[test]
fn frames_quantize_to_256() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let appearance = Appearance {
        depth: ColorDepth::Ansi256,
        glyphs: GlyphTier::Emoji,
    };
    for timer in scenes(base) {
        let buffer = draw((80, 24), &timer, base, appearance)?;
        for color in colors(&buffer) {
            let fits = matches!(color, Color::Reset | Color::Indexed(16..=255));
            assert!(fits, "{color:?}");
        }
    }
    let mut ramp = Buffer::empty(ratatui::layout::Rect::new(0, 0, 64, 4));
    for (cell, step) in ramp.content.iter_mut().zip(0_u8..=255) {
        cell.fg = Color::Rgb(step.wrapping_mul(4), 255 - step, step.wrapping_mul(7));
        cell.bg = Color::Rgb(step, step, step);
    }
    theme::quantize(&mut ramp, ColorDepth::Ansi256);
    for color in colors(&ramp) {
        assert!(
            matches!(color, Color::Reset | Color::Indexed(16..=255)),
            "{color:?}"
        );
    }
    Ok(())
}

#[test]
fn frames_quantize_to_16() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let appearance = Appearance {
        depth: ColorDepth::Ansi16,
        glyphs: GlyphTier::Symbols,
    };
    for timer in scenes(base) {
        let buffer = draw((80, 24), &timer, base, appearance)?;
        for color in colors(&buffer) {
            let named = !matches!(color, Color::Rgb(..) | Color::Indexed(_));
            assert!(named, "{color:?}");
        }
    }
    Ok(())
}

#[test]
fn no_color_keeps_modifiers() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let appearance = Appearance {
        depth: ColorDepth::None,
        glyphs: GlyphTier::Ascii,
    };
    for timer in scenes(base) {
        let buffer = draw((80, 24), &timer, base, appearance)?;
        for color in colors(&buffer) {
            assert_eq!(color, Color::Reset);
        }
        let bold = buffer
            .content
            .iter()
            .any(|cell| cell.modifier.contains(Modifier::BOLD));
        assert!(bold, "labels stay bold without colour");
    }
    Ok(())
}

#[test]
fn background_is_painted() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    for depth in [
        ColorDepth::TrueColor,
        ColorDepth::Ansi256,
        ColorDepth::Ansi16,
    ] {
        let appearance = Appearance {
            depth,
            glyphs: GlyphTier::Emoji,
        };
        for timer in scenes(base) {
            let buffer = draw((80, 24), &timer, base, appearance)?;
            let unpainted = drawn_cells(&buffer)
                .filter(|cell| cell.bg == Color::Reset)
                .count();
            assert_eq!(unpainted, 0, "{depth:?}");
        }
    }
    Ok(())
}

#[test]
fn phases_differ_beyond_colour() -> Result<(), Box<dyn Error>> {
    let phases = [Phase::Work, Phase::ShortBreak, Phase::LongBreak];
    for (position, first) in phases.iter().enumerate() {
        for second in phases.iter().skip(position + 1) {
            assert_ne!(phase_label(*first), phase_label(*second));
            assert_ne!(border_type(*first), border_type(*second));
            for tier in [GlyphTier::Emoji, GlyphTier::Symbols, GlyphTier::Ascii] {
                assert_ne!(
                    tier.glyph(phase_glyph(*first)),
                    tier.glyph(phase_glyph(*second)),
                    "{tier:?}"
                );
            }
        }
    }
    // The same cell crosses a gap in the sunset, the cutout of the crescent
    // and the solid face of the full moon, even with every colour removed.
    let now = Instant::now();
    let plain = Appearance {
        depth: ColorDepth::None,
        glyphs: GlyphTier::Ascii,
    };
    for (advances, pixel) in [(0, "▀"), (1, " "), (7, "█")] {
        let buffer = draw((96, 30), &skipped(advances, now), now, plain)?;
        let disc = buffer.cell((83, 11)).ok_or("missing disc")?;
        assert_eq!(disc.symbol(), pixel, "after {advances} advances");
    }
    Ok(())
}

/// Writes HTML renders of the main scenes to `target/preview/`, for design review
/// in a browser. Run with `cargo test -- --ignored preview_screens`.
#[test]
#[ignore = "writes files for a person to look at; not evidence for any row"]
fn preview_screens() -> Result<(), Box<dyn Error>> {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/preview");
    std::fs::create_dir_all(&directory)?;
    let base = Instant::now();
    let later = base + Duration::from_secs(7 * 60 + 18);
    let mut running = skipped(2, base);
    assert_eq!(running.apply(Event::Toggle, base), Transition::Started);
    let mut paused = Timer::start(Settings::default(), base);
    assert_eq!(paused.apply(Event::Toggle, later), Transition::Paused);
    let mut expired = Timer::start(Settings::default(), base);
    assert_eq!(
        expired.apply(Event::Tick, base + WORK_LENGTH),
        Transition::Elapsed
    );
    let mut long = skipped(7, base);
    assert_eq!(long.apply(Event::Toggle, base), Transition::Started);
    let mut meteor = skipped(7, base);
    assert_eq!(meteor.apply(Event::Toggle, base), Transition::Started);
    let mut short = skipped(1, base);
    assert_eq!(short.apply(Event::Toggle, base), Transition::Started);
    let named = [
        ("work-running", running, later),
        ("work-paused", paused, later),
        ("short-ready", expired, base + WORK_LENGTH),
        ("short-running", short, base + Duration::from_secs(196)),
        ("long-running", long, later),
        ("long-star", meteor, base + Duration::from_secs(451)),
        (
            "work-dusk",
            Timer::start(Settings::default(), base),
            base + WORK_LENGTH - Duration::from_secs(12),
        ),
        ("long-ready", skipped(7, base), base),
        (
            "work-twilight",
            Timer::start(Settings::default(), base),
            base + WORK_LENGTH * 9 / 10,
        ),
    ];
    for (name, timer, now) in &named {
        for (size_name, size) in [
            ("large", (96, 30)),
            ("tall", (132, 36)),
            ("narrow", (48, 16)),
            ("readme", (80, 24)),
            ("medium", (60, 18)),
            ("small", (36, 10)),
        ] {
            for (tier_name, depth) in [
                ("truecolor", ColorDepth::TrueColor),
                ("256", ColorDepth::Ansi256),
                ("16", ColorDepth::Ansi16),
                ("none", ColorDepth::None),
            ] {
                let appearance = Appearance {
                    depth,
                    glyphs: GlyphTier::Emoji,
                };
                let buffer = draw(size, timer, *now, appearance)?;
                let file = directory.join(format!("{name}-{size_name}-{tier_name}.html"));
                std::fs::write(file, html(&buffer))?;
                let plain = directory.join(format!("{name}-{size_name}-{tier_name}.txt"));
                std::fs::write(plain, text(&buffer))?;
            }
        }
    }
    let films = [
        (
            "intro",
            Timer::start(Settings::default(), base),
            Cue::Start,
            150,
        ),
        ("alert", skipped(1, base), Cue::Ready, 300),
    ];
    for (name, timer, cue, step) in films {
        let mut choreography = Choreography::new(Motion::On);
        choreography.cue(cue);
        for frame_number in 1..=6_u32 {
            let buffer = draw_moving(&timer, base, &mut choreography, step)?;
            let file = directory.join(format!("{name}-frame{frame_number}.html"));
            std::fs::write(file, html(&buffer))?;
        }
    }
    Ok(())
}

/// One 100 × 30 frame with the effects advanced by `step` milliseconds, drawn in
/// the loop's order: widgets, effects, colour tier.
fn draw_moving(
    timer: &Timer,
    now: Instant,
    choreography: &mut Choreography,
    step: u64,
) -> Result<Buffer, Box<dyn Error>> {
    let mut terminal = Terminal::new(TestBackend::new(100, 30))?;
    terminal.draw(|frame| {
        render(frame, timer, now, TRUECOLOR_EMOJI, Motion::On);
        choreography.render(Duration::from_millis(step), frame.buffer_mut());
        theme::quantize(frame.buffer_mut(), ColorDepth::TrueColor);
    })?;
    Ok(terminal.backend().buffer().clone())
}

/// The buffer as an HTML page of fixed-width cells, in the font the owner's
/// terminal uses.
fn html(buffer: &Buffer) -> String {
    let mut page = String::from(
        "<!doctype html><meta charset=\"utf-8\"><body style=\"margin:0;background:#000\">\
         <div style=\"font:20px/1.25 'JetBrains Mono','Segoe UI Emoji',monospace;padding:0\">",
    );
    let width = usize::from(buffer.area.width.max(1));
    for row in buffer.content.chunks(width) {
        page.push_str("<div style=\"display:flex;height:1.25em\">");
        let mut skip = 0_usize;
        for cell in row {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            let symbol = cell.symbol();
            let cells = unicode_cells(symbol);
            skip = cells.saturating_sub(1);
            let weight = if cell.modifier.contains(Modifier::BOLD) {
                "bold"
            } else {
                "normal"
            };
            let (mut foreground, mut background) =
                (css(cell.fg, "#e6e9f2"), css(cell.bg, "#0c0c0c"));
            if cell.modifier.contains(Modifier::REVERSED) {
                std::mem::swap(&mut foreground, &mut background);
            }
            // Terminals draw block elements as rectangles, not font glyphs, whose
            // edges leave hairlines between cells; paint them the same way.
            let (symbol, background) = match left_eighths(symbol) {
                Some(eighths) => {
                    let edge = f32::from(eighths) * 12.5;
                    (
                        " ",
                        format!(
                            "linear-gradient(to right,{foreground} {edge}%,{background} {edge}%)"
                        ),
                    )
                }
                None if symbol == "▀" || symbol == "▄" => {
                    let direction = if symbol == "▀" { "bottom" } else { "top" };
                    (
                        " ",
                        format!(
                            "linear-gradient(to {direction},{foreground} 50%,{background} 50%)"
                        ),
                    )
                }
                None => (symbol, background),
            };
            page.push_str(&format!(
                "<span style=\"display:inline-block;width:{cells}ch;white-space:pre;\
                 color:{foreground};background:{background};font-weight:{weight}\">{}</span>",
                escape(symbol),
            ));
        }
        page.push_str("</div>");
    }
    page.push_str("</div></body>");
    page
}

/// How many eighths of the cell, from the left, a block element fills.
fn left_eighths(symbol: &str) -> Option<u8> {
    match symbol {
        "▏" => Some(1),
        "▎" => Some(2),
        "▍" => Some(3),
        "▌" => Some(4),
        "▋" => Some(5),
        "▊" => Some(6),
        "▉" => Some(7),
        "█" => Some(8),
        _ => None,
    }
}

fn unicode_cells(symbol: &str) -> usize {
    ratatui::text::Span::raw(symbol).width().max(1)
}

fn escape(symbol: &str) -> String {
    symbol
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn css(color: Color, default: &str) -> String {
    let rgb = match color {
        Color::Rgb(red, green, blue) => [red, green, blue],
        Color::Indexed(index) => theme::indexed_rgb(index),
        Color::Reset => return default.to_owned(),
        Color::Black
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
        | Color::White => theme::tests::named_rgb(color).unwrap_or_default(),
    };
    let [red, green, blue] = rgb;
    format!("#{red:02x}{green:02x}{blue:02x}")
}

const WORK_LENGTH: Duration = Duration::from_secs(25 * 60);

fn is_block(cell: &ratatui::buffer::Cell) -> bool {
    "█▀▄▌▐▖▗▘▙▚▛▜▝▞▟".contains(cell.symbol()) && !cell.symbol().trim().is_empty()
}

fn count(buffer: &Buffer, wanted: impl Fn(&ratatui::buffer::Cell) -> bool) -> usize {
    buffer.content.iter().filter(|cell| wanted(cell)).count()
}

#[test]
fn large_layout_shows_afterglow_and_next_phase() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let timer = Timer::start(Settings::default(), base);
    let now = base + WORK_LENGTH / 3;
    for size in [(80, 24), (96, 30), (141, 42)] {
        let buffer = draw(size, &timer, now, TRUECOLOR_EMOJI)?;
        let shown = text(&buffer);
        for wanted in [
            "P O M O D O R O",
            "ROUND  01 / 04",
            "WORK",
            "RUNNING",
            "08:20 elapsed",
            "33%",
            "25:00 total",
            "SPACE",
            "quit",
            "Next   Short break  05:00",
        ] {
            assert!(shown.contains(wanted), "{wanted:?} in\n{shown}");
        }
        assert!(count(&buffer, |cell| cell.symbol() == "▀") > 200);
    }
    Ok(())
}

#[test]
fn next_phase_uses_custom_cycle_and_lengths() -> Result<(), Box<dyn Error>> {
    let now = Instant::now();
    let mut timer = Timer::start(
        Settings {
            work: "43".parse()?,
            long_break: "17".parse()?,
            every: "1".parse()?,
            ..Settings::default()
        },
        now,
    );
    let view =
        |timer: &Timer| draw((80, 24), timer, now, TRUECOLOR_EMOJI).map(|frame| text(&frame));
    assert!(view(&timer)?.contains("Next   Long break  17:00"));
    assert_eq!(timer.apply(Event::Skip, now), Transition::Skipped);
    assert!(view(&timer)?.contains("Start long break"));
    assert_eq!(timer.apply(Event::Toggle, now), Transition::Started);
    assert!(view(&timer)?.contains("Next   Work  43:00"));
    assert_eq!(timer.apply(Event::Skip, now), Transition::Skipped);
    assert!(view(&timer)?.contains("ROUND  01 / 01"));
    Ok(())
}

#[test]
fn medium_layout_fits_clock_progress_and_keys() -> Result<(), Box<dyn Error>> {
    let now = Instant::now();
    let timer = Timer::start(Settings::default(), now);
    for size in [(48, 16), (60, 18), (79, 24)] {
        let buffer = draw(size, &timer, now, TRUECOLOR_EMOJI)?;
        let shown = text(&buffer);
        for wanted in ["WORK", "RUNNING", "ROUND  01 / 04", "SPACE", "quit", "0%"] {
            assert!(shown.contains(wanted), "{wanted:?} in\n{shown}");
        }
        assert!(count(&buffer, |cell| cell.symbol() == "▀") > 80);
    }
    Ok(())
}

#[test]
fn compact_layout_keeps_essentials() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let timer = Timer::start(Settings::default(), base);
    let buffer = draw((40, 10), &timer, base, TRUECOLOR_EMOJI)?;
    let shown = text(&buffer);
    for wanted in ["Work", "Running", "25:00", "space", "skip", "quit"] {
        assert!(shown.contains(wanted), "{wanted:?} in\n{shown}");
    }
    Ok(())
}

#[test]
fn gradient_bar_fills_by_eighths() {
    let base = Instant::now();
    let timer = Timer::start(Settings::default(), base);
    let area = ratatui::layout::Rect::new(0, 0, 10, 1);
    let mut buffer = Buffer::empty(area);
    super::bar::render(
        &mut buffer,
        area,
        timer.progress(base + WORK_LENGTH * 33 / 80),
        theme::WORK,
    );
    let symbols: Vec<&str> = buffer.content.iter().map(|cell| cell.symbol()).collect();
    assert_eq!(symbols, ["█", "█", "█", "█", "▏", " ", " ", " ", " ", " "]);
    let first = buffer.content.first().map(|cell| cell.fg);
    assert_eq!(
        first,
        Some(theme::faded(theme::WORK)),
        "the ramp starts faded"
    );
    let edge = buffer.content.get(4).map(|cell| cell.fg);
    assert_eq!(
        edge,
        Some(theme::WORK),
        "the leading edge shows the accent in full"
    );
    let mut full = Buffer::empty(area);
    super::bar::render(
        &mut full,
        area,
        timer.progress(base + WORK_LENGTH),
        theme::WORK,
    );
    let last = full
        .content
        .last()
        .map(|cell| (cell.symbol().to_owned(), cell.fg));
    assert_eq!(
        last,
        Some(("█".to_owned(), theme::WORK)),
        "the ramp ends in the accent"
    );
}

#[test]
fn landscape_tracks_phase_time_and_respects_motion() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let mut timer = Timer::start(Settings::default(), base);
    let size = (96, 30);
    let later = base + WORK_LENGTH * 9 / 10;
    let still = |timer: &Timer, now, motion| -> Result<Vec<_>, Box<dyn Error>> {
        let frame = draw_at_motion(size, timer, now, TRUECOLOR_EMOJI, motion)?;
        // Right edge of the sky, sun and water, clear of the digits and footer.
        Ok(rows(&frame)
            .take(24)
            .flat_map(|row| row.iter().skip(76).cloned())
            .collect())
    };
    let start = still(&timer, base, Motion::On)?;
    let end = still(&timer, later, Motion::On)?;
    assert_ne!(start, end);
    assert_eq!(start, still(&timer, later, Motion::Off)?);
    assert_eq!(timer.apply(Event::Toggle, later), Transition::Paused);
    assert_eq!(end, still(&timer, later + WORK_LENGTH, Motion::On)?);
    assert_eq!(
        timer.apply(Event::Toggle, later + WORK_LENGTH),
        Transition::Resumed
    );
    assert_eq!(end, still(&timer, later + WORK_LENGTH, Motion::On)?);
    Ok(())
}

#[test]
fn nightfall_lights_the_shore_in_the_last_fifth_of_work() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let check_lamps = |timer: &Timer, now, motion, expected| -> Result<(), Box<dyn Error>> {
        for size in [(80, 24), (96, 30)] {
            let buffer = draw_at_motion(size, timer, now, TRUECOLOR_EMOJI, motion)?;
            let lit = colors(&buffer)
                .filter(|color| matches!(*color, theme::LAMPLIGHT | theme::FIRELIGHT))
                .count();
            assert_eq!(lit, expected, "{size:?} {motion:?}");
        }
        Ok(())
    };
    for work in ["1", "25", "99"] {
        let mut timer = Timer::start(
            Settings {
                work: work.parse()?,
                ..Settings::default()
            },
            base,
        );
        let length = timer.length();
        let dusk = base + length * 99 / 100;
        check_lamps(&timer, base + length * 4 / 5, Motion::On, 0)?;
        check_lamps(&timer, base + length * 9 / 10, Motion::On, 4)?;
        check_lamps(&timer, dusk, Motion::On, 8)?;
        check_lamps(&timer, dusk, Motion::Off, 0)?;
        assert_eq!(timer.apply(Event::Toggle, dusk), Transition::Paused);
        check_lamps(&timer, dusk + length, Motion::On, 8)?;
    }
    for skips in [1, 7] {
        let mut rest = skipped(skips, base);
        assert_eq!(rest.apply(Event::Toggle, base), Transition::Started);
        check_lamps(&rest, base + rest.length() * 99 / 100, Motion::On, 0)?;
    }
    Ok(())
}

/// Half-cell coordinates of an ink in a rendered landscape.
fn dots(buffer: &Buffer, ink: Color) -> Vec<(usize, usize)> {
    let mut points = Vec::new();
    for (row, cells) in rows(buffer).enumerate() {
        for (x, cell) in cells.iter().enumerate() {
            for (half, color) in [cell.fg, cell.bg].into_iter().enumerate() {
                if color == ink {
                    points.push((x, 2 * row + half));
                }
            }
        }
    }
    points
}

#[test]
fn lookout_cat_visits_round_two_and_blinks() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    for skips in [0, 2, 4] {
        let mut timer = skipped(skips, base);
        if skips != 0 {
            assert_eq!(timer.apply(Event::Toggle, base), Transition::Started);
        }
        for size in [(48, 16), (80, 24), (96, 30), (132, 36)] {
            let frame = draw(size, &timer, base, TRUECOLOR_EMOJI)?;
            let eyes = dots(&frame, theme::AMBER_EYES);
            if skips == 2 && size.0 >= 80 {
                assert_eq!(eyes.len(), 2, "{size:?}");
                let blink = draw(
                    size,
                    &timer,
                    base + Duration::from_secs(17),
                    TRUECOLOR_EMOJI,
                )?;
                assert!(dots(&blink, theme::AMBER_EYES).is_empty());
                let open = draw(
                    size,
                    &timer,
                    base + Duration::from_millis(17_500),
                    TRUECOLOR_EMOJI,
                )?;
                assert_eq!(dots(&open, theme::AMBER_EYES), eyes);
            } else {
                assert!(eyes.is_empty());
            }
        }
    }
    Ok(())
}

#[test]
fn sailboat_crosses_the_lake_over_the_configured_break() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    for length in ["1", "5", "99"] {
        let mut timer = Timer::start(
            Settings {
                short_break: length.parse()?,
                ..Settings::default()
            },
            base,
        );
        assert_eq!(timer.apply(Event::Skip, base), Transition::Skipped);
        assert_eq!(timer.apply(Event::Toggle, base), Transition::Started);
        for size in [(48, 16), (80, 24), (96, 30), (132, 36)] {
            let width = usize::from(size.0);
            let flag = |percent| -> Result<_, Box<dyn Error>> {
                let frame = draw(
                    size,
                    &timer,
                    base + timer.length() * percent / 100,
                    TRUECOLOR_EMOJI,
                )?;
                let (x, y) = dots(&frame, theme::PENNANT)
                    .into_iter()
                    .next()
                    .ok_or_else(|| format!("missing pennant at {size:?}, {percent}%"))?;
                assert!(y > usize::from(size.1), "flag above lake at {size:?}");
                Ok(x)
            };
            let (left, middle, right) = (flag(0)?, flag(50)?, flag(99)?);
            assert!(left >= width / 2 && left < middle && middle < right && right < width * 5 / 6);
            assert!((2 * middle).abs_diff(left + right) <= 2);
        }
    }
    Ok(())
}

#[test]
fn shooting_star_crosses_once_at_mid_break() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    for length in ["1", "15", "99"] {
        let mut timer = Timer::start(
            Settings {
                long_break: length.parse()?,
                ..Settings::default()
            },
            base,
        );
        for _ in 0..7 {
            assert_eq!(timer.apply(Event::Skip, base), Transition::Skipped);
        }
        assert_eq!(timer.apply(Event::Toggle, base), Transition::Started);
        let mid = base + timer.length() / 2;
        for size in [(48, 16), (80, 24), (96, 30)] {
            let star = |now| -> Result<_, Box<dyn Error>> {
                Ok(dots(
                    &draw(size, &timer, now, TRUECOLOR_EMOJI)?,
                    theme::STARDUST,
                ))
            };
            assert!(star(mid - Duration::from_millis(1))?.is_empty());
            let start = star(mid)?;
            let later = star(mid + Duration::from_millis(750))?;
            let ([(x0, y0)], [(x1, y1)]) = (start.as_slice(), later.as_slice()) else {
                return Err(format!("missing star at {size:?}").into());
            };
            assert!(x1 < x0 && y1 > y0);
            assert!(star(mid + Duration::from_secs(5))?.is_empty());
            assert!(star(mid + timer.length() / 3)?.is_empty());
        }
    }
    Ok(())
}

#[test]
fn fireflies_glow_only_at_nightfall() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let timer = Timer::start(Settings::default(), base);
    for size in [(48, 16), (80, 24), (96, 30)] {
        let lights = |now| -> Result<_, Box<dyn Error>> {
            Ok(dots(
                &draw(size, &timer, now, TRUECOLOR_EMOJI)?,
                theme::FIREFLY,
            ))
        };
        assert!(lights(base + WORK_LENGTH * 3 / 4)?.is_empty());
        let dusk = base + WORK_LENGTH - Duration::from_secs(12);
        let sparks = lights(dusk)?;
        assert!(!sparks.is_empty(), "{size:?}");
        assert_ne!(lights(dusk + Duration::from_secs(2))?, sparks);
    }
    Ok(())
}

#[test]
fn landscape_details_use_only_phase_time() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    for (skips, second, ink) in [
        (2, 17, theme::AMBER_EYES),
        (2, 1488, theme::FIREFLY),
        (1, 150, theme::PENNANT),
        (7, 451, theme::STARDUST),
    ] {
        let mut timer = skipped(skips, base);
        assert_eq!(timer.apply(Event::Toggle, base), Transition::Started);
        let now = base + Duration::from_secs(second);
        let later = now + Duration::from_secs(33);
        let size = (96, 30);
        let opening = draw(size, &timer, base, TRUECOLOR_EMOJI)?;
        let running = draw(size, &timer, now, TRUECOLOR_EMOJI)?;
        let still = draw_at_motion(size, &timer, now, TRUECOLOR_EMOJI, Motion::Off)?;
        assert_ne!(dots(&opening, ink), dots(&running, ink));
        assert_eq!(dots(&opening, ink), dots(&still, ink));
        assert_eq!(timer.apply(Event::Toggle, now), Transition::Paused);
        let frozen = draw(size, &timer, now, TRUECOLOR_EMOJI)?;
        assert_eq!(dots(&frozen, ink), dots(&running, ink));
        assert_eq!(frozen, draw(size, &timer, later, TRUECOLOR_EMOJI)?);
        assert_eq!(timer.apply(Event::Toggle, later), Transition::Resumed);
        assert_eq!(running, draw(size, &timer, later, TRUECOLOR_EMOJI)?);
    }
    Ok(())
}

#[test]
fn cat_stands_out_against_the_sky_in_sixteen_colours() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let mut timer = skipped(2, base);
    assert_eq!(timer.apply(Event::Toggle, base), Transition::Started);
    let appearance = Appearance {
        depth: ColorDepth::Ansi16,
        ..TRUECOLOR_EMOJI
    };
    let frame = draw((80, 24), &timer, base, appearance)?;
    let sky = frame.cell((3, 4)).ok_or("sky")?;
    let face = frame.cell((7, 4)).ok_or("face")?;
    let eye = frame.cell((6, 4)).ok_or("eye")?;
    assert_ne!(face.bg, sky.bg);
    assert_ne!(eye.bg, face.bg);
    Ok(())
}

#[test]
fn ribbon_shows_the_cycle() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let mut timer = skipped(2, base);
    assert_eq!(timer.apply(Event::Toggle, base), Transition::Started);
    let segments: Vec<_> = timer.segments().collect();
    assert_eq!(segments.len(), 8);
    let widths: Vec<u16> = super::ribbon::widths(timer.segments(), 67)
        .ok_or("67 cells fit")?
        .collect();
    assert_eq!(widths.iter().sum::<u16>() + 7, 67);
    // 60 cells after the 7 gaps, over a 130-minute cycle.
    for (segment, width) in segments.iter().zip(&widths) {
        let exact = segment.length.as_secs() * 60 / (130 * 60);
        assert!(
            u64::from(*width).abs_diff(exact) <= 1,
            "{segment:?}: {width} cells"
        );
    }
    let (work, short) = (widths.first().copied(), widths.get(1).copied());
    assert!(work > short.map(|cells| cells * 3), "{widths:?}");
    let area = ratatui::layout::Rect::new(0, 0, 67, 1);
    let mut buffer = Buffer::empty(area);
    let half = timer.progress(base + WORK_LENGTH / 2);
    assert!(super::ribbon::render(
        &mut buffer,
        area,
        timer.segments(),
        timer.position(),
        half
    ));
    let first = buffer
        .content
        .first()
        .map(|cell| (cell.symbol().to_owned(), cell.fg));
    assert_eq!(
        first,
        Some(("█".to_owned(), theme::faded(theme::WORK))),
        "W1 passed"
    );
    let last = buffer.content.last().map(|cell| cell.bg);
    assert_eq!(last, Some(theme::TRACK), "the long break is still to come");
    let many = Timer::start(
        Settings {
            every: "99".parse()?,
            ..Settings::default()
        },
        base,
    );
    assert!(
        super::ribbon::widths(many.segments(), 60).is_none(),
        "198 phases need more room"
    );
    let frame = draw((80, 32), &timer, base + WORK_LENGTH / 2, TRUECOLOR_EMOJI)?;
    let ribbon = rows(&frame).nth(28).ok_or("missing cycle ribbon")?;
    assert_eq!(
        ribbon.iter().filter(|c| c.bg == theme::TRACK).count(),
        72 - 7
    );
    Ok(())
}

#[test]
fn ready_announces_next_phase() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let mut timer = Timer::start(Settings::default(), base);
    let end = base + WORK_LENGTH;
    assert_eq!(timer.apply(Event::Tick, end), Transition::Elapsed);
    let buffer = draw((80, 24), &timer, end, TRUECOLOR_EMOJI)?;
    let shown = text(&buffer);
    for wanted in [
        "TIME'S UP",
        "SHORT BREAK READY",
        "ROUND  01 / 04",
        "SPACE   Start short break",
        "skip",
        "quit",
    ] {
        assert!(shown.contains(wanted), "{wanted:?} in\n{shown}");
    }
    assert!(count(&buffer, |cell| cell.fg == theme::ALERT) >= 20);
    let compact = draw((40, 10), &timer, end, TRUECOLOR_EMOJI)?;
    assert!(
        count(&compact, |cell| cell.fg == theme::ALERT
            && cell.symbol() == "━")
            > 20
    );
    assert!(count(&compact, |cell| cell.bg == theme::SHADOW) > 10);
    assert!(text(&compact).contains("5 min · round 1 of 4"));
    Ok(())
}

#[test]
fn ready_footer_focuses_on_the_loaded_phase_until_started() -> Result<(), Box<dyn Error>> {
    let now = Instant::now();
    for (skips, phase) in [(1, "short break"), (2, "work"), (7, "long break")] {
        for size in [(48, 16), (61, 19), (80, 24), (132, 36)] {
            let mut timer = skipped(skips, now);
            for depth in [
                ColorDepth::TrueColor,
                ColorDepth::Ansi256,
                ColorDepth::Ansi16,
                ColorDepth::None,
            ] {
                let appearance = Appearance {
                    depth,
                    glyphs: GlyphTier::Ascii,
                };
                let buffer = draw_at_motion(size, &timer, now, appearance, Motion::Off)?;
                let shown = text(&buffer);
                for label in [
                    format!("SPACE   Start {phase}"),
                    "S  skip".into(),
                    "Q  quit".into(),
                ] {
                    assert!(shown.contains(&label), "{label} at {size:?}\n{shown}");
                }
                for obsolete in ["elapsed", "total", "Next", "%"] {
                    assert!(!shown.contains(obsolete), "{obsolete} at {size:?}\n{shown}");
                }
                let cap = rows(&buffer)
                    .skip(usize::from(size.1) - 6)
                    .flatten()
                    .find(|c| c.symbol() == "P")
                    .ok_or("missing Space key")?;
                if depth == ColorDepth::None {
                    assert!(cap.modifier.contains(Modifier::REVERSED));
                } else {
                    assert_ne!(cap.fg, cap.bg);
                }
            }
            assert_eq!(timer.apply(Event::Toggle, now), Transition::Started);
            let started = text(&draw(size, &timer, now, TRUECOLOR_EMOJI)?);
            assert!(started.contains("0%") && started.contains("pause"));
            assert!(!started.contains("Start "));
        }
    }
    Ok(())
}

#[test]
fn notice_explains_the_last_advance_until_started() -> Result<(), Box<dyn Error>> {
    let now = Instant::now();
    let mut timer = skipped(1, now);
    let later = now + WORK_LENGTH;
    assert_eq!(timer.apply(Event::Tick, later), Transition::Unchanged);
    let plain = Appearance {
        glyphs: GlyphTier::Ascii,
        depth: ColorDepth::None,
    };
    for (size, appearance) in [
        ((36, 10), plain),
        ((48, 16), TRUECOLOR_EMOJI),
        ((80, 24), TRUECOLOR_EMOJI),
    ] {
        let shown = text(&draw(size, &timer, later, appearance)?).to_ascii_lowercase();
        assert!(shown.contains("phase skipped"), "{shown}");
        assert!(!shown.contains("time's up"), "{shown}");
        assert!(
            shown.contains("short break is ready") || shown.contains("short break ready"),
            "{shown}"
        );
    }
    assert_eq!(timer.apply(Event::Toggle, later), Transition::Started);
    let end = later + timer.length();
    assert_eq!(timer.apply(Event::Tick, end), Transition::Elapsed);
    let expired = text(&draw((36, 10), &timer, end, plain)?);
    assert!(expired.contains("Time's up"), "{expired}");
    assert!(!expired.contains("Phase skipped"), "{expired}");
    assert_eq!(timer.apply(Event::Skip, end), Transition::Skipped);
    let skipped = text(&draw((36, 10), &timer, end, plain)?);
    assert!(skipped.contains("Phase skipped"), "{skipped}");
    assert!(skipped.contains("round 2 of 4"), "{skipped}");
    Ok(())
}

#[test]
fn compact_keys_show_the_current_space_action_and_quit() -> Result<(), Box<dyn Error>> {
    let now = Instant::now();
    let mut timer = Timer::start(Settings::default(), now);
    for (event, expected, action) in [
        (Event::Tick, Transition::Unchanged, "pause"),
        (Event::Toggle, Transition::Paused, "resume"),
        (Event::Toggle, Transition::Resumed, "pause"),
        (Event::Skip, Transition::Skipped, "start"),
    ] {
        assert_eq!(timer.apply(event, now), expected);
        let shown = text(&draw((36, 10), &timer, now, TRUECOLOR_EMOJI)?);
        let footer = shown.lines().last().ok_or("missing key help")?;
        let words: Vec<_> = footer.split_whitespace().collect();
        assert_eq!(
            words,
            ["space", action, "s", "skip", "q", "quit"],
            "{shown}"
        );
    }
    Ok(())
}

#[test]
fn elapsed_label_counts_completed_seconds_even_when_paused() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let mut timer = Timer::start(Settings::default(), base);
    let first = base + Duration::from_millis(1);
    let running = text(&draw((40, 10), &timer, first, TRUECOLOR_EMOJI)?);
    assert!(running.contains("00:00 of 25:00"), "{running}");
    let last = base + WORK_LENGTH - Duration::from_millis(1);
    assert_eq!(timer.apply(Event::Toggle, last), Transition::Paused);
    let paused = text(&draw(
        (40, 10),
        &timer,
        last + WORK_LENGTH,
        TRUECOLOR_EMOJI,
    )?);
    assert!(paused.contains("00:01"), "{paused}");
    assert!(paused.contains("24:59 of 25:00"), "{paused}");
    Ok(())
}

#[test]
fn paused_screen_dims_the_clock() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let mut timer = Timer::start(Settings::default(), base);
    assert_eq!(
        timer.apply(Event::Toggle, base + Duration::from_secs(90)),
        Transition::Paused
    );
    let buffer = draw(
        (80, 24),
        &timer,
        base + Duration::from_secs(90),
        TRUECOLOR_EMOJI,
    )?;
    let shown = text(&buffer);
    assert!(shown.contains("PAUSED"), "{shown}");
    let p = theme::palette(Phase::Work);
    let dimmed = theme::mix(p.light, p.dark, 30);
    let pixels = |color| {
        rows(&buffer)
            .take(18)
            .flat_map(drawn)
            .filter(|cell| (cell.fg == color || cell.bg == color) && is_block(cell))
            .count()
    };
    assert!(pixels(dimmed) > 40, "{shown}");
    assert_eq!(pixels(p.light), 0, "no digit keeps its full brightness");
    Ok(())
}

#[test]
fn landscape_labels_keep_contrast() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    for depth in [ColorDepth::TrueColor, ColorDepth::Ansi256] {
        for size in [(48, 16), (80, 24), (96, 30)] {
            for timer in scenes(base) {
                let appearance = Appearance {
                    depth,
                    glyphs: GlyphTier::Symbols,
                };
                let buffer = draw(size, &timer, base, appearance)?;
                for cell in drawn_cells(&buffer) {
                    if cell.symbol().chars().any(|c| c.is_ascii_alphanumeric()) {
                        let ratio = theme::tests::rendered_contrast(cell.fg, cell.bg);
                        assert!(
                            ratio >= 4.5,
                            "{size:?} {depth:?} {:?} {cell:?} {ratio}",
                            timer.phase()
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn pixel_clock_shows_the_same_time_at_both_scales() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let timer = Timer::start(Settings::default(), base);
    let reading = base + Duration::from_secs(438);
    let plain = Appearance {
        depth: ColorDepth::None,
        glyphs: GlyphTier::Ascii,
    };
    let expected = [
        "..#.. #####    ...#. .###.",
        ".##.. ....#    ..##. #...#",
        "..#.. ...#. #  .#.#. ....#",
        "..#.. ..#..    #..#. ...#.",
        "..#.. .#... #  ##### ..#..",
        "..#.. .#...    ...#. .#...",
        ".###. .#...    ...#. #####",
    ];
    for (size, scale) in [((48, 16), 1), ((80, 24), 2), ((96, 30), 2)] {
        let frame = draw(size, &timer, reading, plain)?;
        let left = (i32::from(size.0) - 26 * scale) / 2;
        let height = if size.1 == 16 {
            24
        } else {
            2 * i32::from(size.1 - 6)
        };
        let top = super::clock::top(height, scale);
        for (row, pattern) in (0..).zip(expected) {
            let y = u16::try_from(top + row * scale)?;
            for (col, sample) in (0..).zip(pattern.chars()) {
                let x = u16::try_from(left + col * scale + scale / 2)?;
                let cell = frame.cell((x, y / 2)).ok_or("clock fell outside frame")?;
                let lit =
                    cell.symbol() == "█" || cell.symbol() == if y % 2 == 0 { "▀" } else { "▄" };
                assert_eq!(lit, sample == '#', "{size:?} pixel {col},{row} in 17:42");
            }
        }
    }
    Ok(())
}

#[test]
fn label_styles_do_not_repaint_the_sky() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    for timer in scenes(base) {
        let p = theme::palette(timer.phase());
        let frame = draw((96, 30), &timer, base, TRUECOLOR_EMOJI)?;
        for pos in [(40, 1), (0, 3), (95, 3)] {
            let cell = frame.cell(pos).ok_or("missing sky")?;
            assert_ne!(cell.fg, p.light);
            assert_ne!(cell.fg, theme::ALERT);
        }
    }
    Ok(())
}

#[test]
fn horizon_progress_has_a_bright_tip_and_a_monochrome_track() -> Result<(), Box<dyn Error>> {
    let base = Instant::now();
    let timer = Timer::start(Settings::default(), base);
    let p = theme::palette(timer.phase());
    let half = base + WORK_LENGTH / 2;
    let colored = draw((80, 24), &timer, half, TRUECOLOR_EMOJI)?;
    let mono = draw(
        (80, 24),
        &timer,
        half,
        Appearance {
            depth: ColorDepth::None,
            glyphs: GlyphTier::Ascii,
        },
    )?;
    let bar = |x| colored.cell((x, 20)).map(|cell| cell.fg);
    assert_eq!(bar(4), Some(p.low));
    assert_eq!(bar(39), Some(p.accent));
    assert_eq!(bar(40), Some(p.light));
    assert_ne!(bar(41), bar(40));
    let track = rows(&mono).nth(20).ok_or("missing track")?;
    for symbol in ["▀", "─"] {
        assert_eq!(
            track.iter().filter(|cell| cell.symbol() == symbol).count(),
            36
        );
    }
    Ok(())
}
