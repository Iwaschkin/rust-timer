//! Small terminals keep the textual clock and a centred Ready notice.

use super::{bar, key_caps, mm_ss, phase_glyph, phase_label, popup, remaining_label};
use crate::glyphs::{Glyph, GlyphTier};
use crate::theme;
use crate::timer::{Phase, State, Timer};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};
use std::time::Instant;

/// More rounds than this are counted in words only.
const MOST_ROUND_GLYPHS: u8 = 8;

pub(super) fn render(
    frame: &mut Frame<'_>,
    timer: &Timer,
    now: Instant,
    glyphs: GlyphTier,
    keys: &[(&str, &str)],
) {
    let area = frame.area();
    let painted = Style::new().bg(theme::BACKGROUND).fg(theme::TEXT);
    frame.render_widget(Block::new().style(painted), area);
    let [header, panel, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);

    frame.render_widget(header_line(timer, glyphs), header);
    render_panel(frame, panel, timer, now, glyphs);
    frame.render_widget(key_caps(keys, footer.width), footer);
    if let State::Ready(reason) = timer.state() {
        theme::veil(frame.buffer_mut());
        popup::render(frame, timer, glyphs, reason, keys);
    }
}

fn header_line(timer: &Timer, glyphs: GlyphTier) -> Paragraph<'static> {
    let (round, rounds) = (timer.round(), timer.rounds());
    let mut spans = vec![
        Span::styled(
            format!(" {} pomodoro ", glyphs.glyph(Glyph::App)),
            Style::new().fg(theme::TEXT).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
    ];
    if rounds <= MOST_ROUND_GLYPHS {
        let done = if timer.phase() == Phase::Work {
            round.saturating_sub(1)
        } else {
            round
        };
        for position in 1..=rounds {
            let glyph = if position <= done {
                Glyph::RoundDone
            } else {
                Glyph::RoundToDo
            };
            spans.push(Span::raw(glyphs.glyph(glyph)));
        }
        spans.push(Span::raw(" "));
    }
    spans.push(Span::styled(
        format!("Round {round} of {rounds}"),
        Style::new().fg(theme::DIM),
    ));
    Paragraph::new(Line::from(spans))
}

fn render_panel(frame: &mut Frame<'_>, area: Rect, timer: &Timer, now: Instant, glyphs: GlyphTier) {
    let phase = timer.phase();
    let accent = theme::accent(phase);
    let state = timer.state();
    let title = Span::styled(
        format!(
            " {} {} ",
            glyphs.glyph(phase_glyph(phase)),
            phase_label(phase)
        ),
        Style::new().fg(accent).add_modifier(Modifier::BOLD),
    );
    let status = Span::styled(
        format!(
            " {} {} ",
            glyphs.glyph(state_glyph(state)),
            state_label(state)
        ),
        Style::new()
            .fg(state_color(state))
            .add_modifier(Modifier::BOLD),
    );
    let block = Block::bordered()
        .border_type(border_type(phase))
        .border_style(Style::new().fg(accent))
        .style(Style::new().bg(theme::SURFACE).fg(theme::TEXT))
        .title_top(Line::from(title).left_aligned())
        .title_top(Line::from(status).right_aligned())
        .padding(Padding::horizontal(2));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [_, hero, _, bar, label, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(inner);
    let clock_color = if state == State::Paused {
        theme::DIM
    } else {
        accent
    };
    let clock = Paragraph::new(remaining_label(timer.remaining(now)))
        .style(Style::new().fg(clock_color).add_modifier(Modifier::BOLD))
        .centered();
    frame.render_widget(clock, hero);
    bar::render(frame.buffer_mut(), bar, timer.progress(now), accent);
    frame.render_widget(bar_label(timer, now), label);
}

/// The line under the bar: elapsed time out of the phase length.
fn bar_label(timer: &Timer, now: Instant) -> Paragraph<'static> {
    let elapsed = mm_ss(timer.progress(now).elapsed().as_secs());
    let total = mm_ss(timer.length().as_secs());
    Paragraph::new(Line::from(vec![Span::styled(
        format!("{elapsed} of {total}"),
        Style::new().fg(theme::DIM),
    )]))
    .centered()
}

/// Each phase has its own border as well as its own colour, so colour is never the
/// only difference (P08).
pub(super) fn border_type(phase: Phase) -> BorderType {
    match phase {
        Phase::Work => BorderType::Thick,
        Phase::ShortBreak => BorderType::Rounded,
        Phase::LongBreak => BorderType::Double,
    }
}

fn state_label(state: State) -> &'static str {
    match state {
        State::Running => "Running",
        State::Paused => "Paused",
        State::Ready(_) => "Ready",
    }
}

fn state_glyph(state: State) -> Glyph {
    match state {
        State::Running => Glyph::Running,
        State::Paused => Glyph::Paused,
        State::Ready(_) => Glyph::Ready,
    }
}

fn state_color(state: State) -> Color {
    match state {
        State::Running => theme::SUCCESS,
        State::Paused => theme::DIM,
        State::Ready(_) => theme::ALERT,
    }
}
