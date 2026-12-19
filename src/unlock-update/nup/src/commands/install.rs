//! generate the pins, copy the `system.nix` file

use crate::prefixed_env;

/// Generate the pin and the system.nix file
/// based on a nonOS config
/// TODO : add a --dry-run option for tests
#[derive(Debug, Clone, Args)]
struct Install {
        /// what source to use
        #[arg(env = prefixed_env!("CONFIG_URL"))]
        configUrl: String,
        /// the url to use for nonOS (and pass to nurl-channel)
        #[arg(env = prefixed_env!("NONOS_REVISION"))]
        nonOS: String,
        /// the url to use for nixpkgs (and pass to nurl-channel)
        /// TODO : defaults to latest channel
        #[arg(env = prefixed_env!("NONOS_REVISION"))]
        nixpkgs: Option<String>,
        /// path to a template `system.nix`
        /// TODO : provide a default in the package
        #[arg(env = prefixed_env!("SYSTEM_TEMPLATE"))]
        template: String,
    }

}

impl Install {

    /// generate the system.nix file from a template
    fn generate_nix(&self) -> Result<()> {
        // TODO
    }

    /// generate the fetchers with nurl-channel
    fn generate_fetchers(&self) -> Result<()> {
        // TODO
    }

    pub fn install(&self) -> Result<()> {
        // TODO : run in parallel :
        self.generate_nix()?;
        self.generate_fetchers()?;
        // TODO
        //      run nixos-rebuild with the correct arguments
    }
}
