//! Object kind matching and registration
//!
//! This module provides a flexible system for matching Kubernetes object types
//! based on their GVK (Group/Version/Kind). Matchers are registered statically
//! using the inventory crate.
//!
//! # Example
//!
//! ```
//! use fast_kube_linter::object_kinds::{get_matcher, Matcher};
//! use fast_kube_linter::k8s_types::GroupVersionKind;
//!
//! let gvk = GroupVersionKind::new("apps", "v1", "Deployment");
//!
//! // Get a specific matcher
//! if let Some(matcher) = get_matcher("DeploymentLike") {
//!     assert!(matcher.matches(&gvk));
//! }
//! ```

pub mod specific;

use crate::k8s_types::GroupVersionKind;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Trait for matching Kubernetes object types
///
/// Matchers determine whether a given GVK (Group/Version/Kind) matches
/// a specific category or type. This allows checks to specify which
/// object types they apply to.
pub trait Matcher: Send + Sync {
    /// Check if this matcher matches the given GVK
    fn matches(&self, gvk: &GroupVersionKind) -> bool;

    /// Get a human-readable name for this matcher
    fn name(&self) -> &'static str;

    /// Get a description of what this matcher matches
    fn description(&self) -> &'static str {
        ""
    }
}

/// Registration entry for object kind matchers
///
/// This struct is used with the inventory crate to allow static
/// registration of matchers at compile time.
pub struct ObjectKindRegistration {
    /// Unique name for this matcher (e.g., "DeploymentLike", "Pod")
    pub name: &'static str,

    /// Factory function to create the matcher
    pub matcher: fn() -> Box<dyn Matcher>,
}

// Collect all registered matchers
inventory::collect!(ObjectKindRegistration);

/// Global registry of matchers
static MATCHER_REGISTRY: OnceLock<HashMap<String, Box<dyn Matcher>>> = OnceLock::new();

/// Initialize the matcher registry from inventory
fn init_registry() -> HashMap<String, Box<dyn Matcher>> {
    let mut registry = HashMap::new();

    for registration in inventory::iter::<ObjectKindRegistration> {
        let matcher = (registration.matcher)();
        registry.insert(registration.name.to_string(), matcher);
    }

    registry
}

/// Get the global matcher registry
fn registry() -> &'static HashMap<String, Box<dyn Matcher>> {
    MATCHER_REGISTRY.get_or_init(init_registry)
}

/// Get a matcher by name
///
/// Returns None if no matcher with the given name is registered.
///
/// # Example
///
/// ```
/// use fast_kube_linter::object_kinds::get_matcher;
///
/// if let Some(matcher) = get_matcher("Pod") {
///     // Use the matcher
/// }
/// ```
pub fn get_matcher(name: &str) -> Option<&'static Box<dyn Matcher>> {
    registry().get(name)
}

/// List all registered matcher names
pub fn list_matchers() -> Vec<&'static str> {
    registry().keys().map(|s| s.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_initialized() {
        // Just accessing the registry should initialize it
        let matchers = list_matchers();
        // We should have at least the basic matchers registered
        assert!(!matchers.is_empty());
    }

    #[test]
    fn test_get_matcher() {
        // Test that we can get matchers by name
        assert!(get_matcher("Any").is_some());
        assert!(get_matcher("DeploymentLike").is_some());
        assert!(get_matcher("Pod").is_some());
        assert!(get_matcher("Deployment").is_some());

        // Test non-existent matcher
        assert!(get_matcher("NonExistent").is_none());
    }
}
