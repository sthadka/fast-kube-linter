//! fast-kube-linter - A fast Kubernetes YAML linter written in Rust
//!
//! This is the main entry point for the CLI application.

use clap::{Parser, Subcommand};
use fast_kube_linter::cli;
use std::process;

/// A fast Kubernetes YAML linter
#[derive(Debug, Parser)]
#[command(name = "fast-kube-linter")]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

/// Available commands
#[derive(Debug, Subcommand)]
enum Commands {
    /// Lint Kubernetes YAML files
    Lint(cli::lint::LintArgs),

    /// Manage checks
    Checks(cli::checks::ChecksArgs),

    /// Manage templates
    Templates(cli::templates::TemplatesArgs),

    /// Show version information
    Version,
}

fn main() {
    let cli = Cli::parse();

    let exit_code = match cli.command {
        Some(Commands::Lint(args)) => match cli::lint::run_lint(&args) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("Error: {:#}", e);
                1
            }
        },
        Some(Commands::Checks(args)) => match cli::checks::run_checks(&args) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("Error: {:#}", e);
                1
            }
        },
        Some(Commands::Templates(args)) => match cli::templates::run_templates(&args) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("Error: {:#}", e);
                1
            }
        },
        Some(Commands::Version) => {
            println!("fast-kube-linter {}", env!("CARGO_PKG_VERSION"));
            0
        }
        None => {
            // No command specified, treat as lint with args from remaining
            // For now, just show help
            eprintln!("Use 'fast-kube-linter lint <paths>' to lint Kubernetes YAML files");
            eprintln!("Run 'fast-kube-linter --help' for more information");
            1
        }
    };

    process::exit(exit_code);
}
