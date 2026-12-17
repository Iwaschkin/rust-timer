# Ready footer review

Windows x86_64, based on `3cdfc40`.

| Local check | Result |
| --- | --- |
| `cargo xtask guard` and `cargo xtask check` | Passed. Formatting, Clippy, rustdoc, 38 tooling tests and 76 unit plus 10 CLI tests in debug and release. |
| `cargo deny --workspace --all-features --locked check advisories` | Passed. |
| `cargo deny --manifest-path xtask/Cargo.toml --all-features --locked check advisories` | Passed. |
| `cargo build --release --locked` and `cargo test --locked preview_screens -- --ignored` | Passed. Preview ran separately. |
| `cargo xtask gates`, O1–O13 and `git diff --check` | No duplicate shape or test names, ownership hits or whitespace errors. |

## Semantic review

Ready previously showed an empty bar and advertised the phase after the
one waiting. The new footer highlights Space and names the loaded phase,
with skip and quit below. A test reproduced the missing prompt at 48 × 16.
It now covers all three phases, four sizes and all four colour tiers.
Monochrome uses reverse video. The compact popup and input mapping stay intact.

Reviewed the 80 × 24, 48 × 16 and monochrome previews. A Windows pseudo-terminal
run of the release binary with `--work 1 --short 2 --glyphs symbols --color truecolor`
was bounded at 90 seconds. The work phase expired naturally, the captured
output showed “Start short break”, Space started the two-minute break and
`q` exited 0 with the sequence for leaving the alternate screen.

No dependency, build, lint, guard or CI policy changes. Hosted CI and Linux
were not run. Human restoration, bell and resize checks (M01, M03, M04)
on Windows and Linux and appearance checks (M06–M08) remain open.
