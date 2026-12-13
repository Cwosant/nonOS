//! update the pins and run nixos-rebuild
//! generate the pins, copy the `system.nix` file

use crate::prefixed_env;

/// Update the pins and run nixos-rebuild
/// TODO : add a --dry-run option for tests
/// TODO : add the envvar for the urls and such
#[derive(Debug, Clone, Args)]
struct Update {
        // TODO
    }

}

impl Update {
    pub fn update(&self) -> Result<()> {
        // TODO : update every source
        // NOTE : use nurl-channel parallelism
        // TODO : run nixos-rebuild
    }
}
