# Portable packages review

Based on `d0df4b1`. Windows x64 with Rust 1.100.1, Linux x64 cross-build
and Ubuntu under WSL for runtime checks. Both packages are unsigned.

| Local command | Exit | Evidence |
| --- | --- | --- |
| `cargo xtask guard` | 0 | Project policy checks passed. |
| `cargo xtask check` | 0 | Formatting, Clippy, rustdoc, 42 tooling tests, 83 unit and 11 CLI tests in both debug and release. |
| `cargo test --locked preview_screens -- --ignored` | 0 | Separate preview pass. |
| `cargo deny --workspace --all-features --locked check advisories` | 0 | Product advisories OK. |
| `cargo deny --manifest-path xtask/Cargo.toml --all-features --locked check advisories` | 0 | Tooling advisories OK. |
| `cargo xtask icons` | 0 | Generated the 512 px PNG and ten ICO sizes. Round-trip tests passed. |
| `cargo xtask dist windows` | 0 | Verified ZIP digest, resources, version, help and 98 dependency notices. PE imports show no separate VC runtime. |
| `cargo xtask dist linux` | 0 | Verified tarball digest, executable mode, static PIE, version, help and 101 dependency notices. |
| `cargo xtask gates` | 0 | No duplicate shapes or test names. |
| Plan O1–O13 | 0 | All 13 searches printed nothing. |
| `git diff --check` | 0 | No whitespace errors. |

## Semantic and policy review

The app and original artwork use Apache-2.0. The Windows build script uses
winresource and the SDK for the icon and file details. Updated both locks
for the deliberate dependencies. O1 now covers the version flag. No lint
relaxations. The packaging workflow reuses quality checks and uploads
artifacts for review with read-only repository permissions. No publication.

The original version flag test failed before clap was given the version.
With NO_COLOR set, the Windows package first emitted no RGB for explicit
truecolour. Crossterm reapplied its environment policy after tier selection.
Configuring the backend with the resolved tier fixed this. Bounded tests of
the extracted programs on Windows and Ubuntu at a pseudo-terminal confirmed
default monochrome, explicit RGB, successful quit and alternate-screen exit.
The Ubuntu test needed a terminal size set explicitly. Neither final binary
contained the local Windows user directory after remapping compiler paths.

Hosted CI, Linux-native compilation, desktop menu integration and signing
were not run. Human M01, M03, M04 and M06–M08 checks remain open on both
platforms. The dependency inventory check does not replace licence review.
