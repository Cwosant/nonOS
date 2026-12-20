/// support for the system.nix entrypoint
use eyre::Result;
use serde::Serialize;

use super::template::render_system_nix;

// default to embedded source
const SYSTEM_TEMPLATE:&str = include_str!("system.nix.j2");

/// Struct used as context for template
#[derive(Serialize)]
pub struct System {
    pub nixpkgs:String,
    pub nonos:String,
    pub config:String,
    pub special_args:String,
}

impl System {
    /// try to create from template
    pub fn try_as_string(&self) -> Result<String> {
        let target = "system.nix";
        let nix = render_system_nix(self, SYSTEM_TEMPLATE, target)?;
        // debug
        println!("{}", nix);
        Ok(nix)
    }
}
