//! nixos-rebuild wrapper in rust

use std::process::Command;

use eyre::{Context, Result};

pub fn nixos_rebuild(args:&[&str]) -> Result<()> {
    let status = Command::new("nixos-rebuild-ng")
        .args(args)
        .status()
        .wrap_err("Failed to execute nixos-rebuild-ng")?;

    if !status.success() {
        eyre::bail!("nixos-rebuild-ng exited with status: {status}");
    }
    Ok(())
}
