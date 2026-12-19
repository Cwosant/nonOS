//! update the pins and run nixos-rebuild
//! generate the pins, copy the `system.nix` file

use std::path::Path;
use eyre::Result;
use clap::Args;

/// Update the pins and run nixos-rebuild
/// TODO : add a --dry-run option for tests
/// TODO : add the envvar for the urls and such
#[derive(Debug, Clone, Args)]
pub struct Update {
        // TODO

}

impl Update {
    pub fn update(&self, directory: &Path) -> Result<()> {
        // TODO : update every source
        // NOTE : use nurl-channel parallelism
        // TODO : run nixos-rebuild
        Ok(())
    }
}
