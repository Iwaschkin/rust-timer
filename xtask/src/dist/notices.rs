//! Include the actual licence and attribution files from the locked Cargo sources.
//! The target-filtered list also covers build dependencies and proc macros.
use rust_quality::Result;
use serde::Deserialize;
use std::{
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Dependency>,
    resolve: Resolution,
}

#[derive(Deserialize)]
struct Resolution {
    root: String,
}

#[derive(Deserialize)]
struct Dependency {
    id: String,
    name: String,
    version: String,
    manifest_path: PathBuf,
    license: Option<String>,
}

fn output(root: &Path, tool: &str, args: &[&str]) -> Result<Vec<u8>> {
    let result = Command::new(tool).args(args).current_dir(root).output()?;
    if !result.status.success() {
        return Err(format!(
            "{tool} failed ({}): {}",
            result.status,
            String::from_utf8_lossy(&result.stderr)
        )
        .into());
    }
    Ok(result.stdout)
}

pub(super) fn standard_library(root: &Path) -> Result<Vec<u8>> {
    let sysroot = String::from_utf8(output(root, "rustc", &["--print", "sysroot"])?)?;
    let path = Path::new(sysroot.trim()).join("share/doc/rust/COPYRIGHT-library.html");
    fs::read(&path).map_err(|err| format!("Cannot bundle {}: {err}", path.display()).into())
}

pub(super) fn collect(root: &Path, target: &str) -> Result<(String, String)> {
    let json = output(
        root,
        "cargo",
        &[
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--filter-platform",
            target,
        ],
    )?;
    let mut graph: Metadata = serde_json::from_slice(&json)?;
    graph
        .packages
        .sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
    let mut version = None;
    let mut text = format!(
        "Pomodoro dependencies for {target}\nIncludes build dependencies. See rust/COPYRIGHT-library.html for Rust.\n"
    );
    for package in graph.packages {
        if package.id == graph.resolve.root {
            version = Some(package.version);
            continue;
        }
        let dir = package
            .manifest_path
            .parent()
            .ok_or("Missing crate directory")?;
        let license = package
            .license
            .as_deref()
            .ok_or_else(|| format!("Review licence for {}", package.name))?;
        writeln!(
            text,
            "\n=== {} {} ({license}) ===",
            package.name, package.version
        )?;
        let mut files = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|name| format!("Invalid filename {name:?}"))?;
            if ["LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT"]
                .iter()
                .any(|prefix| name.to_ascii_uppercase().starts_with(prefix))
                && entry.file_type()?.is_file()
            {
                files.push(name);
            }
        }
        files.sort();
        let mut licensed = false;
        for file in files {
            let contents = fs::read_to_string(dir.join(&file))?;
            if !contents.trim().is_empty() {
                let upper = file.to_ascii_uppercase();
                licensed |= upper.starts_with("LICEN") || upper.starts_with("COPYING");
                writeln!(text, "\n{file}\n{}", contents.trim_end())?;
            }
        }
        if !licensed {
            return Err(format!(
                "No licence text found for {} {}",
                package.name, package.version
            )
            .into());
        }
    }
    Ok((version.ok_or("Missing application package")?, text))
}
