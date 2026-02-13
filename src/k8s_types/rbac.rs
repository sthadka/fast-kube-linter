//! RBAC-related Kubernetes types
//!
//! This module defines types for Role-Based Access Control resources.

use serde::{Deserialize, Serialize};

/// RBAC Role/ClusterRole specification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RbacRoleSpec {
    /// List of rules
    #[serde(default)]
    pub rules: Vec<PolicyRule>,
}

/// Policy rule for RBAC
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PolicyRule {
    /// API groups (empty string for core API)
    #[serde(default)]
    pub api_groups: Vec<String>,

    /// Resources
    #[serde(default)]
    pub resources: Vec<String>,

    /// Resource names
    #[serde(default)]
    pub resource_names: Vec<String>,

    /// Verbs (get, list, watch, create, update, patch, delete)
    #[serde(default)]
    pub verbs: Vec<String>,

    /// Non-resource URLs
    #[serde(default, rename = "nonResourceURLs")]
    pub non_resource_ur_ls: Vec<String>,
}

/// RBAC RoleBinding/ClusterRoleBinding specification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RbacBindingSpec {
    /// List of subjects
    #[serde(default)]
    pub subjects: Vec<Subject>,

    /// Reference to the role
    pub role_ref: RoleRef,
}

/// Subject for RBAC binding
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Subject {
    /// Kind (User, Group, ServiceAccount)
    pub kind: String,

    /// Name of the subject
    pub name: String,

    /// Namespace (for ServiceAccount)
    pub namespace: Option<String>,

    /// API group
    pub api_group: Option<String>,
}

/// Role reference for RBAC binding
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RoleRef {
    /// API group
    pub api_group: String,

    /// Kind (Role or ClusterRole)
    pub kind: String,

    /// Name of the role
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rbac_role_spec_deserialization() {
        let yaml = r#"
rules:
  - apiGroups: [""]
    resources: ["pods"]
    verbs: ["get", "list", "watch"]
  - apiGroups: ["apps"]
    resources: ["deployments"]
    verbs: ["get", "list", "create", "update"]
"#;
        let spec: RbacRoleSpec = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(spec.rules.len(), 2);
        assert_eq!(spec.rules[0].resources, vec!["pods"]);
        assert_eq!(spec.rules[0].verbs, vec!["get", "list", "watch"]);
        assert_eq!(spec.rules[1].api_groups, vec!["apps"]);
    }

    #[test]
    fn test_rbac_binding_spec_deserialization() {
        let yaml = r#"
subjects:
  - kind: ServiceAccount
    name: my-service-account
    namespace: default
roleRef:
  apiGroup: rbac.authorization.k8s.io
  kind: Role
  name: my-role
"#;
        let spec: RbacBindingSpec = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(spec.subjects.len(), 1);
        assert_eq!(spec.subjects[0].kind, "ServiceAccount");
        assert_eq!(spec.subjects[0].name, "my-service-account");
        assert_eq!(spec.role_ref.kind, "Role");
        assert_eq!(spec.role_ref.name, "my-role");
    }

    #[test]
    fn test_policy_rule_with_non_resource_urls() {
        let yaml = r#"
verbs: ["get"]
nonResourceURLs: ["/healthz", "/metrics"]
"#;
        let rule: PolicyRule = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(rule.verbs, vec!["get"]);
        assert_eq!(rule.non_resource_ur_ls, vec!["/healthz", "/metrics"]);
    }
}
