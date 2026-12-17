use super::{Command, Step, TerminalError, command, finish_session};
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::io;

#[test]
fn backend_emits_the_selected_colours_even_if_disabled_at_entry() {
    use super::{ColorDepth, configure_color};
    use ratatui::crossterm::style::{Color, Colored, force_color_output};

    let original = Colored::ansi_color_disabled_memoized();
    let foreground = Colored::ForegroundColor(Color::AnsiValue(42));
    force_color_output(false);
    configure_color(ColorDepth::Ansi256);
    let enabled = foreground.to_string();
    configure_color(ColorDepth::None);
    let disabled = foreground.to_string();
    force_color_output(!original);

    assert_eq!(enabled, "38;5;42");
    assert!(disabled.is_empty());
}

fn press(code: KeyCode, modifiers: KeyModifiers) -> Event {
    Event::Key(KeyEvent::new(code, modifiers))
}

fn with_kind(code: KeyCode, kind: KeyEventKind) -> Event {
    Event::Key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind))
}

#[test]
fn keys_map_to_commands() {
    let cases = [
        (
            press(KeyCode::Char(' '), KeyModifiers::NONE),
            Command::StartPause,
        ),
        (press(KeyCode::Char('s'), KeyModifiers::NONE), Command::Skip),
        (
            press(KeyCode::Char('S'), KeyModifiers::SHIFT),
            Command::Skip,
        ),
        (press(KeyCode::Char('q'), KeyModifiers::NONE), Command::Quit),
        (
            press(KeyCode::Char('Q'), KeyModifiers::SHIFT),
            Command::Quit,
        ),
        (press(KeyCode::Esc, KeyModifiers::NONE), Command::Quit),
        (
            press(KeyCode::Char('c'), KeyModifiers::CONTROL),
            Command::Quit,
        ),
    ];
    for (event, expected) in cases {
        assert_eq!(command(&event), Some(expected), "{event:?}");
    }
}

#[test]
fn ignores_key_release_and_repeat() {
    for kind in [KeyEventKind::Release, KeyEventKind::Repeat] {
        for code in [
            KeyCode::Char(' '),
            KeyCode::Char('s'),
            KeyCode::Char('S'),
            KeyCode::Char('q'),
            KeyCode::Char('Q'),
            KeyCode::Esc,
        ] {
            let event = with_kind(code, kind);
            assert_eq!(command(&event), None, "{event:?}");
        }
    }
}

#[test]
fn unbound_input_is_ignored() {
    let mouse = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 3,
        row: 2,
        modifiers: KeyModifiers::NONE,
    };
    let events = [
        press(KeyCode::Char('c'), KeyModifiers::NONE),
        press(KeyCode::Char('s'), KeyModifiers::CONTROL),
        press(KeyCode::Char('q'), KeyModifiers::ALT),
        press(KeyCode::Char('x'), KeyModifiers::NONE),
        press(KeyCode::Enter, KeyModifiers::NONE),
        Event::Mouse(mouse),
        Event::FocusGained,
        Event::FocusLost,
        Event::Paste(String::from("q")),
        Event::Resize(80, 24),
    ];
    for event in events {
        assert_eq!(command(&event), None, "{event:?}");
    }
}

fn failed(step: Step) -> TerminalError {
    TerminalError::Failed {
        step,
        source: io::Error::other("broken pipe"),
    }
}

#[test]
fn restore_failure_follows_run_failure() {
    let gone = || Err(io::Error::other("tty gone"));
    assert!(finish_session(Ok(()), Ok(()), || Ok(())).is_ok());
    for (run, said, restored, expected) in [
        (
            Err(failed(Step::Draw)),
            Ok(()),
            Ok(()),
            vec!["could not draw the screen"],
        ),
        (
            Ok(()),
            gone(),
            Ok(()),
            vec!["could not clear the window title or taskbar"],
        ),
        (
            Ok(()),
            Ok(()),
            gone(),
            vec!["could not restore the terminal"],
        ),
        (
            Err(failed(Step::ReadInput)),
            Ok(()),
            gone(),
            vec!["could not read input", "could not restore the terminal"],
        ),
    ] {
        let Err(failure) = finish_session(run, said, || restored) else {
            panic!("expected failures: {expected:?}");
        };
        let steps: Vec<_> = failure.errors().map(ToString::to_string).collect();
        assert_eq!(steps, expected);
    }
}

#[test]
fn failed_farewell_still_restores_and_preserves_each_cause() {
    let mut attempted = false;
    let result = finish_session(
        Err(failed(Step::ReadInput)),
        Err(io::Error::other("title write failed")),
        || {
            attempted = true;
            Err(io::Error::other("raw mode stuck"))
        },
    );
    assert!(attempted);
    let Err(failure) = result else {
        panic!("all three failures must be reported");
    };
    let messages: Vec<_> = failure.errors().map(|e| crate::report(e)).collect();
    assert_eq!(
        messages,
        [
            "could not read input: broken pipe",
            "could not clear the window title or taskbar: title write failed",
            "could not restore the terminal: raw mode stuck",
        ]
    );
}

#[test]
fn finish_clears_progress_and_title() {
    assert_eq!(
        super::farewell(true),
        "\x1b]9;4;0;0\x07\x1b]0;pomodoro\x07\x1b[23;0t",
        "progress cleared, a neutral title, then the saved title restored"
    );
    assert_eq!(
        super::farewell(false),
        "\x1b]0;pomodoro\x07\x1b[23;0t",
        "no progress sequence where none was shown"
    );
    assert_eq!(super::title_sequence("🍅 25:00"), "\x1b]0;🍅 25:00\x07");
}
