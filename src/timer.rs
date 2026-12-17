//! The pomodoro cycle: which phase is on, whether it is running, and the time left.
//!
//! The clock comes from the caller. Only [`Timer::apply`] changes a running timer.
//! One reading can both end a phase and apply a key to its successor.

use crate::settings::Settings;
use std::iter;
use std::time::{Duration, Instant};

/// A phase of the cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    /// Focused work.
    Work,
    /// The break after a work phase that is not the last of its cycle.
    ShortBreak,
    /// The break after the last work phase of a cycle.
    LongBreak,
}

/// Whether the current phase is counting down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// Counting down.
    Running,
    /// Stopped part-way; space resumes it.
    Paused,
    /// Loaded at full length; space starts it.
    Ready(ReadyReason),
}

/// Why the current phase is waiting. Starting it discards the reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReadyReason {
    /// The preceding phase ran out of time.
    Elapsed,
    /// The user skipped the preceding phase.
    Skipped,
}

/// One wake of the timer. Quitting belongs to the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    /// Observe the clock without acting on the phase.
    Tick,
    /// Space starts, pauses or resumes.
    Toggle,
    /// Leave the current phase without ringing for it.
    Skip,
}

/// What happened at a single reading, including a deadline crossed while waiting
/// for a key. Only the final state should be presented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "a phase end rings the bell even if a key acted on the next phase"]
pub(crate) enum Transition {
    Unchanged,
    Paused,
    Resumed,
    Started,
    Skipped,
    Elapsed,
    ElapsedThenStarted,
    ElapsedThenSkipped,
}

