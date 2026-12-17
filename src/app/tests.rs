use super::{PROGRESS_REFRESH, Signals, run_loop, taskbar};
use crate::glyphs::GlyphTier;
use crate::motion::Motion;
use crate::options::Appearance;
use crate::settings::Settings;
use crate::terminal::{Command, Host, Step, Taskbar, TerminalError, progress_sequence};
use crate::theme::ColorDepth;
use crate::timer::{Event, Timer, Transition};
use crate::view::window_title;
use ratatui::backend::TestBackend;
use ratatui::{Frame, Terminal};
use std::collections::VecDeque;
use std::error::Error;
use std::time::{Duration, Instant};

const WORK: Duration = Duration::from_secs(25 * 60);

/// The live session with time and keys scripted. Time passes during the optional
/// slow first draw and while waiting for input. An empty script quits.
struct Scripted {
    start: Instant,
    now: Instant,
    first_draw: Duration,
    bell_failure: Option<std::io::Error>,
    keys: VecDeque<(Duration, Command)>,
    terminal: Terminal<TestBackend>,
    bells: Vec<Duration>,
    titles: Vec<String>,
    taskbars: Vec<Taskbar>,
}

impl Scripted {
    fn new(keys: &[(Duration, Command)]) -> Result<Self, Box<dyn Error>> {
        let start = Instant::now();
        Ok(Self {
            start,
            now: start,
            first_draw: Duration::ZERO,
            bell_failure: None,
            keys: keys.iter().copied().collect(),
            terminal: Terminal::new(TestBackend::new(20, 6))?,
            bells: Vec::new(),
            titles: Vec::new(),
            taskbars: Vec::new(),
        })
    }

    fn since_start(&self) -> Duration {
        self.now.saturating_duration_since(self.start)
    }
}

impl Host for Scripted {
    fn now(&self) -> Instant {
        self.now
    }

    fn next_command(&mut self, timeout: Duration) -> Result<Option<Command>, TerminalError> {
        let Some(&(at, command)) = self.keys.front() else {
            return Ok(Some(Command::Quit));
        };
        let pressed = self.start + at;
        if pressed <= self.now + timeout {
            self.now = self.now.max(pressed);
            self.keys.pop_front();
            Ok(Some(command))
        } else {
            self.now += timeout;
            Ok(None)
        }
    }

