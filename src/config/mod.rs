//! Configuration types
//!
//! This module defines types for check configuration and registry setup.

pub mod check;
pub mod resolver;

pub use check::{Check, ObjectKindsDesc};
pub use resolver::{resolve_checks, DEFAULT_CHECKS};

use anyhow::{Context as AnyhowContext, Result};
use figment::{Figment, providers::{Format, Yaml}};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    /// Custom checks defined in the config file
    #[serde(default)]
    pub custom_checks: Vec<Check>,

    /// Checks configuration
    #[serde(default)]
    pub checks: ChecksConfig,
}

/// Checks configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChecksConfig {
    /// Add all built-in checks
    #[serde(default = "default_true")]
    pub add_all_built_in: bool,

    /// Do not auto-add default checks
    #[serde(default)]
    pub do_not_auto_add_defaults: bool,

    /// Exclude these checks
    #[serde(default)]
    pub exclude: Vec<String>,

    /// Include only these checks (if specified, only these run)
    #[serde(default)]
    pub include: Vec<String>,

    /// Paths to ignore during linting
    #[serde(default)]
    pub ignore_paths: Vec<String>,
}

fn default_true() -> bool {
    true
}

impl Default for ChecksConfig {
    fn default() -> Self {
        Self {
            add_all_built_in: true,
            do_not_auto_add_defaults: false,
            exclude: Vec::new(),
            include: Vec::new(),
            ignore_paths: Vec::new(),
        }
    }
}

impl Config {
    /// Load configuration from a file
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self> {
        let config: Config = Figment::new()
            .merge(Yaml::file(path.as_ref()))
            .extract()
            .with_context(|| format!("Failed to load config from {}", path.as_ref().display()))?;
        Ok(config)
    }

    /// Load configuration with search order:
    /// 1. Explicit config path (if provided)
    /// 2. .kube-linter.yaml
    /// 3. .kube-linter.yml
    /// 4. Default config
    pub fn load(explicit_path: Option<impl AsRef<Path>>) -> Result<Self> {
        if let Some(path) = explicit_path {
            return Self::from_file(path);
        }

        // Try .kube-linter.yaml
        if Path::new(".kube-linter.yaml").exists() {
            return Self::from_file(".kube-linter.yaml");
        }

        // Try .kube-linter.yml
        if Path::new(".kube-linter.yml").exists() {
            return Self::from_file(".kube-linter.yml");
        }

        // Return default config
        Ok(Config::default())
    }

    /// Get list of check names to run based on config
    pub fn get_enabled_checks(&self) -> Option<Vec<String>> {
        // If include is specified, only run those checks
        if !self.checks.include.is_empty() {
            return Some(
                self.checks.include.iter()
                    .filter(|name| !self.checks.exclude.contains(name))
                    .cloned()
                    .collect()
            );
        }

        // If no include list, return None to run all (except excluded)
        None
    }

    /// Check if a check name should be excluded
    pub fn is_check_excluded(&self, check_name: &str) -> bool {
        self.checks.exclude.contains(&check_name.to_string())
    }

    /// Merge CLI flag overrides into this config
    /// CLI flags take precedence over config file settings
    pub fn merge_cli_overrides(
        &mut self,
        include: Option<Vec<String>>,
        exclude: Option<Vec<String>>,
        do_not_auto_add_defaults: bool,
        add_all_built_in: bool,
        ignore_paths: Option<Vec<String>>,
    ) {
        // Override include if provided via CLI
        if let Some(include) = include {
            if !include.is_empty() {
                self.checks.include = include;
            }
        }

        // Override exclude if provided via CLI
        if let Some(exclude) = exclude {
            if !exclude.is_empty() {
                self.checks.exclude = exclude;
            }
        }

        // Override ignore_paths if provided via CLI
        if let Some(ignore_paths) = ignore_paths {
            if !ignore_paths.is_empty() {
                self.checks.ignore_paths = ignore_paths;
            }
        }

        // Override do_not_auto_add_defaults if CLI flag is present
        // Note: This is a boolean flag, so if it's set via CLI, it's always true
        if do_not_auto_add_defaults {
            self.checks.do_not_auto_add_defaults = true;
        }

        // Override add_all_built_in if CLI flag is present
        if add_all_built_in {
            self.checks.add_all_built_in = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.checks.add_all_built_in);
        assert!(!config.checks.do_not_auto_add_defaults);
        assert!(config.custom_checks.is_empty());
    }