impl Transition {
    /// Whether one running phase reached its deadline.
    pub(crate) fn ended(self) -> bool {
        match self {
            Self::Elapsed | Self::ElapsedThenStarted | Self::ElapsedThenSkipped => true,
            Self::Unchanged | Self::Paused | Self::Resumed | Self::Started | Self::Skipped => false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Clock {
    Running { since: Instant, banked: Duration },
    Paused { banked: Duration },
    Ready(ReadyReason),
}

/// The cycle and the phase in progress.
#[derive(Debug)]
pub(crate) struct Timer {
    settings: Settings,
    phase: Phase,
    round: u8,
    clock: Clock,
}

impl Timer {
    /// Starts the first work phase at `now`.
    pub(crate) fn start(settings: Settings, now: Instant) -> Self {
        Self {
            settings,
            phase: Phase::Work,
            round: 1,
            clock: Clock::Running {
                since: now,
                banked: Duration::ZERO,
            },
        }
    }

    /// The current phase.
    pub(crate) fn phase(&self) -> Phase {
        self.phase
    }

    /// Whether the current phase is running, paused or ready.
    pub(crate) fn state(&self) -> State {
        match self.clock {
            Clock::Running { .. } => State::Running,
            Clock::Paused { .. } => State::Paused,
            Clock::Ready(reason) => State::Ready(reason),
        }
    }

    /// The work phase's position in its cycle, from 1; a break shows the round it
    /// follows.
    pub(crate) fn round(&self) -> u8 {
        self.round
    }

    /// Work phases per cycle.
    pub(crate) fn rounds(&self) -> u8 {
        self.settings.every.get()
    }

    fn length_of(&self, phase: Phase) -> Duration {
        match phase {
            Phase::Work => self.settings.work.duration(),
            Phase::ShortBreak => self.settings.short_break.duration(),
            Phase::LongBreak => self.settings.long_break.duration(),
        }
    }

    /// Time spent in the phase at `now`, from zero to the phase length.
    fn elapsed(&self, now: Instant) -> Duration {
        let elapsed = match self.clock {
            Clock::Running { since, banked } => {
                banked.saturating_add(now.saturating_duration_since(since))
            }
            Clock::Paused { banked } => banked,
            Clock::Ready(_) => Duration::ZERO,
        };
        elapsed.min(self.length())
    }

    /// Time left in the phase at `now`.
    pub(crate) fn remaining(&self, now: Instant) -> Duration {
        self.length().saturating_sub(self.elapsed(now))
    }

    /// How much of the phase has passed at `now`.
    pub(crate) fn progress(&self, now: Instant) -> Progress {
        Progress::new(self.elapsed(now), self.length())
    }

    /// Observe at most one deadline, then act on the phase now loaded. Time
    /// beyond a deadline never carries into the next phase.
    pub(crate) fn apply(&mut self, event: Event, now: Instant) -> Transition {
        let elapsed = self.elapsed(now);
        let ended = matches!(self.clock, Clock::Running { .. }) && elapsed == self.length();
        if ended {
            self.advance(ReadyReason::Elapsed);
        }
        match event {
            Event::Tick if ended => Transition::Elapsed,
            Event::Tick => Transition::Unchanged,
            Event::Skip => {
                self.advance(ReadyReason::Skipped);
                if ended {
                    Transition::ElapsedThenSkipped
                } else {
                    Transition::Skipped
                }
            }
            Event::Toggle => match self.clock {
                Clock::Running { .. } => {
                    self.clock = Clock::Paused { banked: elapsed };
                    Transition::Paused
                }
                Clock::Paused { banked } => {
                    self.clock = Clock::Running { since: now, banked };
                    Transition::Resumed
                }
                Clock::Ready(_) => {
                    self.clock = Clock::Running {
                        since: now,
                        banked: Duration::ZERO,
                    };
                    if ended {
                        Transition::ElapsedThenStarted
                    } else {
                        Transition::Started
                    }
                }
            },
        }
    }

    /// Loads the phase that follows the current one, ready at full length.
    fn advance(&mut self, reason: ReadyReason) {
        (self.phase, self.round) = following(self.phase, self.round, self.rounds());
        self.clock = Clock::Ready(reason);
    }

    /// The phase that will be loaded on the next advance, including cycle wrap.
    pub(crate) fn next_phase(&self) -> Segment {
        let (phase, _) = following(self.phase, self.round, self.rounds());
        Segment {
            phase,
            length: self.length_of(phase),
        }
    }

    /// Every phase of the cycle, in order, with its length, computed as it is read.
    pub(crate) fn segments(&self) -> impl Iterator<Item = Segment> + Clone {
        let rounds = self.rounds();
        iter::successors(Some((Phase::Work, 1)), move |&(phase, round)| {
            (phase != Phase::LongBreak).then(|| following(phase, round, rounds))
        })
        .map(|(phase, _)| Segment {
            phase,
            length: self.length_of(phase),
        })
    }

    /// Where the current phase sits in [`Timer::segments`].
    pub(crate) fn position(&self) -> usize {
        let before = usize::from(self.round.saturating_sub(1)) * 2;
        match self.phase {
            Phase::Work => before,
            Phase::ShortBreak | Phase::LongBreak => before + 1,
        }
    }

    /// The length of the current phase.
    pub(crate) fn length(&self) -> Duration {
        self.length_of(self.phase)
    }
}

/// The phase, and its round, that follows `phase` in round `round` of a cycle of
/// `rounds` work phases. The one statement of the cycle rule.
fn following(phase: Phase, round: u8, rounds: u8) -> (Phase, u8) {
    match phase {
        Phase::Work if round >= rounds => (Phase::LongBreak, round),
        Phase::Work => (Phase::ShortBreak, round),
        Phase::ShortBreak => (Phase::Work, round.saturating_add(1)),
        Phase::LongBreak => (Phase::Work, 1),
    }
}

/// One phase of the cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Segment {
    /// Which phase.
    pub(crate) phase: Phase,
    /// How long it lasts.
    pub(crate) length: Duration,
}

/// How much of a phase has passed: elapsed time out of the phase length, never
/// more than the length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Progress {
    elapsed: Duration,
    length: Duration,
}

impl Progress {
    /// `length` is never zero: a phase lasts at least a minute.
    fn new(elapsed: Duration, length: Duration) -> Self {
        Self {
            elapsed: elapsed.min(length),
            length,
        }
    }

    /// The share as a ratio from 0 to 1.
    pub(crate) fn ratio(self) -> f64 {
        self.elapsed.div_duration_f64(self.length)
    }

    /// The share of `units`, rounded down, in exact integer arithmetic: the number
    /// of eighth-cells to fill, for example.
    pub(crate) fn scaled(self, units: u32) -> u32 {
        let share = self.elapsed.as_nanos().saturating_mul(u128::from(units))
            / self.length.as_nanos().max(1);
        u32::try_from(share).unwrap_or(units)
    }

    /// Time passed in the phase.
    pub(crate) fn elapsed(self) -> Duration {
        self.elapsed
    }
}

#[cfg(test)]
mod tests;
