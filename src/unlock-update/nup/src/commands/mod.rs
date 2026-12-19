//! centralize all commands
mod install;
mod notify;
mod update;

use clap::Subcommand;
use eyre::Result;
use std::path::Path;

use {install::Install, notify::Notify, update::Update};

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
    pub fn run(&self, directory: &Path, dry_run: bool) -> Result<()> {
        // run subcommand
        match self {
            Command::Install(x) => x.install(directory, dry_run)?,
            Command::Update(x) => x.update(directory, dry_run)?,
            Command::Notify(x) => x.notify(directory, dry_run)?,
        }
        // no errors
        Ok(())
    }
}
