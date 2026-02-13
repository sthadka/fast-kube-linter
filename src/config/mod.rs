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
}
