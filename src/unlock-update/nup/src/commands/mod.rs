//! centralize all commands
mod install;
mod notify;
mod update;

use std::path::Path;
use clap::Subcommand;
use eyre::Result;

use {
    install::Install,
    notify::Notify,
    update::Update,
};

/// the different commands, as an enum for cli
#[derive(Debug, Clone, Subcommand)]
pub(crate) enum Command {
    /// install the pins
    Install(Install),
    /// Update the pins
    Update(Update),
    /// Notify
    Notify(Notify),
}


impl Command {
    /// pass argument to subcommand, this is just a switch
    pub fn run(&self, directory: &Path) -> Result<()> {
        // run subcommand
        match self {
            Command::Install(x) => x.install(directory)?,
            Command::Update(x)  => x.update(directory)?,
            Command::Notify(x)  => x.notify(directory)?,
        }
        // no errors
        Ok(())
    }
}
