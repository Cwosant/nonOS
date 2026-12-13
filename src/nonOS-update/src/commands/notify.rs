//! sends a notification to the user

use crate::prefixed_env;

/// Notify the user about what
/// TODO : add a --display option to just tell the user what version they are running
#[derive(Debug, Clone, Args)]
struct Notify {
}

impl Notify {


    pub fn notify(&self) -> Result<()> {
        // TODO : fetch all sources and get their versions and last notify statuses.
        // NOTE : in parallel ideally.
        // TODO : notify accordingly
    }
}
