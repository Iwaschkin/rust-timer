# Nightfall review

Windows x86_64, based on `413f946`.

| Local check | Result |
| --- | --- |
| `cargo xtask guard` and `cargo xtask check` | Passed. Formatting, Clippy, rustdoc, 38 tooling tests and 75 unit plus 10 CLI tests in debug and release. |
| `cargo deny --workspace --all-features --locked check advisories` | Passed. |
| `cargo deny --manifest-path xtask/Cargo.toml --all-features --locked check advisories` | Passed. |
| `cargo build --release --locked` and `cargo test --locked preview_screens -- --ignored` | Passed. Preview ran separately. |
| `cargo xtask gates`, O1–O13 and `git diff --check` | No duplicate shape or test names, ownership hits or whitespace errors. |

## Semantic review

The scene reads elapsed phase time once per frame. It adds no clock or mutable
state. The final fifth of a work phase brings up eight lights along the far bank.
Motion off holds the opening view. Pause freezes the reflections and lights.

The new regression test started at zero lamps halfway through the sequence.
The first fade took too long for the last lamp to finish by 99%. Shortening
the fade and spacing the cottages to avoid overlap at 80 columns gives
0, 4 and 8 fully lit windows at 80%, 90% and 99% respectively. Tests cover
1, 25 and 99 minutes, pause, both breaks and motion off. Inspected rendered
frames at 96 × 30 and 80 × 24, and the smaller 48 × 16 scene.

No dependency, build, lint, guard or CI policy changes. Hosted CI and Linux
were not run. Human restoration, bell and resize checks (M01, M03, M04)
on Windows and Linux and appearance checks (M06–M08) remain open.
