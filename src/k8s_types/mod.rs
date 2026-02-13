//! Kubernetes object types with hybrid representation
//!
//! This module implements the core object representation strategy for fast-kube-linter.
//! See docs/adr/001-hybrid-object-representation.md for design rationale.
//!
//! Key types:
//! - `KubeObject`: Main object representation combining metadata, raw JSON, and typed specs
//! - `TypedSpec`: Enum of check-oriented typed specs for known resource types
//! - `GroupVersionKind`: API group, version, and kind identifier
//! - `ObjectMeta`: Common metadata fields extracted from every object

pub mod containers;
pub mod workload;
pub mod typed_specs;
pub mod networking;
pub mod rbac;
pub mod policy;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Re-export commonly used types
pub use containers::{Container, SecurityContext, Resources};
pub use workload::{PodSpec, PodTemplateSpec};
pub use typed_specs::{DeploymentLikeSpec, LabelSelector};
pub use networking::{ServiceSpec, IngressSpec, NetworkPolicySpec};
pub use rbac::{RbacRoleSpec, RbacBindingSpec};
pub use policy::{HpaSpec, PdbSpec};

/// GroupVersionKind identifies a Kubernetes resource type.
///
/// For example:
/// - Deployment: { group: "apps", version: "v1", kind: "Deployment" }
/// - Pod: { group: "", version: "v1", kind: "Pod" }
/// - CustomResource: { group: "example.com", version: "v1", kind: "MyResource" }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupVersionKind {
    pub group: String,
    pub version: String,
    pub kind: String,
}

impl GroupVersionKind {
    /// Create a new GVK
    pub fn new(group: impl Into<String>, version: impl Into<String>, kind: impl Into<String>) -> Self {
        Self {
            group: group.into(),
            version: version.into(),
            kind: kind.into(),
        }
    }

    /// Parse from apiVersion and kind strings
    ///
    /// apiVersion format: "group/version" or just "version" for core resources
    pub fn from_api_version_kind(api_version: &str, kind: &str) -> Self {
        let (group, version) = if let Some((g, v)) = api_version.split_once('/') {
            (g.to_string(), v.to_string())
        } else {
            // Core API group (v1) has no group prefix
            (String::new(), api_version.to_string())
        };

        Self {
            group,
            version,
            kind: kind.to_string(),
        }
    }

    /// Check if this matches a specific group/kind (ignoring version)
    pub fn matches_group_kind(&self, group: &str, kind: &str) -> bool {
        self.group == group && self.kind == kind
    }
}

/// Common metadata extracted from every object during parsing.
///
/// This includes the fields that checks commonly inspect:
/// name, namespace, labels, and annotations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ObjectMeta {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    #[serde(default)]
    pub labels: HashMap<String, String>,
    #[serde(default)]
    pub annotations: HashMap<String, String>,
}

impl ObjectMeta {
    /// Create new object metadata with just a name
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            namespace: None,
            labels: HashMap::new(),
            annotations: HashMap::new(),
        }
    }

    /// Builder method to set namespace
    pub fn with_namespace(mut self, namespace: impl Into<String>) -> Self {
        self.namespace = Some(namespace.into());
        self
    }

    /// Builder method to add a label
    pub fn with_label(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.labels.insert(key.into(), value.into());
        self
    }

    /// Builder method to add an annotation
    pub fn with_annotation(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.annotations.insert(key.into(), value.into());
        self
    }
}

/// Primary object representation for fast-kube-linter.
///
/// Combines three sources of information:
/// 1. `gvk`: Always-available type identifier
/// 2. `metadata`: Always-available common metadata fields
/// 3. `raw`: Full unstructured JSON for fallback field access
/// 4. `typed`: Optionally-extracted typed spec for known resource types
///
/// This hybrid approach provides:
/// - Type safety for common fields (via typed)
/// - Flexibility for arbitrary field access (via raw)
/// - Zero-copy parsing where possible
/// - Natural support for CRDs and unknown types (typed = None)
#[derive(Debug, Clone)]
pub struct KubeObject {
    pub gvk: GroupVersionKind,
    pub metadata: ObjectMeta,
    /// Full unstructured data — fallback for checks needing arbitrary field access.
    pub raw: serde_json::Value,
    /// Typed spec data for known object categories. None for CRDs/unknown types.
    pub typed: Option<TypedSpec>,
}

impl KubeObject {
    /// Create a new KubeObject with just GVK, metadata, and raw data
    pub fn new(gvk: GroupVersionKind, metadata: ObjectMeta, raw: serde_json::Value) -> Self {
        Self {
            gvk,
            metadata,
            raw,
            typed: None,
        }
    }

