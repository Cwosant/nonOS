//! generate the pins, copy the `system.nix` file

use std::fs;
use std::path::{Path, PathBuf};

use clap::Args;
use eyre::Result;
use nurl_channel::{Entry, Manifest, Output};

use crate::nixos::{System, nixos_rebuild};
use crate::prefixed_env;

// default to unstable channel
const DEFAULT_NIXPKGS:&str = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz";
// default to our Github repo
const DEFAULT_NONOS:&str = "https://github.com/Cwosant/nonOS.git";

/// Generate the pin and the system.nix file
/// based on a nonOS config
#[derive(Debug, Clone, Args)]
pub struct Install {
    /// what source to use
    #[arg(env = prefixed_env!("CONFIG_URL"))]
    config_url:String,
    /// the url to use for nonOS (and pass to nurl-channel)
    #[arg(env = prefixed_env!("NONOS_URL"))]
    nonos:Option<String>,
    /// the url to use for nixpkgs (and pass to nurl-channel)
    #[arg(env = prefixed_env!("NIXPKGS_URL"))]
    nixpkgs:Option<String>,
    /// path to a template `system.nix`
    #[arg(env = prefixed_env!("SYSTEM_TEMPLATE"))]
    template:Option<PathBuf>,
}

impl Install {
    /// get/copy/generate the system.nix file from its path
    #[must_use]
    fn system_nix_template(&self) -> Result<String> {
        let template = match self.template {
            Some(ref x) => fs::read_to_string(&x)?,
            None => {
                let system = System {
                    nixpkgs:"./nixpkgs.nix".to_string(),
                    nonos:"./nonOS.nix".to_string(),
                    config:"./configuration.nix".to_string(),
                    special_args:"{}".to_string(),
                };
                system.try_as_string()?
            }
        };
        Ok(template)
    }

    /// generate the fetchers with nurl-channel
    fn generate_fetchers(&self, dir:&Path, dry_run:bool) -> Result<()> {
        let mut manifest = Manifest::load_or_new(dir);
        let nixpkgs = Entry::try_from_url(
            "nixpkgs",
            self.nixpkgs
                .clone()
                .unwrap_or(DEFAULT_NIXPKGS.to_string())
                .as_str(),
            Some(Output::new(
                dir.join("nixpkgs.nix"),
                true, /* use builtins */
            )),
        )?;
        let nonos = Entry::try_from_git(
            "nonOS",
            self.nonos
                .clone()
                .unwrap_or(DEFAULT_NONOS.to_string())
                .as_str(),
            None, /* branch : Option<&str> */
            None,
        )?;
        let entries = vec![nixpkgs, nonos];
        let inserted = manifest.insert(entries.into())?;
        if !dry_run {
            manifest.save()?;
        }
        Ok(())
    }

    pub fn install(&self, directory:&Path, dry_run:bool) -> Result<()> {
        // TODO : run in parallel :
        let template = self.system_nix_template()?;
        self.generate_fetchers(directory, dry_run)?;
        // TODO
        //      run nixos-rebuild with the correct arguments
        Ok(())
    }
}
