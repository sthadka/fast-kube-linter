//! Template registry and registration
//!
//! This module provides a registry for check templates, using the inventory
//! crate for compile-time registration.
//!
//! Templates register themselves using the `register_template!` macro or by
//! submitting a `TemplateRegistration` directly.
//!
//! # Example
//!
//! ```
//! use fast_kube_linter::templates::{register_template, TemplateRegistration};
//! use fast_kube_linter::check::Template;
//!
//! fn my_template() -> Template {
//!     // ... create template
//!     # Template::new("test", "Test", "A test").build(
//!     #     |_| Ok(Box::new(())),
//!     #     |_| Ok(Box::new(|_, _| Vec::new()))
//!     # )
//! }
//!
//! register_template!(my_template);
//! ```

pub mod util;

// Template implementations
mod privileged;
mod read_only_root_fs;
mod latest_tag;
mod privilege_escalation;
mod run_as_non_root;
mod unsafe_proc_mount;
mod liveness_probe;
mod readiness_probe;
mod cpu_requirements;
mod memory_requirements;
mod image_pull_policy;
mod host_ipc;
mod host_network;
mod host_pid;
mod host_mounts;
mod writable_host_mount;
mod service_account;
mod deprecated_service_account;
mod minimum_replicas;
mod namespace_required;
mod anti_affinity;
mod dns_config_options;
mod sysctl;
mod restart_policy;
mod priority_class;
mod node_affinity;
mod env_var;
mod env_var_value_from;
mod read_secret;
mod duplicate_env_var;
mod required_label;
mod required_annotation;
mod forbidden_annotation;
mod container_capabilities;
mod disallowed_gvk;
mod dangling_service;
mod dangling_hpa;
mod dangling_ingress;
mod dangling_networkpolicy;
mod dangling_networkpolicypeer;
mod dangling_servicemonitor;
mod mismatching_selector;
mod non_existent_service_account;
mod non_isolated_pod;
mod cluster_admin_role_binding;
mod access_to_resources;
mod wildcard_in_rules;
mod pdb_max_unavailable;
mod pdb_min_available;
mod pdb_unhealthy_pod_eviction_policy;
mod hpa_replicas;
mod target_port;
mod ports;
mod privileged_ports;
mod probe_port;
mod update_config;
mod service_type;
mod volume_claim_templates;
mod job_ttl_seconds;
mod sorted_keys;

use crate::check::Template;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Registration entry for templates
///
/// This struct is used with the inventory crate to allow static
/// registration of templates at compile time.
pub struct TemplateRegistration {
    /// Factory function to create the template
    pub template: fn() -> Template,
}

// Collect all registered templates
inventory::collect!(TemplateRegistration);

/// Global registry of templates
static TEMPLATE_REGISTRY: OnceLock<HashMap<String, Template>> = OnceLock::new();

/// Initialize the template registry from inventory
fn init_registry() -> HashMap<String, Template> {
    let mut registry = HashMap::new();

    for registration in inventory::iter::<TemplateRegistration> {
        let template = (registration.template)();
        registry.insert(template.key.clone(), template);
    }

    registry
}

/// Get the global template registry
fn registry() -> &'static HashMap<String, Template> {
    TEMPLATE_REGISTRY.get_or_init(init_registry)
}

/// Get a template by key
///
/// Returns None if no template with the given key is registered.
///
/// # Example
///
/// ```
/// use fast_kube_linter::templates::get_template;
///
/// if let Some(template) = get_template("required-label") {
///     // Use the template
/// }
/// ```
pub fn get_template(key: &str) -> Option<&'static Template> {
    registry().get(key)
}

/// List all registered template keys
pub fn list_templates() -> Vec<&'static str> {
    registry().keys().map(|s| s.as_str()).collect()
}

/// Check if a template is registered
pub fn has_template(key: &str) -> bool {
    registry().contains_key(key)
}

/// Macro to register a template
///
/// This is a convenience macro for submitting a TemplateRegistration
/// to the inventory.
///
/// # Example
///
/// ```
/// use fast_kube_linter::templates::register_template;
/// use fast_kube_linter::check::Template;
///
/// fn my_template() -> Template {
///     Template::new("my-check", "My Check", "Checks something")
///         .supports("DeploymentLike")
///         .build(
///             |_params| Ok(Box::new(())),
///             |_parsed| Ok(Box::new(|_ctx, _obj| Vec::new()))
///         )
/// }
///
/// register_template!(my_template);
/// ```
#[macro_export]
macro_rules! register_template {
    ($template_fn:expr) => {
        inventory::submit! {
            $crate::templates::TemplateRegistration {
                template: $template_fn,
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::{ParamType, ParameterDesc};
    use serde_json::Value;
    use std::any::Any;

    // Test template function
    fn test_template() -> Template {
        fn parse(_params: Value) -> anyhow::Result<Box<dyn Any>> {
            Ok(Box::new(()))
        }

        fn instantiate(_parsed: Box<dyn Any>) -> anyhow::Result<crate::check::CheckFn> {
            Ok(Box::new(|_ctx, _obj| Vec::new()))
        }

        Template::new("test-template-key", "Test Template", "A template for testing")
            .supports("DeploymentLike")
            .parameter(ParameterDesc::required(
                "testParam",
                ParamType::String,
                "A test parameter",
            ))
            .build(parse, instantiate)
    }

    // Register the test template
    register_template!(test_template);

    #[test]
    fn test_registry_initialized() {
        // Just accessing the registry should initialize it
        let templates = list_templates();
        // We should have at least our test template
        assert!(!templates.is_empty());
    }

    #[test]
    fn test_get_template() {
        // Test that we can get the test template
        let template = get_template("test-template-key");
        assert!(template.is_some());

        let template = template.unwrap();
        assert_eq!(template.key, "test-template-key");
        assert_eq!(template.human_name, "Test Template");
        assert_eq!(template.supported_object_kinds, vec!["DeploymentLike"]);

        // Test non-existent template
        assert!(get_template("non-existent").is_none());
    }

    #[test]
    fn test_has_template() {
        assert!(has_template("test-template-key"));
        assert!(!has_template("non-existent"));
    }

    #[test]
    fn test_list_templates() {
        let templates = list_templates();
        assert!(templates.contains(&"test-template-key"));
    }
}
