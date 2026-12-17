# Afterglow details review

Local Windows x86_64, based on `45e0aed`.

| Local command | Exit | Evidence |
| --- | --- | --- |
| `cargo xtask guard` | 0 | Policy checks passed. |
| `cargo xtask check` | 0 | Formatting, Clippy, rustdoc, 38 tooling tests and 82 unit plus 10 CLI tests in both debug and release. |
| `cargo deny --workspace --all-features --locked check advisories` | 0 | Advisories OK after granting access to the advisory cache lock. |
| `cargo deny --manifest-path xtask/Cargo.toml --all-features --locked check advisories` | 0 | Same result for the tooling lock. |
| `cargo build --release --locked` | 0 | Release binary built. |
| `cargo test --locked preview_screens -- --ignored` | 0 | Ran the separate preview test. |
| `cargo xtask gates` | 0 | No duplicate shapes or test names. |
| Plan O1–O13 | 0 | All 13 searches printed nothing. |
| `git diff --check` | 0 | No whitespace errors. |

## Semantic review

The four scene tests first failed on the absent details. The clock mask
then shaded the small boat's pennant at 48 × 16. Painting the foreground
after the mask preserves it. A separate test reproduced black fur on a
black sky in 16 colours. The palette now gives the cat its own grey.
Inspected the small and large layouts and the cat in all four colour tiers.
Updated the README from the round-two 80 × 24 preview at twice resolution.

Elapsed phase time drives the artwork. The tests compare paused frames,
resumption and motion off. The boat and star use the configured break length.
No new clocks, effect slots, input actions, dependencies or policy changes.

A 45-second bounded Windows pseudo-terminal smoke test used one-minute
phases and two rounds with truecolour and symbols. The child ran without
`NO_COLOR`. Captured the pennant, eyes and fur colours, pause and resume,
both break types and alternate-screen exit. Quit returned 0.

Hosted CI and Linux were not run. Human terminal restoration, bell, resize
and appearance checks (M01, M03, M04, M06–M08) remain open.
