//! Afterglow. A landscape and pixel clock share the top of the frame.
//! The status, progress and keys are terminal text, independent of the artwork.

mod bar;
mod clock;
mod compact;
mod landscape;
mod popup;
mod ribbon;

use crate::glyphs::{Glyph, GlyphTier};
use crate::motion::Motion;
use crate::options::Appearance;
use crate::terminal;
use crate::theme::{self, Palette};
use crate::timer::{Phase, Progress, ReadyReason, State, Timer};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use std::time::{Duration, Instant};

/// Draw a single reading. Below the minimum landscape size use a text clock.
pub(crate) fn render(
    frame: &mut Frame<'_>,
    timer: &Timer,
    now: Instant,
    appearance: Appearance,
    motion: Motion,
) {
    let area = frame.area();
    let compact = area.width < 48 || area.height < 16;
    let keys = terminal::keys(match timer.state() {
        State::Running => "pause",
        State::Paused => "resume",
        State::Ready(_) if compact => "start",
        State::Ready(_) => "Start",
    });

    if compact {
        compact::render(frame, timer, now, appearance.glyphs, &keys);
        return;
    }
    let colors = theme::palette(timer.phase());
    frame.render_widget(
        Block::new().style(Style::new().bg(colors.night).fg(colors.light)),
        area,
    );
    let large = area.width >= 80 && area.height >= 24;
    let footer_height = match area.height {
        32.. if large => 8,
        18.. => 6,
        _ => 4,
    };
    let sky = Rect {
        height: area.height - footer_height,
        ..area
    };
    let progress = timer.progress(now);
    let time = remaining_label(timer.remaining(now));
    landscape::render(
        frame.buffer_mut(),
        sky,
        landscape::Scene {
            phase: timer.phase(),
            paused: timer.state() == State::Paused,
            time: &time,
            progress,
            colors,
            motion,
            depth: appearance.depth,
            large,
        },
    );

    // Apply colour to spans only. Styling a whole line would tint the sky
    // pixels on either side of the text and override adjacent labels.
    let header = row(area, 1, 3);
    frame.render_widget(
        Line::from(Span::styled("P O M O D O R O", bold(colors.light))),
        header,
    );
    let round = format!("ROUND  {:02} / {:02}", timer.round(), timer.rounds());
    frame.render_widget(
        Line::from(Span::styled(round, bold(colors.light))).right_aligned(),
        header,
    );
    let state = caption(timer, appearance.glyphs, colors);
    frame.render_widget(state.centered(), row(area, 3, 0));

    let margin = if large { 4 } else { 2 };
    let footer = Rect::new(
        area.x + margin,
        sky.bottom(),
        area.width - 2 * margin,
        footer_height,
    );
    match timer.state() {
        State::Ready(_) => ready_footer(frame, footer, timer.phase(), colors, appearance, keys),
        State::Running | State::Paused => render_footer(
            frame,
            footer,
            timer,
            progress,
            colors,
            appearance.depth,
            &keys,
        ),
    }
}

/// A waiting phase has no elapsed time. Give its start action the centre
/// of the footer, with a second line for the two alternative actions.
fn ready_footer(
    frame: &mut Frame<'_>,
    area: Rect,
    phase: Phase,
    colors: Palette,
    appearance: Appearance,
    keys: [(&str, &str); 3],
) {
    let [(space, start), (skip, skip_action), (quit, quit_action)] = keys;
    let cap = if appearance.depth == theme::ColorDepth::None {
        bold(colors.light).add_modifier(Modifier::REVERSED)
    } else {
        bold(colors.night).bg(colors.accent)
    };
    let key = |name: &str, style| Span::styled(format!(" {} ", name.to_ascii_uppercase()), style);
    let label = phase_label(phase).to_ascii_lowercase();
    let prompt = Line::from(vec![
        key(space, cap),
        Span::styled(format!("  {start} {label}"), bold(colors.light)),
    ]);
    let y = area.height / 2 - 2;
    let primary = row(area, y, 0);
    let width = u16::try_from(prompt.width()).unwrap_or(area.width);
    let flank = area.width.saturating_sub(width) / 2;
    let (rule, tip) = match appearance.glyphs {
        GlyphTier::Ascii => ("-", "*"),
        GlyphTier::Emoji | GlyphTier::Symbols => ("─", "◆"),
    };
    let length = flank.saturating_sub(3);
    for i in 0..length {
        let weight = u8::try_from(220 * u32::from(i) / u32::from(length)).unwrap_or(220);
        let (symbol, color) = if i + 1 == length {
            (tip, colors.accent)
        } else {
            (rule, theme::mix(colors.night, colors.mid, weight))
        };
        for x in [primary.left() + i, primary.right() - 1 - i] {
            frame
                .buffer_mut()
                .set_string(x, primary.top(), symbol, Style::new().fg(color));
        }
    }
    frame.render_widget(prompt.centered(), primary);
    let secondary = bold(colors.light).bg(colors.mid);
    let hints = Line::from(vec![
        key(skip, secondary),
        Span::styled(format!(" {skip_action}    "), bold(theme::DIM)),
        key(quit, secondary),
        Span::styled(format!(" {quit_action}"), bold(theme::DIM)),
    ]);
    frame.render_widget(hints.centered(), row(area, y + 2, 0));
}