    fn draw(&mut self, render: impl FnOnce(&mut Frame<'_>)) -> Result<(), TerminalError> {
        self.now += std::mem::take(&mut self.first_draw);
        match self.terminal.draw(render) {
            Ok(_frame) => Ok(()),
            Err(never) => match never {},
        }
    }

    fn ring_bell(&mut self) -> Result<(), TerminalError> {
        self.bells.push(self.since_start());
        if let Some(source) = self.bell_failure.take() {
            return Err(TerminalError::Failed {
                step: Step::Bell,
                source,
            });
        }
        Ok(())
    }

    fn set_title(&mut self, title: &str) -> Result<(), TerminalError> {
        self.titles.push(title.to_owned());
        Ok(())
    }

    fn set_taskbar(&mut self, taskbar: Taskbar) -> Result<(), TerminalError> {
        self.taskbars.push(taskbar);
        Ok(())
    }
}

const APPEARANCE: Appearance = Appearance {
    depth: ColorDepth::TrueColor,
    glyphs: GlyphTier::Emoji,
};

#[test]
fn slow_draw_does_not_delay_a_due_bell_until_after_quit() -> Result<(), Box<dyn Error>> {
    let mut host = Scripted::new(&[(WORK + Duration::from_millis(100), Command::Quit)])?;
    host.first_draw = WORK;
    run_loop(&mut host, Settings::default(), APPEARANCE, Motion::Off)?;
    assert_eq!(host.bells, [WORK]);
    assert_eq!(
        host.titles.last().map(String::as_str),
        Some("🔔 Short break ready — pomodoro")
    );
    Ok(())
}

#[test]
fn rapid_keys_keep_popup_and_signals_in_step() -> Result<(), Box<dyn Error>> {
    let at = Duration::from_millis(100);
    let mut host = Scripted::new(&[
        (at, Command::StartPause),
        (at, Command::Skip),
        (at, Command::StartPause),
        (at, Command::Skip),
        (at, Command::Skip),
        (at, Command::Quit),
    ])?;
    host.terminal = Terminal::new(TestBackend::new(36, 10))?;
    run_loop(&mut host, Settings::default(), APPEARANCE, Motion::Off)?;
    assert!(host.bells.is_empty());
    assert_eq!(
        host.titles,
        [
            "🍅 25:00 Work — pomodoro",
            "💤 25:00 Work paused — pomodoro",
            "🔔 Short break ready — pomodoro",
            "☕ 05:00 Short break — pomodoro",
            "🔔 Work ready — pomodoro",
            "🔔 Short break ready — pomodoro",
        ]
    );
    assert_eq!(
        host.taskbars,
        [
            Taskbar::Running(0),
            Taskbar::Paused(0),
            Taskbar::Waiting,
            Taskbar::Running(0),
            Taskbar::Waiting,
        ]
    );
    let screen = host.terminal.backend().to_string();
    for label in [
        "Phase skipped",
        "Short break is ready",
        "round 2 of 4",
        "space start s skip q quit",
    ] {
        assert!(screen.contains(label), "{label} in {screen}");
    }
    Ok(())
}

#[test]
fn deadline_keys_publish_only_the_resulting_phase() -> Result<(), Box<dyn Error>> {
    for (command, title, progress) in [
        (
            Command::StartPause,
            "☕ 05:00 Short break — pomodoro",
            Taskbar::Running(0),
        ),
        (Command::Skip, "🔔 Work ready — pomodoro", Taskbar::Waiting),
    ] {
        let mut host = Scripted::new(&[(WORK, command), (WORK, Command::Quit)])?;
        host.first_draw = WORK;
        run_loop(&mut host, Settings::default(), APPEARANCE, Motion::Off)?;
        assert_eq!(host.bells, [WORK]);
        assert_eq!(host.titles, ["🍅 25:00 Work — pomodoro", title]);
        assert_eq!(host.taskbars, [Taskbar::Running(0), progress]);
    }
    let mut host = Scripted::new(&[(WORK, Command::Quit)])?;
    host.first_draw = WORK;
    run_loop(&mut host, Settings::default(), APPEARANCE, Motion::Off)?;
    assert!(host.bells.is_empty(), "quit cancels without another tick");
    assert_eq!(host.titles.len(), 1);
    Ok(())
}

#[test]
fn failed_bell_stops_before_another_frame_or_input() -> Result<(), Box<dyn Error>> {
    let mut host = Scripted::new(&[(WORK, Command::StartPause), (WORK, Command::Skip)])?;
    host.first_draw = WORK;
    host.bell_failure = Some(std::io::Error::other("bell disconnected"));
    let result = run_loop(&mut host, Settings::default(), APPEARANCE, Motion::Off);
    let Err(error) = result else {
        return Err("the run should fail at the bell".into());
    };
    assert_eq!(
        crate::report(&error),
        "could not ring the bell: bell disconnected"
    );
    assert_eq!(host.bells, [WORK]);
    assert_eq!(host.titles.len(), 1);
    assert_eq!(host.keys.len(), 1);
    Ok(())
}

/// A pause longer than the phase, driven through the whole loop: a one-minute work
/// phase runs 20 s, is paused for 90, then runs the 40 it has left and ends with
/// one bell, after which the short break waits (M09). The loop draws at least four
/// frames a second, so the phase is short to keep the test quick.
#[test]
fn loop_rings_one_bell_at_phase_end() -> Result<(), Box<dyn Error>> {
    let seconds = Duration::from_secs;
    let mut host = Scripted::new(&[
        (seconds(20), Command::StartPause),
        (seconds(110), Command::StartPause),
        (seconds(180), Command::Quit),
    ])?;
    let settings = Settings {
        work: "1".parse()?,
        ..Settings::default()
    };
    run_loop(&mut host, settings, APPEARANCE, Motion::Off)?;
    assert_eq!(
        host.bells,
        [seconds(150)],
        "one bell, as the work phase ends"
    );
    assert_eq!(
        host.since_start(),
        seconds(180),
        "the script ran to its end"
    );
    let paused = "💤 00:40 Work paused — pomodoro";
    assert!(host.titles.iter().any(|title| title == paused), "{paused}");
    assert_eq!(
        host.titles.last().map(String::as_str),
        Some("🔔 Short break ready — pomodoro")
    );
    let states: Vec<&str> = host
        .taskbars
        .iter()
        .map(|taskbar| match taskbar {
            Taskbar::Running(_) => "running",
            Taskbar::Paused(_) => "paused",
            Taskbar::Waiting => "waiting",
            Taskbar::Clear => "clear",
        })
        .collect();
    let mut changes = states.clone();
    changes.dedup();
    assert_eq!(changes, ["running", "paused", "running", "waiting"]);
    Ok(())
}

#[test]
fn title_follows_timer() {
    let base = Instant::now();
    let mut timer = Timer::start(Settings::default(), base);
    let later = base + Duration::from_secs(7 * 60 + 18);
    assert_eq!(
        window_title(&timer, later, GlyphTier::Emoji),
        "🍅 17:42 Work — pomodoro"
    );
    assert_eq!(timer.apply(Event::Toggle, later), Transition::Paused);
    assert_eq!(
        window_title(&timer, later, GlyphTier::Emoji),
        "💤 17:42 Work paused — pomodoro"
    );
    assert_eq!(timer.apply(Event::Skip, later), Transition::Skipped);
    assert_eq!(
        window_title(&timer, later, GlyphTier::Emoji),
        "🔔 Short break ready — pomodoro"
    );
    assert_eq!(
        window_title(&timer, later, GlyphTier::Ascii),
        "! Short break ready — pomodoro"
    );
    let mut signals = Signals::default();
    let first = signals.title("a".to_owned());
    assert_eq!(first.as_deref(), Some("a"), "the first title is written");
    assert_eq!(
        signals.title("a".to_owned()),
        None,
        "an unchanged title is not"
    );
    assert_eq!(signals.title("b".to_owned()).as_deref(), Some("b"));
}

#[test]
fn progress_follows_state() {
    let base = Instant::now();
    let mut timer = Timer::start(Settings::default(), base);
    let quarter = base + WORK / 4;
    assert_eq!(taskbar(&timer, quarter), Taskbar::Running(25));
    assert_eq!(timer.apply(Event::Toggle, quarter), Transition::Paused);
    assert_eq!(taskbar(&timer, quarter), Taskbar::Paused(25));
    assert_eq!(timer.apply(Event::Skip, quarter), Transition::Skipped);
    assert_eq!(taskbar(&timer, quarter), Taskbar::Waiting);
    let sequences = [
        (Taskbar::Running(25), "\x1b]9;4;1;25\x07"),
        (Taskbar::Paused(25), "\x1b]9;4;4;25\x07"),
        (Taskbar::Waiting, "\x1b]9;4;3;0\x07"),
        (Taskbar::Clear, "\x1b]9;4;0;0\x07"),
    ];
    for (state, expected) in sequences {
        assert_eq!(progress_sequence(state), expected, "{state:?}");
    }
    let mut signals = Signals::default();
    assert_eq!(
        signals.taskbar(Taskbar::Running(25), base),
        Some(Taskbar::Running(25))
    );
    assert_eq!(
        signals.taskbar(Taskbar::Running(25), base + Duration::from_secs(9)),
        None
    );
    assert_eq!(
        signals.taskbar(Taskbar::Running(25), base + PROGRESS_REFRESH),
        Some(Taskbar::Running(25)),
        "an unchanged state is written again after the refresh interval"
    );
    assert_eq!(
        signals.taskbar(Taskbar::Running(26), base + PROGRESS_REFRESH),
        Some(Taskbar::Running(26)),
        "a change is written at once"
    );
}
