# Stable release refresh, 2026-12-17

Windows x86_64, based on `e254236`. All commands ran locally. Logs were not retained.

| Check | Result |
| --- | --- |
| `rustup check`, crates.io stable versions and GitHub release tags | Rust 1.100.1 and cargo-deny 0.22.3. Checkout v7.0.1 and cache v6.1.0 already matched the pinned commits. |
| `cargo update` and `cargo update --manifest-path xtask/Cargo.toml` | Both exited 0. Both subsequent `--dry-run --verbose` checks resolved zero further updates. |
| `cargo tree --locked --depth 1` for each manifest | Exit 0. clap 4.6.10, ratatui 0.30.2, tachyonfx 0.25.3, tui-big-text 0.8.10. Tooling uses serde 1.0.230, serde_json 1.0.157 and toml 1.2.3. |
| `cargo xtask guard` | Exit 0 |
| `cargo xtask check` | Exit 0. Formatting, Clippy, rustdoc, 38 tooling tests, 69 unit and 10 CLI tests in both debug and release. |
| `cargo build --release --locked` | Exit 0 |
| `cargo test --locked preview_screens -- --ignored` | Exit 0. The one ignored preview ran separately. |
| `cargo deny --workspace --all-features --locked check advisories` | Exit 0 |
| `cargo deny --manifest-path xtask/Cargo.toml --all-features --locked check advisories` | Exit 0. The previous three serde_json findings cleared. |
| Standalone compiler checks under `target/` | Clippy rejected a production unwrap and rustdoc rejected an unresolved link, both exit 1. Corrected inputs exited 0. The xtask suite also rejected weakened lints. |
| `git check-ignore -v .vscode/` | Exit 0. The repository root editor directory stays local. |
| `cargo xtask gates`, O1–O13 and `git diff --check` | No duplicate shape or test names, no ownership hits or whitespace errors. |

The CI change updates installation and cache pins only. No feature, publication or
separate minimum compiler lanes apply. The project-owned guard and its stricter
artifact checks remain in place. The new lock retains both Windows bindings
required by upstream crates. No source or API changes were needed for the upgrade.

Hosted CI and Linux were not run locally. Human checks of restoration (M01),
audible bell (M03), resize (M04) and appearance (M06–M08) remain open on the
applicable terminals on Windows and Linux.