fn render_footer(
    frame: &mut Frame<'_>,
    area: Rect,
    timer: &Timer,
    progress: Progress,
    colors: Palette,
    depth: theme::ColorDepth,
    keys: &[(&str, &str)],
) {
    let details = area.height >= 6;
    let info = row(area, 0, 0);
    let bar = row(area, if details { 2 } else { 0 }, 0);
    let bottom = row(area, area.height - 2, 0);
    let percent = Line::from(Span::styled(
        format!("{}%", progress.scaled(100)),
        bold(colors.accent),
    ));
    if details {
        let elapsed = format!("{} elapsed", mm_ss(progress.elapsed().as_secs()));
        let total = format!("{} total", mm_ss(timer.length().as_secs()));
        frame.render_widget(Line::from(Span::styled(elapsed, bold(colors.light))), info);
        frame.render_widget(percent.centered(), info);
        frame.render_widget(
            Line::from(Span::styled(total, bold(colors.light))).right_aligned(),
            info,
        );
    } else {
        frame.render_widget(percent.right_aligned(), bottom);
    }
    bar::horizon(frame.buffer_mut(), bar, progress, colors, depth);
    frame.render_widget(controls(keys, colors), bottom);
    if bottom.width >= 66 && details {
        let next = timer.next_phase();
        let hint = format!(
            "Next   {}  {}",
            phase_label(next.phase),
            mm_ss(next.length.as_secs())
        );
        frame.render_widget(
            Line::from(Span::styled(hint, bold(colors.light))).right_aligned(),
            bottom,
        );
    }
    if area.height == 8 {
        ribbon::render(
            frame.buffer_mut(),
            row(area, 4, 0),
            timer.segments(),
            timer.position(),
            progress,
        );
    }
}

fn row(area: Rect, y: u16, inset: u16) -> Rect {
    Rect::new(area.x + inset, area.y + y, area.width - inset * 2, 1)
}

fn bold(color: Color) -> Style {
    Style::new().fg(color).add_modifier(Modifier::BOLD)
}

fn caption(timer: &Timer, glyphs: GlyphTier, colors: Palette) -> Line<'static> {
    let phase = phase_label(timer.phase()).to_ascii_uppercase();
    let icon = glyphs.glyph(phase_glyph(timer.phase()));
    let (text, color) = match timer.state() {
        State::Running => (format!("{icon}  {phase}   /   RUNNING"), colors.light),
        State::Paused => (format!("{icon}  {phase}   /   PAUSED"), colors.light),
        State::Ready(reason) => {
            let why = match reason {
                ReadyReason::Elapsed => "TIME'S UP",
                ReadyReason::Skipped => "PHASE SKIPPED",
            };
            (format!("{icon}  {why}   /   {phase} READY"), theme::ALERT)
        }
    };
    Line::from(Span::styled(text, bold(color)))
}

fn controls(keys: &[(&str, &str)], colors: Palette) -> Line<'static> {
    let cap = bold(colors.light).bg(theme::mix(colors.night, colors.mid, 140));
    let mut spans = Vec::new();
    for (key, action) in keys {
        spans.push(Span::styled(format!(" {} ", key.to_ascii_uppercase()), cap));
        spans.push(Span::styled(format!(" {action}   "), bold(colors.light)));
    }
    Line::from(spans)
}

/// The window and tab title for `timer` at `now` (I01): the phase glyph, the time
/// left and the phase while it counts; the bell and the phase while it waits.
pub(crate) fn window_title(timer: &Timer, now: Instant, glyphs: GlyphTier) -> String {
    let phase = timer.phase();
    let label = phase_label(phase);
    let left = remaining_label(timer.remaining(now));
    match timer.state() {
        State::Running => format!(
            "{} {left} {label} — pomodoro",
            glyphs.glyph(phase_glyph(phase))
        ),
        State::Paused => format!(
            "{} {left} {label} paused — pomodoro",
            glyphs.glyph(Glyph::Paused)
        ),
        State::Ready(_) => format!("{} {label} ready — pomodoro", glyphs.glyph(Glyph::Ready)),
    }
}

fn key_caps(keys: &[(&str, &str)], width: u16) -> Paragraph<'static> {
    // Below the padded width of the longest hint (resume), keep all the words.
    let pad = if width >= 36 { " " } else { "" };
    let mut spans = Vec::new();
    for (key, action) in keys {
        spans.push(Span::styled(
            format!("{pad}{key}{pad}"),
            Style::new()
                .bg(theme::TRACK)
                .fg(theme::TEXT)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            format!(" {action} {pad}"),
            Style::new().fg(theme::DIM),
        ));
    }
    Paragraph::new(Line::from(spans)).centered()
}

fn phase_label(phase: Phase) -> &'static str {
    match phase {
        Phase::Work => "Work",
        Phase::ShortBreak => "Short break",
        Phase::LongBreak => "Long break",
    }
}

fn phase_glyph(phase: Phase) -> Glyph {
    match phase {
        Phase::Work => Glyph::Work,
        Phase::ShortBreak => Glyph::ShortBreak,
        Phase::LongBreak => Glyph::LongBreak,
    }
}

/// `remaining` as `MM:SS`, rounded up to the next whole second.
fn remaining_label(remaining: Duration) -> String {
    let whole = remaining.as_secs();
    let seconds = if remaining.subsec_nanos() > 0 {
        whole.saturating_add(1)
    } else {
        whole
    };
    mm_ss(seconds)
}

fn mm_ss(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests;
