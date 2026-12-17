# Portable packages review

Tested `f320b62` on Windows x64 with Rust 1.100.1. Cross-built for Linux x64
and ran the extracted binary on Ubuntu under WSL. Both packages are unsigned.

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

The version test failed until clap received the version. Crossterm reapplied
NO_COLOR until we set the backend to the selected colour depth. Bounded
pseudo-terminal tests of both packages confirmed default monochrome under
NO_COLOR, explicit RGB, clean quit and alternate-screen exit. Path remapping
kept the local Windows user directory out of both binaries.

## Hosted checks

[Rust quality](https://github.com/Iwaschkin/rust-timer/actions/runs/49978437561) passed on manual dispatch for `f320b62`. Linux ran the full suite.
Windows debug tests and release build, both advisory scans, the gate and [CodeQL](https://github.com/Iwaschkin/rust-timer/actions/runs/49978243288) passed.

Hosted packaging, desktop integration, signing, licence review and human
checks M01, M03, M04 and M06–M08 on both platforms remain open.
