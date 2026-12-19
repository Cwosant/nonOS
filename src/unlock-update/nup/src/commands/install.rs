//! generate the pins, copy the `system.nix` file

use std::fs;
use std::path::{Path, PathBuf};
use eyre::Result;
use clap::Args;
use nurl_channel::{Entry, Manifest};
use crate::prefixed_env;

// default to unstable channel
const DEFAULT_NIXPKGS: &str = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz";

/// Generate the pin and the system.nix file
/// based on a nonOS config
#[derive(Debug, Clone, Args)]
pub struct Install {
    /// what source to use
    #[arg(env = prefixed_env!("CONFIG_URL"))]
    config_url: String,
    /// the url to use for nonOS (and pass to nurl-channel)
    #[arg(env = prefixed_env!("NONOS_REVISION"))]
    non_os: String,
    /// the url to use for nixpkgs (and pass to nurl-channel)
    #[arg(env = prefixed_env!("NIXPKGS_REVISION"))]
    nixpkgs: Option<String>,
    /// path to a template `system.nix`
    #[arg(env = prefixed_env!("SYSTEM_TEMPLATE"))]
    template: PathBuf,
}

impl Install {
    /// create an iteratable of all the sources to pin
    /// TODO : add the ability to pin other sources
    fn sources(&self) -> (&str, &str) {
        match self.nixpkgs {
            Some(ref x) => (&x, &self.non_os),
            None => (DEFAULT_NIXPKGS, &self.non_os),
        }
    }

    /// get/copy/generate the system.nix file from its path
    #[must_use]
    fn system_nix_template(&self) -> Result<String> {
        let result = fs::read_to_string(&self.template)?;
        Ok(result)
    }

    /// generate the fetchers with nurl-channel
    fn generate_fetchers(&self, dir: &Path, dry_run : bool) -> Result<()> {
        let manifest = Manifest::load_or_new(dir);
        // TODO :
        let entries = self.sources();
        // manifest.insert()
        if !dry_run {
            manifest.save()?;
        }
        Ok(())
    }

    pub fn install(&self, directory: &Path, dry_run: bool) -> Result<()> {
        // TODO : run in parallel :
        let template = self.system_nix_template()?;
        self.generate_fetchers(directory, dry_run)?;
        // TODO
        //      run nixos-rebuild with the correct arguments
        Ok(())
    }
}
