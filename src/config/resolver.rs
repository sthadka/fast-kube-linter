//! Configuration resolver
//!
//! This module handles resolving the final set of checks to run based on:
//! - Default checks (if enabled)
//! - Config file settings (addAllBuiltIn, include, exclude)
//! - Custom checks from config

use crate::config::Config;
use crate::registry::CheckRegistry;
use anyhow::Result;

/// Default checks that are enabled when doNotAutoAddDefaults is false
pub const DEFAULT_CHECKS: &[&str] = &[
    "no-privileged-containers",
    "no-read-only-root-filesystem",
    "no-latest-image",
    "no-privilege-escalation",
    "run-as-non-root",
    "no-unsafe-proc-mount",
    "liveness-probe",
    "readiness-probe",
    "cpu-requirements",
    "memory-requirements",
    "image-pull-policy-always",
    "no-host-ipc",
    "no-host-network",
    "no-host-pid",
    "no-host-mounts",
    "no-writable-host-mount",
    "no-automount-service-account-token",
    "no-deprecated-service-account-field",
    "minimum-three-replicas",
    "namespace-required",
    "anti-affinity-required",
    "no-high-dns-ndots",
    "no-unsafe-sysctls",
    "restart-policy-always",
    "priority-class-required",
    "node-affinity-required",
    "no-duplicate-env-vars",
];

/// Resolve the set of checks to run based on configuration
///
/// # Arguments
///
/// * `config` - The loaded configuration
/// * `registry` - The check registry to load checks into
///
/// # Returns
///
/// A list of check names that should be run
pub fn resolve_checks(
    config: &Config,
    registry: &mut CheckRegistry,
) -> Result<Vec<String>> {
    let mut enabled_checks = Vec::new();

    // Step 1: Determine base set of checks
    if !config.checks.do_not_auto_add_defaults {
        // Add default checks
        enabled_checks.extend(DEFAULT_CHECKS.iter().map(|s| s.to_string()));
    }

    // Step 2: If include list is specified, use only those
    if !config.checks.include.is_empty() {
        enabled_checks = config.checks.include.clone();
    } else if config.checks.add_all_built_in {
        // If no include list and addAllBuiltIn is true, we need to get all built-in checks
        // For now, this means all templates that are registered
        // This is a placeholder - in practice, we'd enumerate all available templates
    }

    // Step 3: Apply exclusions
    if !config.checks.exclude.is_empty() {
        enabled_checks.retain(|name| !config.checks.exclude.contains(name));
    }

    // Step 4: Register custom checks from config
    for custom_check in &config.custom_checks {
        registry.register(custom_check.clone())?;
        enabled_checks.push(custom_check.name.clone());
    }

    // Step 5: Validate all enabled checks exist
    // We can't do this here since we don't have access to the full registry yet
    // The caller will need to validate

    Ok(enabled_checks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ChecksConfig;

    #[test]
    fn test_default_checks_enabled() {
        let config = Config::default();
        let mut registry = CheckRegistry::new();

        let checks = resolve_checks(&config, &mut registry).unwrap();

        // Should have all default checks
        assert_eq!(checks.len(), DEFAULT_CHECKS.len());
        assert!(checks.contains(&"no-privileged-containers".to_string()));
    }

    #[test]
    fn test_do_not_auto_add_defaults() {
        let config = Config {
            custom_checks: Vec::new(),
            checks: ChecksConfig {
                add_all_built_in: true,
                do_not_auto_add_defaults: true,
                exclude: Vec::new(),
                include: Vec::new(),
                ignore_paths: Vec::new(),
            },
        };
        let mut registry = CheckRegistry::new();

        let checks = resolve_checks(&config, &mut registry).unwrap();

        // Should not have default checks
        assert_eq!(checks.len(), 0);
    }

    #[test]
    fn test_include_list() {
        let config = Config {
            custom_checks: Vec::new(),
            checks: ChecksConfig {
                add_all_built_in: true,
                do_not_auto_add_defaults: false,
                exclude: Vec::new(),
                include: vec!["check-a".to_string(), "check-b".to_string()],
                ignore_paths: Vec::new(),
            },
        };
        let mut registry = CheckRegistry::new();

        let checks = resolve_checks(&config, &mut registry).unwrap();

        // Should only have included checks
        assert_eq!(checks.len(), 2);
        assert!(checks.contains(&"check-a".to_string()));
        assert!(checks.contains(&"check-b".to_string()));
    }

    #[test]
    fn test_exclude_list() {
        let config = Config {
            custom_checks: Vec::new(),
            checks: ChecksConfig {
                add_all_built_in: true,
                do_not_auto_add_defaults: false,
                exclude: vec!["no-privileged-containers".to_string()],
                include: Vec::new(),
                ignore_paths: Vec::new(),
            },
        };
        let mut registry = CheckRegistry::new();

        let checks = resolve_checks(&config, &mut registry).unwrap();

        // Should have default checks minus excluded
        assert_eq!(checks.len(), DEFAULT_CHECKS.len() - 1);
        assert!(!checks.contains(&"no-privileged-containers".to_string()));
    }

    #[test]
    fn test_cli_override_include() {
        // Simulate: config file has include list, CLI overrides it
        let mut config = Config {
            custom_checks: Vec::new(),
            checks: ChecksConfig {
                add_all_built_in: true,
                do_not_auto_add_defaults: false,
                exclude: Vec::new(),
                include: vec!["check-a".to_string(), "check-b".to_string()],
                ignore_paths: Vec::new(),
            },
        };

        // CLI overrides with different include list
        config.merge_cli_overrides(
            Some(vec!["check-c".to_string(), "check-d".to_string()]),
            None,
            false,
            false,
            None,
        );

        let mut registry = CheckRegistry::new();
        let checks = resolve_checks(&config, &mut registry).unwrap();

        // Should only have CLI-specified checks
        assert_eq!(checks.len(), 2);
        assert!(checks.contains(&"check-c".to_string()));
        assert!(checks.contains(&"check-d".to_string()));
        assert!(!checks.contains(&"check-a".to_string()));
        assert!(!checks.contains(&"check-b".to_string()));
    }

    #[test]
    fn test_cli_override_exclude() {
        // Config file has exclude list
        let mut config = Config {
            custom_checks: Vec::new(),
            checks: ChecksConfig {
                add_all_built_in: true,
                do_not_auto_add_defaults: false,
                exclude: vec!["no-privileged-containers".to_string()],
                include: Vec::new(),
                ignore_paths: Vec::new(),
            },
        };

        // CLI overrides with different exclude list
        config.merge_cli_overrides(
            None,
            Some(vec!["no-latest-image".to_string()]),
            false,
            false,
            None,
        );

        let mut registry = CheckRegistry::new();
        let checks = resolve_checks(&config, &mut registry).unwrap();

        // Should exclude CLI-specified check, not config file check
        assert!(!checks.contains(&"no-latest-image".to_string()));
        assert!(checks.contains(&"no-privileged-containers".to_string()));
    }

    #[test]
    fn test_cli_override_do_not_auto_add_defaults() {
        // Config file has doNotAutoAddDefaults: false
        let mut config = Config::default();
        assert!(!config.checks.do_not_auto_add_defaults);

        // CLI sets --do-not-auto-add-defaults
        config.merge_cli_overrides(
            None,
            None,
            true,  // do_not_auto_add_defaults
            false,
            None,
        );

        let mut registry = CheckRegistry::new();
        let checks = resolve_checks(&config, &mut registry).unwrap();

        // Should not have default checks
        assert_eq!(checks.len(), 0);
    }
}
