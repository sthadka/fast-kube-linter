//! Check configuration types
//!
//! This module defines the types used for check definitions in YAML format.

use serde::{Deserialize, Serialize};

/// A check definition from configuration
///
/// Checks are defined in YAML and specify:
/// - Which template to use
/// - Parameters for the template
/// - Scope (which object kinds it applies to)
/// - Metadata (name, description, remediation)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    /// Unique name for this check
    pub name: String,

    /// Human-readable description
    pub description: String,

    /// Remediation advice for fixing violations
    pub remediation: String,

    /// Scope defining which object kinds this check applies to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<ObjectKindsDesc>,

    /// Template key to instantiate
    pub template: String,

    /// Parameters to pass to the template
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
}

/// Description of object kinds that a check applies to
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ObjectKindsDesc {
    /// List of object kind matchers
    ///
    /// These reference matcher names from the object_kinds registry
    /// (e.g., "DeploymentLike", "Pod", "Service")
    pub object_kinds: Vec<String>,
}

impl Check {
    /// Create a new check with minimal required fields
    pub fn new(
        name: impl Into<String>,
        template: impl Into<String>,
        description: impl Into<String>,
        remediation: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            remediation: remediation.into(),
            scope: None,
            template: template.into(),
            params: None,
        }
    }

    /// Set the scope (object kinds)
    pub fn with_scope(mut self, object_kinds: Vec<String>) -> Self {
        self.scope = Some(ObjectKindsDesc { object_kinds });
        self
    }

    /// Set the parameters
    pub fn with_params(mut self, params: serde_json::Value) -> Self {
        self.params = Some(params);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_deserialization() {
        let yaml = r#"
name: no-privileged-containers
description: Prohibits privileged containers
remediation: Set securityContext.privileged to false
scope:
  objectKinds:
    - DeploymentLike
template: privileged
"#;

        let check: Check = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(check.name, "no-privileged-containers");
        assert_eq!(check.template, "privileged");
        assert!(check.scope.is_some());
        assert_eq!(
            check.scope.unwrap().object_kinds,
            vec!["DeploymentLike"]
        );
        assert!(check.params.is_none());
    }

    #[test]
    fn test_check_with_params() {
        let yaml = r#"
name: no-latest-tag
description: Prohibits images with latest tag
remediation: Use explicit image tags
template: latest-tag
params:
  blockList:
    - ":latest$"
    - "^[^:]+$"
"#;

        let check: Check = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(check.name, "no-latest-tag");
        assert_eq!(check.template, "latest-tag");
        assert!(check.params.is_some());

        let params = check.params.unwrap();
        assert!(params.get("blockList").is_some());
    }

    #[test]
    fn test_check_builder() {
        let check = Check::new(
            "test-check",
            "test-template",
            "Test description",
            "Test remediation",
        )
        .with_scope(vec!["Pod".to_string()])
        .with_params(serde_json::json!({"key": "value"}));

        assert_eq!(check.name, "test-check");
        assert_eq!(check.template, "test-template");
        assert!(check.scope.is_some());
        assert!(check.params.is_some());
    }

    #[test]
    fn test_check_serialization_roundtrip() {
        let original = Check::new(
            "test",
            "template",
            "desc",
            "remedy",
        )
        .with_scope(vec!["DeploymentLike".to_string()]);

        let yaml = serde_yaml::to_string(&original).unwrap();
        let deserialized: Check = serde_yaml::from_str(&yaml).unwrap();

        assert_eq!(original, deserialized);
    }
}
