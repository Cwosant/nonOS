//! sends a notification to the user

use std::path::Path;

use clap::Args;
use eyre::Result;

/// Notify the user about what
/// TODO : add a --display option to just tell the user what version they are
/// running
#[derive(Debug, Clone, Args)]
pub struct Notify {}

impl Notify {
    pub fn notify(&self, directory:&Path, dry_run:bool) -> Result<()> {
        // TODO : fetch all sources and get their versions and last notify
        // statuses. NOTE : in parallel ideally.
        // TODO : notify accordingly
        Ok(())
    }
}