    #[test]
    fn test_load_config_from_file() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.yaml");

        let yaml = r#"
checks:
  addAllBuiltIn: false
  exclude:
    - no-latest-image
  ignorePaths:
    - test/*
"#;
        fs::write(&config_path, yaml).unwrap();

        let config = Config::from_file(&config_path).unwrap();
        assert!(!config.checks.add_all_built_in);
        assert_eq!(config.checks.exclude, vec!["no-latest-image"]);
        assert_eq!(config.checks.ignore_paths, vec!["test/*"]);
    }

    #[test]
    fn test_get_enabled_checks_with_include() {
        let config = Config {
            custom_checks: Vec::new(),
            checks: ChecksConfig {
                add_all_built_in: true,
                do_not_auto_add_defaults: false,
                exclude: vec!["check-b".to_string()],
                include: vec!["check-a".to_string(), "check-b".to_string(), "check-c".to_string()],
                ignore_paths: Vec::new(),
            },
        };

        let enabled = config.get_enabled_checks().unwrap();
        assert_eq!(enabled, vec!["check-a", "check-c"]);
    }

    #[test]
    fn test_is_check_excluded() {
        let config = Config {
            custom_checks: Vec::new(),
            checks: ChecksConfig {
                add_all_built_in: true,
                do_not_auto_add_defaults: false,
                exclude: vec!["no-latest-image".to_string()],
                include: Vec::new(),
                ignore_paths: Vec::new(),
            },
        };

        assert!(config.is_check_excluded("no-latest-image"));
        assert!(!config.is_check_excluded("run-as-non-root"));
    }

    #[test]
    fn test_merge_cli_overrides_include() {
        let mut config = Config::default();
        config.checks.include = vec!["check-a".to_string()];

        config.merge_cli_overrides(
            Some(vec!["check-b".to_string(), "check-c".to_string()]),
            None,
            false,
            false,
            None,
        );

        // CLI should override config file
        assert_eq!(config.checks.include, vec!["check-b", "check-c"]);
    }

    #[test]
    fn test_merge_cli_overrides_exclude() {
        let mut config = Config::default();
        config.checks.exclude = vec!["check-a".to_string()];

        config.merge_cli_overrides(
            None,
            Some(vec!["check-b".to_string()]),
            false,
            false,
            None,
        );

        // CLI should override config file
        assert_eq!(config.checks.exclude, vec!["check-b"]);
    }

    #[test]
    fn test_merge_cli_overrides_flags() {
        let mut config = Config::default();
        config.checks.do_not_auto_add_defaults = false;
        config.checks.add_all_built_in = false;

        config.merge_cli_overrides(
            None,
            None,
            true,  // do_not_auto_add_defaults
            true,  // add_all_built_in
            None,
        );

        assert!(config.checks.do_not_auto_add_defaults);
        assert!(config.checks.add_all_built_in);
    }

    #[test]
    fn test_merge_cli_overrides_empty_lists_ignored() {
        let mut config = Config::default();
        config.checks.include = vec!["check-a".to_string()];
        config.checks.exclude = vec!["check-b".to_string()];

        // Empty CLI lists should not override config
        config.merge_cli_overrides(
            Some(Vec::new()),
            Some(Vec::new()),
            false,
            false,
            None,
        );

        // Original values should remain
        assert_eq!(config.checks.include, vec!["check-a"]);
        assert_eq!(config.checks.exclude, vec!["check-b"]);
    }

    #[test]
    fn test_merge_cli_overrides_precedence() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.yaml");

        let yaml = r#"
checks:
  include:
    - check-from-file
  exclude:
    - exclude-from-file
  doNotAutoAddDefaults: false
"#;
        fs::write(&config_path, yaml).unwrap();

        let mut config = Config::from_file(&config_path).unwrap();

        // Verify file values loaded
        assert_eq!(config.checks.include, vec!["check-from-file"]);
        assert_eq!(config.checks.exclude, vec!["exclude-from-file"]);
        assert!(!config.checks.do_not_auto_add_defaults);

        // Apply CLI overrides
        config.merge_cli_overrides(
            Some(vec!["check-from-cli".to_string()]),
            Some(vec!["exclude-from-cli".to_string()]),
            true,
            false,
            None,
        );

        // CLI should override file
        assert_eq!(config.checks.include, vec!["check-from-cli"]);
        assert_eq!(config.checks.exclude, vec!["exclude-from-cli"]);
        assert!(config.checks.do_not_auto_add_defaults);
    }
}
