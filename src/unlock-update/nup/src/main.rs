//! main entrypoint

// deps
use clap::parser;

// ours
use crate::{
    Install,
    Update,
    Notify,
};

/// the different commands, as an enum for cli
#[derive(Debug, Clone, Subcommand)]
pub enum Command {
    /// install the pins
    Install(Install),
    /// Update the pins
    Update(Update),
    /// Notify
    Notify(Notify),
}


/// the actual CLI arguments
#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    /// where to do it
    #[arg(short = 'c', env = prefixed_env!("CONFIG_DIR"))]
    pub dir: PathBuf,
    /// what to do exactly
    #[command(subcommand)]
    pub command: Command,
}

fn main() {
    let cli = Cli::parse();
    println!("Hello, world!");
}
