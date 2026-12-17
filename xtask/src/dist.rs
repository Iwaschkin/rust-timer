//! Make portable archives from the application workspace. Never publish.
mod archive;
mod notices;

use rust_quality::Result;
use sha2::{Digest, Sha256};
use std::{env, fmt::Write, fs, path::Path, process::Command};

#[derive(Clone, Copy)]
enum Platform {
    Windows,
    Linux,
}

impl Platform {
    fn target(self) -> &'static str {
        match self {
            Self::Windows => "x86_64-pc-windows-msvc",
            Self::Linux => "x86_64-unknown-linux-musl",
        }
    }

    fn executable(self) -> &'static str {
        match self {
            Self::Windows => "pomodoro.exe",
            Self::Linux => "pomodoro",
        }
    }

    fn build(self, root: &Path) -> Result<()> {
        let mut cargo = Command::new("cargo");
        // Source paths in dependency panic messages can contain the builder's
        // account name. Pass each mapping as one argument even with spaces.
        let mut flags = if let Ok(encoded) = env::var("CARGO_ENCODED_RUSTFLAGS") {
            encoded
                .split('\x1f')
                .filter(|arg| !arg.is_empty())
                .map(String::from)
                .collect::<Vec<_>>()
        } else {
            env::var("RUSTFLAGS")
                .unwrap_or_default()
                .split_whitespace()
                .map(String::from)
                .collect()
        };
        for (dir, alias) in [
            (env::home_dir(), "/home/builder"),
            (env::var_os("CARGO_HOME").map(Into::into), "/cargo"),
            (env::var_os("RUSTUP_HOME").map(Into::into), "/rustup"),
            (Some(root.to_path_buf()), "/pomodoro"),
        ] {
            if let Some(path) = dir {
                flags.push(format!("--remap-path-prefix={}={alias}", path.display()));
            }
        }
        match self {
            Self::Windows => flags.push("-Ctarget-feature=+crt-static".into()),
            Self::Linux => {
                flags.push("-Clinker=rust-lld".into());
                flags.push("-Cstrip=symbols".into());
            }
        }
        // An explicit target confines the flags to target code. The host's
        // build scripts and procedural macros still use their normal linkage.
        cargo.env("CARGO_ENCODED_RUSTFLAGS", flags.join("\x1f"));
        cargo.current_dir(root).args([
            "build",
            "--locked",
            "--release",
            "--bin",
            "pomodoro",
            "--target",
            self.target(),
            "--target-dir",
            "target",
        ]);
        let status = cargo.status()?;
        if !status.success() {
            return Err(format!("Release build for {} failed ({status})", self.target()).into());
        }
        Ok(())
    }
}

fn check_ref(reference: &str, version: &str) -> Result<()> {
    if let Some(tag) = reference.strip_prefix("refs/tags/")
        && tag != format!("v{version}")
    {
        return Err(format!("Tag {tag} does not match package version {version}").into());
    }
    Ok(())
}

/// A native package must report its version before we archive it. Bound the
/// process in case a regression enters the interactive timer instead.
fn check_version(exe: &Path, version: &str) -> Result<()> {
    use std::{
        process::Stdio,
        thread,
        time::{Duration, Instant},
    };
    let mut child = Command::new(exe)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let start = Instant::now();
    while child.try_wait()?.is_none() {
        if start.elapsed() > Duration::from_secs(10) {
            child.kill()?;
            child.wait()?;
            return Err("Version check timed out".into());
        }
        thread::sleep(Duration::from_millis(20));
    }
    let result = child.wait_with_output()?;
    if !result.status.success() || result.stdout != format!("pomodoro {version}\n").as_bytes() {
        return Err(format!(
            "Invalid version output from {} ({})",
            exe.display(),
            result.status
        )
        .into());
    }
    Ok(())
}

pub(super) fn package(root: &Path, system: &str) -> Result<()> {
    let platform = match system {
        "windows" => Platform::Windows,
        "linux" => Platform::Linux,
        _ => return Err("Expected cargo xtask dist windows or cargo xtask dist linux".into()),
    };
    let target = platform.target();
    let (version, licenses) = notices::collect(root, target)?;
    if let Ok(reference) = env::var("GITHUB_REF") {
        check_ref(&reference, &version)?;
    }
    platform.build(root)?;
    let name = platform.executable();
    let exe = root.join("target").join(target).join("release").join(name);
    if env::consts::OS == system && env::consts::ARCH == "x86_64" {
        check_version(&exe, &version)?;
    }
    let mut files = vec![
        (name, fs::read(exe)?),
        ("README.txt", fs::read(root.join("packaging/README.txt"))?),
        ("LICENSE", fs::read(root.join("LICENSE"))?),
        ("NOTICE", fs::read(root.join("NOTICE"))?),
        ("THIRD-PARTY-NOTICES.txt", licenses.into_bytes()),
        (
            "rust/COPYRIGHT-library.html",
            notices::standard_library(root)?,
        ),
    ];
    match platform {
        Platform::Windows => {
            files.push(("pomodoro.ico", fs::read(root.join("assets/pomodoro.ico"))?))
        }
        Platform::Linux => {
            files.push(("pomodoro.png", fs::read(root.join("assets/pomodoro.png"))?));
            files.push((
                "pomodoro.desktop",
                fs::read(root.join("packaging/pomodoro.desktop"))?,
            ));
            files.push((
                "musl-COPYRIGHT.txt",
                fs::read(root.join("packaging/musl-COPYRIGHT.txt"))?,
            ));
        }
    }
    let folder = format!("pomodoro-{version}-{target}");
    let (suffix, bytes) = match platform {
        Platform::Windows => ("zip", archive::zip(&folder, &files)?),
        Platform::Linux => ("tar.gz", archive::tar_gz(&folder, &files)?),
    };
    let out = root.join("target/dist");
    fs::create_dir_all(&out)?;
    let filename = format!("{folder}.{suffix}");
    let mut checksum = String::new();
    for byte in Sha256::digest(&bytes) {
        write!(checksum, "{byte:02x}")?;
    }
    writeln!(checksum, "  {filename}")?;
    fs::write(out.join(&filename), bytes)?;
    fs::write(out.join(format!("{filename}.sha256")), &checksum)?;
    println!("{}\n{checksum}", out.display());
    Ok(())
}

#[test]
fn release_tag_must_match_the_manifest() -> Result<()> {
    check_ref("refs/heads/main", "1.0.1")?;
    check_ref("refs/tags/v1.0.1", "1.0.1")?;
    assert!(check_ref("refs/tags/v1.0.0", "1.0.1").is_err());
    Ok(())
}
