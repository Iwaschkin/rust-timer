# State audit and review

Windows, Rust 1.98.1, working tree based on `82c77d1`. Existing untracked `.vscode/` excluded.
Baseline `cargo xtask guard` and `cargo xtask check --fast` passed with cache access (60 unit and 10 CLI tests, one ignored preview).

## Inventory and acceptance criteria

| Priority / risk | Owner and representation before the change | Finding and decision |
| --- | --- | --- |
| High / medium | `timer.rs` clock enum, `app.rs` two dispatch sites, `motion.rs` snapshot comparison | A late key can both end a phase and act on its successor. Duplication was a maintenance risk. Preserve the observed ordering with explicit compound outcomes consumed once. |
| High / low | `app.rs` poll timeout, `motion.rs` wake interval | A draw across the deadline followed by a full wait lets a later quit suppress the bell. Deduct frame time and still poll queued keys. |
| High / low | `view/popup.rs` and `timer.rs` Ready variant without a cause | Even a manual skip says “Time's up”. Keep the cause only while Ready. Show the last advance and retain one bell for natural expiry only. |
| High / low | `terminal.rs` consuming finish, finished flag and RunFailure | Combining the farewell and restore results with `and` hides the second failure. Attempt both and report every cause in order. |
| Medium / low | `view.rs` and `terminal.rs` static keys and rounded labels | The 36-column preview truncates quit, pause has no resume hint and elapsed rounds up. Derive actions and completed seconds from the timer. |
| Keep / low | `timer.rs` private phase, round and banked clock | One successor rule already drives both transitions and the ribbon. No independent round writes or clock drift found. |
| Keep / low | `main.rs`, `cli.rs`, `settings.rs`, `options.rs`, `environment.rs` | Parse or stop before entry, bounded values, immutable appearance choices and capability detection. No mutable lifecycle to add. |
| Keep / low | `terminal.rs` event filter, `app.rs` signal cache, `motion.rs` effect slots | Repeats and releases are filtered. Signal failure ends the run, so no retry can use a stale cache. Effects replace or cancel by slot. |
| Keep / low | `view/`, `glyphs.rs`, `theme.rs` | Layout, glyphs and colours are projections of the current frame. No retained resize or palette state needed. |

The loop is synchronous. There are no saved runs, background requests or reloads to reconcile.

## Review by change

- Preserved T01–T12, K01–K03 and M09. Deadline, quit and failed bell tests passed before and after replacing snapshots with `Timer::apply` and `Transition`. See the [transition table](../docs/plan/plan.md#timer-transitions).
- Changed D14–D16. Popup cause, compact actions and elapsed seconds each failed a rendered screen test before the fix. Rapid presses also drive the real loop, title and progress.
- Changed E03. The slow draw regression produced no bell before the fix and one at the deadline afterwards. Quit already queued still wins.
- Changed M05. The old path reported the farewell as a restore error and lost the actual restore cause. The injected triple failure now reports run, farewell and restore in order.
- Semantic review of I04 and M02 found one consuming finish for every loop result. The private flag only disarms fallback cleanup. No policy, dependency, lock, CLI or storage changes.

## Verification

| Local command or check | Result |
| --- | --- |
| `cargo xtask guard`, `cargo xtask check --fast`, `cargo xtask check`, `cargo build --release --locked` | Exit 0. Full check passed format, Clippy, rustdoc, 38 tooling tests and 69 unit plus 10 CLI tests in each of debug and release. |
| `cargo test --locked preview_screens -- --ignored` | Exit 0. Inspected the compact views and captured the README preview in Chrome at 960 × 600, scale 2. |
| `cargo deny --workspace --all-features --locked check advisories` | Exit 0 with Cargo cache access. |
| `cargo deny --manifest-path xtask/Cargo.toml --all-features --locked check advisories` | Exit 1 with Cargo cache access. Pre-existing `serde_json` 1.0.151 in the independent tooling lock triggered RUSTSEC-2026-0649, 0650 and 0659. |
| `cargo xtask gates`, plan O1–O13 and `git diff --check` | Gates exited 0, no repeated shape or test names. All ownership commands printed nothing. No whitespace errors. |
| Bounded Windows pseudo-console, release `pomodoro --work 1 --glyphs ascii --color none --motion off` | Both exited 0. `--short 1 --every 2` covered pause, resume, start and successive skips. `--every 1` emitted one bell, showed “Time's up”, waited, then started the full long break on Space. |
| Unexecuted | Hosted CI, Linux, M06–M08 appearance, and human checks on both Windows and Linux for M01 restoration, M03 audible bell and M04 resizing. |
