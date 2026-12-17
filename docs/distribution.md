# Building a distribution

The release unit is a portable x64 archive plus its SHA-256 checksum.
A copy of Rust is only needed on the build machine. Windows uses the MSVC
toolchain and Windows SDK. Linux uses the musl target and Rust's bundled
linker. The Linux archive can also be built from Windows.

## Verify a download

Download the archive and its matching `.sha256` file from a trusted release.
Use the actual downloaded version in place of 0.1.0.

In PowerShell, compare the first command's hash with the first field in the
second command's output. Letter case does not matter.

```powershell
Get-FileHash -Algorithm SHA256 .\pomodoro-0.1.0-x86_64-pc-windows-msvc.zip
Get-Content .\pomodoro-0.1.0-x86_64-pc-windows-msvc.zip.sha256
```

On Linux, run the following in the download directory and look for `OK`.

```sh
sha256sum -c pomodoro-0.1.0-x86_64-unknown-linux-musl.tar.gz.sha256
```

If the hashes differ, discard the files and check their source. Matching
hashes check the bytes against the supplied digest. They cannot establish
the publisher's identity. The current packages are unsigned.

## Prepare the release

1. Set the application version in the root `Cargo.toml`. Keep `publish = false`.
   Update the root lockfile for a version change and review its diff. The CLI,
   Windows file properties and archive names use the application version.
2. For an artwork change, edit the small and large sprites in
   [icons.rs](../xtask/src/icons.rs), run `cargo xtask icons` and commit the
   regenerated [PNG](../assets/pomodoro.png) and [ICO](../assets/pomodoro.ico)
   alongside the source. The ICO has ten sizes from 16 to 256 pixels.
3. Run the checks in [AGENTS.md](../AGENTS.md). Review the dependency notices.
   The packager reads target-filtered, locked Cargo metadata and includes
   licence and attribution files from each crate's root, including build
   dependencies. It fails on a missing licence. Review new dependencies for
   nested or unusual notices and any other conditions before shipping.
4. On a Rust upgrade, check the standard library notices and confirm the
   bundled musl version. The current [musl notice](../packaging/musl-COPYRIGHT.txt)
   is from [musl 1.2.5](https://github.com/ifduyue/musl/blob/v1.2.5/COPYRIGHT).
5. Run the applicable commands from the repository root.

### Windows

```sh
cargo xtask dist windows
```

### Linux

```sh
rustup target add x86_64-unknown-linux-musl
cargo xtask dist linux
```

Each command builds the release binary from source with locked dependencies.
Only the listed files are packed. The Windows executable uses a static C runtime.
The Linux tar archive preserves executable permissions. Look in `target/dist/`
for the versioned archive and matching digest. Older builds may also be present.

## Check the extracted files

- Verify each digest, then extract into an empty directory on its target
  platform. Run the extracted program with `--version` and `--help`. Confirm
  the version, icon and instructions. On Windows also check Explorer's Details
  tab and confirm the executable runs without a separate VC runtime install.
- Start a one-minute session in a real terminal. Check pause, resize, the bell,
  Ready, Space, skip and quit. Check the cursor, title and terminal settings
  after exit. Record Windows and Linux results in the release review.
- Keep the documentation, Apache licence, attribution and third-party notices
  together with the executable. If signing a Windows executable, sign before
  archiving, then regenerate and verify the archive checksum.

## GitHub Actions

The **Portable packages** workflow can be dispatched manually. Pushing a
`v` tag also starts it. A tag must match the manifest version exactly,
for example `v0.1.0`. The workflow first runs the shared quality and advisory
jobs, then builds on Windows and Linux and stores two workflow artifacts.
Download and unpack the workflow wrappers to get the portable archives and
checksum files. Review those files before attaching them to a release.

The workflow has read-only repository permissions. It creates no tags,
publishes no releases and uses no signing credentials.