    /// Create a new KubeObject with typed spec
    pub fn with_typed(
        gvk: GroupVersionKind,
        metadata: ObjectMeta,
        raw: serde_json::Value,
        typed: TypedSpec,
    ) -> Self {
        Self {
            gvk,
            metadata,
            raw,
            typed: Some(typed),
        }
    }
}

/// Check-oriented typed specs, grouped by what checks actually need.
///
/// This enum consolidates ~20 Kubernetes resource types into ~8 variants,
/// grouping resources that checks treat similarly.
///
/// For example, DeploymentLike covers:
/// - Deployment, DaemonSet, StatefulSet, ReplicaSet (from apps/*)
/// - Pod (from v1)
/// - ReplicationController (from v1)
///
/// Design: Instead of having 20+ enum variants (one per k8s type), we group
/// by what checks inspect. This reduces match arms from ~20 to ~8 and makes
/// adding new checks easier.
///
/// See docs/adr/001-hybrid-object-representation.md for full rationale.
#[derive(Debug, Clone)]
pub enum TypedSpec {
    /// Workloads with pod templates: Deployment, DaemonSet, StatefulSet, ReplicaSet, Pod, RC
    ///
    /// All these types have a pod spec (either directly or in a template) that
    /// container checks need to inspect.
    DeploymentLike(DeploymentLikeSpec),

    /// Service resources
    Service(ServiceSpec),

    /// HorizontalPodAutoscaler resources (all autoscaling API versions)
    Hpa(HpaSpec),

    /// PodDisruptionBudget resources
    Pdb(PdbSpec),

    /// RBAC Role and ClusterRole resources
    RbacRole(RbacRoleSpec),

    /// RBAC RoleBinding and ClusterRoleBinding resources
    RbacBinding(RbacBindingSpec),

    /// Ingress resources
    Ingress(IngressSpec),

    /// NetworkPolicy resources
    NetworkPolicy(NetworkPolicySpec),

    // Additional variants will be added in later tasks:
    // JobLike(JobLikeSpec),               // Job, CronJob
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gvk_from_api_version_kind() {
        // Test core API (no group)
        let gvk = GroupVersionKind::from_api_version_kind("v1", "Pod");
        assert_eq!(gvk.group, "");
        assert_eq!(gvk.version, "v1");
        assert_eq!(gvk.kind, "Pod");

        // Test with group
        let gvk = GroupVersionKind::from_api_version_kind("apps/v1", "Deployment");
        assert_eq!(gvk.group, "apps");
        assert_eq!(gvk.version, "v1");
        assert_eq!(gvk.kind, "Deployment");
    }

    #[test]
    fn test_gvk_matches() {
        let gvk = GroupVersionKind::new("apps", "v1", "Deployment");
        assert!(gvk.matches_group_kind("apps", "Deployment"));
        assert!(!gvk.matches_group_kind("apps", "StatefulSet"));
        assert!(!gvk.matches_group_kind("batch", "Deployment"));
    }

    #[test]
    fn test_object_meta_builder() {
        let meta = ObjectMeta::new("my-pod")
            .with_namespace("default")
            .with_label("app", "nginx")
            .with_annotation("version", "1.0");

        assert_eq!(meta.name, "my-pod");
        assert_eq!(meta.namespace, Some("default".to_string()));
        assert_eq!(meta.labels.get("app"), Some(&"nginx".to_string()));
        assert_eq!(meta.annotations.get("version"), Some(&"1.0".to_string()));
    }

    #[test]
    fn test_kube_object_creation() {
        let gvk = GroupVersionKind::new("", "v1", "Pod");
        let meta = ObjectMeta::new("test-pod");
        let raw = serde_json::json!({
            "apiVersion": "v1",
            "kind": "Pod",
            "metadata": {
                "name": "test-pod"
            }
        });

        let obj = KubeObject::new(gvk.clone(), meta.clone(), raw.clone());
        assert_eq!(obj.gvk, gvk);
        assert_eq!(obj.metadata, meta);
        assert!(obj.typed.is_none());

        // Test with typed spec
        let pod_template = PodTemplateSpec {
            metadata: None,
            spec: PodSpec {
                containers: Vec::new(),
                init_containers: Vec::new(),
                volumes: Vec::new(),
                restart_policy: None,
                service_account_name: None,
                service_account: None,
                host_network: false,
                host_pid: false,
                host_ipc: false,
                security_context: None,
                node_selector: std::collections::HashMap::new(),
                affinity: None,
                tolerations: Vec::new(),
                priority_class_name: None,
                dns_config: None,
            },
        };
        let typed = TypedSpec::DeploymentLike(DeploymentLikeSpec::new(pod_template));
        let obj_typed = KubeObject::with_typed(gvk.clone(), meta.clone(), raw.clone(), typed);
        assert!(obj_typed.typed.is_some());
    }
}
