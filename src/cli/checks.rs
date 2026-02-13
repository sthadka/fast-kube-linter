//! Checks CLI subcommand

use crate::builtinchecks;
use anyhow::Result;
use clap::Args;

#[derive(Debug, Args)]
pub struct ChecksArgs {
    #[command(subcommand)]
    pub command: ChecksCommand,
}

#[derive(Debug, clap::Subcommand)]
pub enum ChecksCommand {
    /// List all available checks
    List,
}

pub fn run_checks(args: &ChecksArgs) -> Result<i32> {
    match &args.command {
        ChecksCommand::List => list_checks(),
    }
}

fn list_checks() -> Result<i32> {
    let checks = builtinchecks::get_builtin_checks()?;

    println!("Available Checks:\n");
    println!("{:<40} {}", "NAME", "DESCRIPTION");
    println!("{}", "-".repeat(80));

    for check in &checks {
        println!("{:<40} {}", check.name, check.description);
    }

    println!("\nTotal: {} checks", checks.len());

    Ok(0)
}
