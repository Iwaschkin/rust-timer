//! The run loop: read the time, end phases, run effects, draw, signal the window
//! title and taskbar, and act on keys until the user quits, all through a [`Host`].
//!
//! Each frame is drawn in three steps: the widgets, then the running effects, then
//! the fit to the terminal's colour tier.

use crate::motion::{self, Choreography, Cue, Motion};
use crate::options::Appearance;
use crate::settings::Settings;
use crate::terminal::{Command, Host, RunFailure, Session, Taskbar, TerminalError};
use crate::theme;
use crate::timer::{Event, State, Timer};
use crate::view;
use std::time::{Duration, Instant};

/// Progress is written again at least this often, because some terminals drop it
/// after about fifteen seconds without a report.
const PROGRESS_REFRESH: Duration = Duration::from_secs(10);

/// Runs the timer in the terminal until the user quits. `taskbar` says whether the
/// terminal shows OSC 9;4 progress.
///
/// # Errors
///
/// Fails when the terminal cannot be entered, used or restored.
pub(crate) fn run(
    settings: Settings,
    appearance: Appearance,
    motion: Motion,
    taskbar: bool,
) -> Result<(), RunFailure> {
    let mut session = Session::enter(taskbar, appearance.depth)?;
    let outcome = run_loop(&mut session, settings, appearance, motion);
    session.finish(outcome)
}

/// The loop itself, against `host`: the live session, or a scripted one in a test.
fn run_loop(
    host: &mut impl Host,
    settings: Settings,
    appearance: Appearance,
    motion: Motion,
) -> Result<(), TerminalError> {
    let started = host.now();
    let mut timer = Timer::start(settings, started);
    let mut choreography = Choreography::new(motion);
    choreography.cue(Cue::Start);
    let mut signals = Signals::default();
    let mut last_frame = started;
    let mut event = Event::Tick;
    loop {
        let now = host.now();
        let transition = timer.apply(event, now);
        if transition.ended() {
            host.ring_bell()?;
        }
        if let Some(cue) = motion::cue_for(transition) {
            choreography.cue(cue);
        }
        let elapsed = now.saturating_duration_since(last_frame);
        last_frame = now;
        host.draw(|frame| {
            view::render(frame, &timer, now, appearance, motion);
            choreography.render(elapsed, frame.buffer_mut());
            theme::quantize(frame.buffer_mut(), appearance.depth);
        })?;
        if let Some(title) = signals.title(view::window_title(&timer, now, appearance.glyphs)) {
            host.set_title(&title)?;
        }
        if let Some(progress) = signals.taskbar(taskbar(&timer, now), now) {
            host.set_taskbar(progress)?;
        }
        let interval = motion::wake_interval(
            choreography.running(),
            timer.state() == State::Running,
            timer.remaining(now),
        );
        // Drawing and signalling spend part of this frame's budget. Even when
        // overdue, poll once without blocking so queued keys still take effect.
        let wait = interval.saturating_sub(host.now().saturating_duration_since(now));
        event = match host.next_command(wait)? {
            None => Event::Tick,
            Some(Command::StartPause) => Event::Toggle,
            Some(Command::Skip) => Event::Skip,
            Some(Command::Quit) => return Ok(()),
        };
    }
}

/// What the taskbar shows for `timer` at `now` (I02).
fn taskbar(timer: &Timer, now: Instant) -> Taskbar {
    let percent = u8::try_from(timer.progress(now).scaled(100)).unwrap_or(100);
    match timer.state() {
        State::Running => Taskbar::Running(percent),
        State::Paused => Taskbar::Paused(percent),
        State::Ready(_) => Taskbar::Waiting,
    }
}

/// What was last written outside the window, so each is written only when it
/// changes, and progress also when it has not been written for a while.
#[derive(Debug, Default)]
struct Signals {
    title: String,
    taskbar: Option<(Taskbar, Instant)>,
}

impl Signals {
    /// `title`, if it differs from the last one written.
    fn title(&mut self, title: String) -> Option<String> {
        if title == self.title {
            return None;
        }
        self.title.clone_from(&title);
        Some(title)
    }

    /// `taskbar`, if it differs from the last one written or that was written at
    /// least [`PROGRESS_REFRESH`] before `now`.
    fn taskbar(&mut self, taskbar: Taskbar, now: Instant) -> Option<Taskbar> {
        let due = match self.taskbar {
            Some((last, written)) => {
                last != taskbar || now.saturating_duration_since(written) >= PROGRESS_REFRESH
            }
            None => true,
        };
        if due {
            self.taskbar = Some((taskbar, now));
            Some(taskbar)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests;
