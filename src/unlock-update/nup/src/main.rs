//! main entrypoint
mod commands;
mod envvars;

use std::path::PathBuf;
use std::process::ExitCode;
use clap::Parser;
use crate::commands::Command;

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

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command.run(cli.dir.as_path()) {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
