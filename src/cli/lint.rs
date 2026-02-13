//! Lint command implementation
//!
//! This module implements the main lint command for checking Kubernetes YAML files.

use crate::builtinchecks;
use crate::cli::output::{default_formatter, ColorMode};
use crate::config::{self, Config};
use crate::context::loader::{create_contexts, LoadWarning};
use crate::context::LintContext;
use crate::registry::CheckRegistry;
use crate::run;
use anyhow::{Context as AnyhowContext, Result};
use clap::Args;

/// Arguments for the lint command
#[derive(Debug, Args)]
pub struct LintArgs {
    /// Paths to Kubernetes YAML files or directories to lint
    #[arg(required = true)]
    pub paths: Vec<String>,

    /// Path to configuration file (not implemented yet)
    #[arg(long)]
    pub config: Option<String>,

    /// Output format (only 'plain' supported for now)
    #[arg(long, default_value = "plain")]
    pub format: String,

    /// Enable verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Fail if no objects are found to lint
    #[arg(long)]
    pub fail_if_no_objects_found: bool,

    /// Glob patterns for paths to include (not fully implemented)
    #[arg(long)]
    pub include: Option<Vec<String>>,

    /// Glob patterns for paths to exclude/ignore
    #[arg(long)]
    pub exclude: Option<Vec<String>>,

    /// Disable automatic inclusion of default checks (not implemented)
    #[arg(long)]
    pub do_not_auto_add_defaults: bool,

    /// Add all built-in checks (default behavior for now)
    #[arg(long)]
    pub add_all_built_in: bool,

    /// Color mode for output
    #[arg(long, value_enum, default_value = "auto")]
    pub color: ColorModeArg,
}

/// Color mode CLI argument
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum ColorModeArg {
    /// Always use colors
    Always,
    /// Never use colors
    Never,
    /// Auto-detect based on terminal
    Auto,
}

impl From<ColorModeArg> for ColorMode {
    fn from(arg: ColorModeArg) -> Self {
        match arg {
            ColorModeArg::Always => ColorMode::Always,
            ColorModeArg::Never => ColorMode::Never,
            ColorModeArg::Auto => ColorMode::Auto,
        }
    }
}

/// Execute the lint command
pub fn run_lint(args: &LintArgs) -> Result<i32> {
    // Load files
    let load_result = create_contexts(&args.paths, args.exclude.as_deref())
        .context("Failed to load files")?;

    // Print warnings
    for warning in &load_result.warnings {
        match warning {
            LoadWarning::HelmNotSupported(path) => {
                eprintln!(
                    "Warning: Helm chart detected at {} (not supported yet)",
                    path.display()
                );
            }
            LoadWarning::KustomizeNotSupported(path) => {
                eprintln!(
                    "Warning: Kustomize directory detected at {} (not supported yet)",
                    path.display()
                );
            }
        }
    }

    // Check if any objects were loaded
    let total_objects: usize = load_result
        .contexts
        .iter()
        .map(|ctx| ctx.objects().len())
        .sum();

    if total_objects == 0 {
        if args.fail_if_no_objects_found {
            anyhow::bail!("No Kubernetes objects found to lint");
        } else {
            if args.verbose {
                eprintln!("No Kubernetes objects found to lint");
            }
            return Ok(0);
        }
    }

    if args.verbose {
        eprintln!("Loaded {} Kubernetes object(s)", total_objects);
    }

    // Load configuration and merge CLI overrides
    let mut config = Config::load(args.config.as_ref())
        .context("Failed to load configuration")?;

    config.merge_cli_overrides(
        args.include.clone(),
        args.exclude.clone(),
        args.do_not_auto_add_defaults,
        args.add_all_built_in,
        None, // ignore_paths are handled separately in file loading
    );

    if args.verbose {
        eprintln!("Configuration loaded with {} custom check(s)", config.custom_checks.len());
    }

    // Create registry
    let mut registry = CheckRegistry::new();

    // Resolve which checks to run
    let enabled_check_names = config::resolve_checks(&config, &mut registry)
        .context("Failed to resolve checks")?;

    if args.verbose {
        eprintln!("Resolved {} check(s) to run", enabled_check_names.len());
    }

    // Register all built-in checks (we'll filter which ones to run)
    let all_builtin_checks = builtinchecks::get_builtin_checks()
        .context("Failed to load built-in checks")?;
    registry
        .register_all(all_builtin_checks)
        .context("Failed to register built-in checks")?;

    if args.verbose {
        eprintln!("Registered {} total check(s)", registry.checks().len());
    }

    // Run checks with the resolved check names
    let contexts: Vec<&dyn LintContext> = load_result
        .contexts
        .iter()
        .map(|c| c as &dyn LintContext)
        .collect();

    let lint_result = run::run(&contexts, &registry, Some(&enabled_check_names));

    // Format and print output
    let formatter = default_formatter();
    let color_mode = ColorMode::from(args.color);
    formatter
        .format(&lint_result, &mut std::io::stdout(), color_mode)
        .context("Failed to format output")?;

    // Return exit code: 1 if diagnostics found, 0 otherwise
    if lint_result.has_diagnostics() {
        Ok(1)
    } else {
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_mode_conversion() {
        assert!(matches!(
            ColorMode::from(ColorModeArg::Always),
            ColorMode::Always
        ));
        assert!(matches!(
            ColorMode::from(ColorModeArg::Never),
            ColorMode::Never
        ));
        assert!(matches!(
            ColorMode::from(ColorModeArg::Auto),
            ColorMode::Auto
        ));
    }
}
