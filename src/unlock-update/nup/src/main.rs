//! main entrypoint
// development, we'll fix warnings later
#![allow(warnings)]

mod commands;
mod envvars;
mod nixos;

use crate::commands::Command;
use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

/// the actual CLI arguments
#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    /// where to do it
    #[arg(short = 'c', long = "config", env = prefixed_env!("CONFIG_DIR"))]
    pub dir: PathBuf,
    /// what to do exactly
    #[command(subcommand)]
    pub command: Command,
    #[arg(short = 'n', long = "dry-run")]
    pub dry_run: bool,
}

/// NOT unsafe actually
/// only the libc binding makes it look unsafe
fn is_admin() -> bool {
    unsafe { libc::geteuid() == 0 }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    // we dry run if we can't modify the system
    let dry_run = cli.dry_run || !is_admin();
    if dry_run != cli.dry_run {
        eprintln!("warning: defaulting to dry-run. re-run as system administrator.");
    }
    match cli.command.run(cli.dir.as_path(), dry_run) {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
