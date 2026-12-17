//! Carry the application icon and Cargo version in every Windows binary.
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=assets/pomodoro.ico");
    println!("cargo::rerun-if-changed=Cargo.toml");
    if env::var("CARGO_CFG_TARGET_OS")? == "windows" {
        winresource::WindowsResource::new()
            .set_icon("assets/pomodoro.ico")
            .set("ProductName", "Pomodoro")
            .set("FileDescription", env!("CARGO_PKG_DESCRIPTION"))
            .set("OriginalFilename", "pomodoro.exe")
            .set("InternalName", env!("CARGO_PKG_NAME"))
            .set("CompanyName", "The pomodoro contributors")
            .set("LegalCopyright", "Copyright 2026 the pomodoro contributors")
            .compile_for("pomodoro")?;
    }
    Ok(())
}
