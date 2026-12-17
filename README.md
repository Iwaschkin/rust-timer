# <img src="assets/pomodoro.png" width="48" height="48" alt=""> pomodoro

A Pomodoro timer for the terminal. Work through a sunset, take a short break
under a crescent moon, and watch the northern lights on a long break.

![Afterglow at 80 columns by 24 rows. A cat sits on the lookout roof above a lake at sunset. Round two is 29 percent complete, with 17:42 left and a five-minute short break next.](docs/images/work-running.png)

## How it works

- **Work starts immediately.** By default you work for 25 minutes and take a
  5-minute break. Every fourth work phase leads to a 15-minute break and
  the next cycle starts at round 1.
- **When time runs out**, the terminal bell rings once. The next phase appears
  at full length and waits for Space. Nothing moves on while you're away.
- **The clock** rounds the time left up to the next second. Elapsed time counts
  completed seconds. Both use the system's monotonic clock, so a slow redraw
  never changes the length of a phase.
- **The window title** shows the phase and remaining time, or which phase is
  ready. Windows Terminal, VS Code, kitty and GNOME Terminal (VTE 0.80 or
  later) can also show progress in the taskbar or tab. VS Code needs
  `${sequence}` and `${progress}` in its tab title settings. On exit,
  pomodoro clears progress and restores the previous title where supported.
  Elsewhere the title reads `pomodoro`.

## Requirements

- Windows or Linux. macOS is not tested.
- Use an interactive terminal such as Windows Terminal. Try **96 × 30** with
  truecolour for the full scene. The large clock and lookout fit at 80 × 24.
  From 48 × 16 you'll see a smaller pixel clock and landscape. Below that the
  clock uses plain text. Very small windows can clip the help.
