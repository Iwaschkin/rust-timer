# Afterglow review, 2026-12-17

Windows x86_64, based on `2bb51bc`. Checks below ran locally.

| Check | Outcome |
| --- | --- |
| `cargo remove --offline tui-big-text` | Removed the old font and unused dependencies. No new crate or version upgrade. |
| `cargo tree --locked --depth 1` and `cargo tree --locked -i ratatui-core --depth 1` | clap, ratatui and tachyonfx remain. One ratatui core, 0.1.2. |
| `cargo xtask guard`, `cargo xtask check --fast`, `cargo xtask check` | Passed. Formatting, Clippy, rustdoc, 38 tooling tests, 74 unit and 10 CLI tests in debug and release. |
| `cargo deny --workspace --all-features --locked check advisories` | Passed. |
| `cargo deny --manifest-path xtask/Cargo.toml --all-features --locked check advisories` | Passed. |
| `cargo test --locked preview_screens -- --ignored` | The ignored preview test passed separately. Captured the README HTML at 960 × 600 and 2× scale. |
| `cargo build --release --locked` | Passed. Two Windows pseudo-terminal runs bounded at 20 s exited 0. Colour with motion and monochrome without motion both showed pause, resume, short and long breaks, and the alternate-screen exit sequence. |
| `cargo xtask gates`, O1–O13 and `git diff --check` | No duplicate shape or test names, ownership hits or whitespace errors. |

## Semantic review

- The chosen scene replaces the dial and large popup. Compact windows keep
  the text layout. O9 now covers the numeral masks and the old font import.
  No compiler, lint, guard, build profile or CI settings changed.
- The clock shares the landscape's half-cell grid. Whole-line styling had
  repainted the sky, so text styles belong to spans. The Ready caption over
  the narrow moonlit sky fell below 4.5:1 until the upper sky was shaded.
  Regression tests cover both issues, including 256-colour contrast.
- The timer still owns phase order, next duration and elapsed time. Pause
  freezes the scene. Motion off fixes the scenery at its opening positions.
  No additional clocks, threads or terminal resources were introduced.

Hosted CI and Linux were not run. Human restoration, audible bell and resize
checks (M01, M03, M04) remain open on Windows and Linux. Visual checks in
Windows Terminal, VS Code and a Linux terminal (M06–M08) also remain open.
