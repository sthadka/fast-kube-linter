//! Ignore annotations support
//!
//! This module provides functionality for checking if objects or checks should be
//! ignored based on annotations in the Kubernetes YAML.

use crate::k8s_types::ObjectMeta;

/// Annotation key prefix for ignoring checks
const IGNORE_PREFIX: &str = "ignore-check.kube-linter.io/";

/// Check if a specific check should be ignored for an object
///
/// Looks for annotations like:
/// - `ignore-check.kube-linter.io/check-name: "reason"`
/// - `ignore-check.kube-linter.io/all: "reason"`
pub fn is_check_ignored(metadata: &ObjectMeta, check_name: &str) -> bool {
    // Check for specific check ignore
    let specific_key = format!("{}{}", IGNORE_PREFIX, check_name);
    if metadata.annotations.contains_key(&specific_key) {
        return true;
    }

    // Check for global ignore
    let all_key = format!("{}all", IGNORE_PREFIX);
    metadata.annotations.contains_key(&all_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_ignore_annotations() {
        let metadata = ObjectMeta::new("test");
        assert!(!is_check_ignored(&metadata, "any-check"));
    }

    #[test]
    fn test_specific_check_ignored() {
        let mut metadata = ObjectMeta::new("test");
        metadata.annotations.insert(
            "ignore-check.kube-linter.io/no-privileged-containers".to_string(),
            "This is a test pod".to_string(),
        );

        assert!(is_check_ignored(&metadata, "no-privileged-containers"));
        assert!(!is_check_ignored(&metadata, "other-check"));
    }

    #[test]
    fn test_all_checks_ignored() {
        let mut metadata = ObjectMeta::new("test");
        metadata.annotations.insert(
            "ignore-check.kube-linter.io/all".to_string(),
            "Test deployment".to_string(),
        );

        assert!(is_check_ignored(&metadata, "any-check"));
        assert!(is_check_ignored(&metadata, "another-check"));
    }

    #[test]
    fn test_both_specific_and_all() {
        let mut metadata = ObjectMeta::new("test");
        metadata.annotations.insert(
            "ignore-check.kube-linter.io/check-one".to_string(),
            "Specific".to_string(),
        );
        metadata.annotations.insert(
            "ignore-check.kube-linter.io/all".to_string(),
            "All".to_string(),
        );

        assert!(is_check_ignored(&metadata, "check-one"));
        assert!(is_check_ignored(&metadata, "check-two"));
    }

    #[test]
    fn test_other_annotations_dont_interfere() {
        let mut metadata = ObjectMeta::new("test");
        metadata.annotations.insert(
            "some-other-annotation".to_string(),
            "value".to_string(),
        );
        metadata.annotations.insert(
            "app".to_string(),
            "myapp".to_string(),
        );

        assert!(!is_check_ignored(&metadata, "any-check"));
    }
}