- To build it: [rustup](https://rustup.rs). The repository pins Rust 1.100.1 in
  `rust-toolchain.toml`, and rustup installs that version the first time you run
  `cargo` here.

## Install

### Portable download

For a [published release](https://github.com/Iwaschkin/rust-timer/releases),
choose the archive matching your machine. Both builds are for x64 and include
their runtime. You only need Rust if you build from source.

| Platform | Archive suffix | Launch from the extracted folder |
| --- | --- | --- |
| Windows | `x86_64-pc-windows-msvc.zip` | Double-click `pomodoro.exe` or run `.\pomodoro.exe` in Windows Terminal |
| Linux | `x86_64-unknown-linux-musl.tar.gz` | Extract with `tar -xzf` and run `./pomodoro` in a terminal |

Check the [SHA-256 digest](docs/distribution.md#verify-a-download) before
extracting. The included `README.txt` covers shortcuts, updates and removal.

### From source

Windows builds use the Windows SDK resource compiler to embed the icon and
file details. Install the Windows SDK with the MSVC C++ build tools.

From the repository root, either install the binary into Cargo's bin directory
(usually `~/.cargo/bin`, which rustup puts on your `PATH`):

```sh
cargo install --path . --locked
```

or build it in place and run `target/release/pomodoro` (`pomodoro.exe` on
Windows):

```sh
cargo build --release --locked
```

To try it without installing, use `cargo run --release --`, followed by any
options.

## Running it

```sh
pomodoro                      # 25 / 5 / 15 minutes, long break every 4th round
pomodoro --work 50 --short 10 # longer work phases and short breaks
pomodoro --every 2            # a long break after every second work phase
pomodoro --work 1 --short 1   # a quick run to see the cycle and hear the bell
pomodoro --help               # the options, their ranges and defaults, and the keys
pomodoro --version            # the installed version, also available as -V
```

### Options

| Option | Sets | Values | Default |
| --- | --- | --- | --- |
| `--work MIN` | the length of a work phase, in minutes | 1 to 99 | 25 |
| `--short MIN` | the length of a short break, in minutes | 1 to 99 | 5 |
| `--long MIN` | the length of a long break, in minutes | 1 to 99 | 15 |
| `--every N` | how many work phases come before a long break | 1 to 99 | 4 |
| `--color WHEN` | the colours to use | `auto`, `truecolor`, `256`, `16`, `none` | `auto` |
| `--glyphs SET` | the pictures beside the text | `auto`, `emoji`, `symbols`, `ascii` | `auto` |
| `--motion ON` | whether the screen animates | `on`, `off` | `on` |
| `-h`, `--help` | print the usage and exit | | |

A value can follow its option as the next argument or after `=` (`--work 50` or
`--work=50`), and each option can appear once. The options are read in order, so
`--help` prints the usage unless an earlier argument is already wrong.

With `auto`, pomodoro picks the colours and pictures from the terminal it runs in.
It uses 24-bit colour in Windows Terminal, VS Code and any terminal that sets
`COLORTERM=truecolor`, and falls back to 256 or 16 colours elsewhere. Setting
`NO_COLOR` to any non-empty value turns colour off, and `--color` overrides it.
Emoji are used everywhere except the old Windows console, which gets symbols, and
the Linux console, which gets plain ASCII.

### Keys

| Key | Does |
| --- | --- |
| Space | Starts a phase that is Ready, pauses one that is Running, resumes one that is Paused |
| `s` | Skips to the next phase, loaded as Ready; no bell. A skipped work phase still counts towards the long break |
| `q`, Esc or Ctrl-C | Quits and restores the terminal |

Keys work with or without Shift. Any other key does nothing.

The screen says **Time's up** when a phase finishes and **Phase skipped** when
you skip one. If a phase has just finished when you press Space or `s`, the
bell rings once for that phase and your key acts on the next one.

### The Afterglow screen

- **The landscape follows the phase.** The sun sets behind the mountains as
  you work. Clouds drift, stars come out and the reflections on the lake shift.
  In the last fifth of each work phase, cottage windows light up one by one
  across the water. On smaller landscapes you'll see just the lights.
  Pausing freezes the view and dims the clock. `--motion off` keeps the
  scenery still and turns off the transitions and alert pulse.
- **Watch the lookout roof** in the second work round. At 80 × 24 or larger,
  a cat sits beside the flag, blinking and flicking its tail. Fireflies come
  out in the last fifth of every work phase. On short breaks, a sailboat
  crosses the lake at the pace of your break. Halfway through a long break,
  a single shooting star streaks across the upper left of the sky.
- **The header** shows the current round. A break keeps the number of the
  work phase it follows. The line above the clock shows the phase and state.
  When a phase is ready, this line pulses amber. A centred Space prompt names
  the phase you'll start, with skip and quit underneath. In a compact window
  a popup announces it instead.
- **While running or paused**, the footer shows progress and the available
  keys. The Space hint changes between pause and resume. With enough room,
  you'll also see elapsed and total time and the next phase with its length.
  At 80 × 32 and above, a second bar shows the whole cycle if all the segments
  fit. Each segment's width reflects its duration.
- **With colour off**, the landscape uses silhouettes and outlines. The phase
  name and state stay visible in every colour and glyph mode.

Quitting ends the run. Nothing is saved, and the next run starts again at round 1.

## Exit status and messages

| Status | Meaning |
| --- | --- |
| 0 | You quit, or `--help` or `--version` printed successfully |
| 1 | The terminal could not be used, or the usage could not be printed; the message on stderr says why |
| 2 | An option was wrong; nothing was started |

An option error is reported by clap, the argument parser: an `error:` line naming
the problem, sometimes a tip or the usage line, then a pointer to `--help`. When
several arguments are wrong, only one is reported. For example:

```text
error: invalid value '0' for '--work <MIN>': "0" is not a whole number from 1 to 99
error: a value is required for '--work <MIN>' but none was supplied
error: unexpected argument '--wrok' found
error: the argument '--work <MIN>' cannot be used multiple times
```

Every other message starts with `pomodoro:` and fits on one line. A terminal
failure names the step that failed, then the system's reason, for example
`pomodoro: could not draw the screen: ...`. The program attempts to restore the
terminal before printing errors. If clearing the title and progress or restoring
the terminal fails, each failure appears on its own line after any run error.

## Troubleshooting

- **`an interactive terminal is required; standard output is not one`**: the
  output is redirected to a file or a pipe. Run `pomodoro` directly in a terminal
  window. `--help` works either way.
- **No bell**: pomodoro sends the terminal's bell once when a phase ends; whether
  you hear it is up to the terminal. The phase change still shows on screen as
  `Ready`.
  - VS Code's terminal is silent by default: its `accessibility.signals.terminalBell`
    setting plays a sound only when a screen reader is attached. Set it to
    `{ "sound": "on" }`, or turn on `terminal.integrated.enableVisualBell` for a
    bell icon instead.
  - Windows Terminal plays a sound by default (the profile's `bellStyle` is
    `"audible"`). If it's silent, check that the profile doesn't change `bellStyle`
    and that System sounds isn't muted in the Windows volume mixer. If it's too
    quiet, point the profile's `bellSound` at a louder audio file. `"all"` also
    flashes the taskbar.
  - To test a terminal on its own, run `[Console]::Write([char]7)` in PowerShell,
    or `printf '\a'` on Linux.
- **The terminal stops echoing after pomodoro was killed**: quitting with `q`,
  Esc or Ctrl-C always restores the terminal, but a process killed from outside
  (for example with `kill` on Linux) cannot. Type `reset` and press Enter, even if
  the letters don't appear.
- **The time looks wrong after the computer slept**: whether the clock counts time
  asleep depends on the platform. After waking, the phase may have ended or may
  carry on where it stopped.
- **Odd characters in place of the `·`, the bar or the emoji**: use a terminal with
  UTF-8 and a font that has box-drawing characters, such as Windows Terminal. If
  emoji look misaligned, `--glyphs symbols` swaps them for one-cell symbols.
- **Animations are distracting or slow**: `--motion off` draws every screen still.
- **Colours look wrong**: `--color 256` or `--color 16` forces a smaller palette,
  and `--color none` uses the terminal's own colours.

## Development

[AGENTS.md](AGENTS.md) has the checks to run before a change is done. It is built
on the `rust-quality-baseline` skill, with `cargo xtask check` as the main one.
See the [timer transitions](docs/plan/plan.md#timer-transitions) and the
[behaviour contract](docs/plan/behaviour-contract.md) for the test covering each
rule. See [Building a distribution](docs/distribution.md) for icons, portable
archives, release checks and the GitHub Actions workflow.

## Licence

The code and original artwork are licensed under the
[Apache License, Version 2.0](LICENSE). See [NOTICE](NOTICE) for attribution.
The portable archives include separate notices for third-party components.
