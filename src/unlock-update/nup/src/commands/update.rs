//! update the pins and run nixos-rebuild
//! generate the pins, copy the `system.nix` file

use clap::Args;
use eyre::Result;
use std::path::Path;

/// Update the pins and run nixos-rebuild
/// TODO : add a --dry-run option for tests
/// TODO : add the envvar for the urls and such
#[derive(Debug, Clone, Args)]
pub struct Update {
    // TODO
}

impl Update {
    pub fn update(&self, directory: &Path, dry_run: bool) -> Result<()> {
        // TODO : update every source
        // NOTE : use nurl-channel parallelism
        // TODO : run nixos-rebuild
        Ok(())
    }
}
