//! Workload-related types (PodSpec, PodTemplateSpec, etc.)
//!
//! This module defines check-oriented structs for pod and workload specifications.

use super::containers::Container;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Pod template spec
///
/// Used in Deployments, StatefulSets, DaemonSets, Jobs, etc.
/// Contains metadata and the pod spec.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PodTemplateSpec {
    /// Pod metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<PodMetadata>,

    /// Pod specification
    pub spec: PodSpec,
}

/// Simplified pod metadata (subset of ObjectMeta)
///
/// We use a separate type here instead of ObjectMeta because pod template
/// metadata has slightly different semantics and fewer fields than object metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PodMetadata {
    /// Pod name (often generated from template)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// Labels
    #[serde(default)]
    pub labels: HashMap<String, String>,

    /// Annotations
    #[serde(default)]
    pub annotations: HashMap<String, String>,
}

/// Pod specification
///
/// Contains fields that checks commonly inspect. This is not a complete
/// representation of the Kubernetes PodSpec - only the fields we need.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PodSpec {
    /// Main containers
    #[serde(default)]
    pub containers: Vec<Container>,

    /// Init containers
    #[serde(default)]
    pub init_containers: Vec<Container>,

    /// Volumes
    #[serde(default)]
    pub volumes: Vec<Volume>,

    /// Restart policy (Always, OnFailure, Never)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restart_policy: Option<String>,

    /// Service account name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_account_name: Option<String>,

    /// Deprecated service account field
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_account: Option<String>,

    /// Host network mode
    #[serde(default)]
    pub host_network: bool,

    /// Host PID mode
    #[serde(default, rename = "hostPID")]
    pub host_pid: bool,

    /// Host IPC mode
    #[serde(default, rename = "hostIPC")]
    pub host_ipc: bool,

    /// Security context (pod-level)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_context: Option<PodSecurityContext>,

    /// Node selector
    #[serde(default)]
    pub node_selector: HashMap<String, String>,

    /// Affinity rules
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affinity: Option<Affinity>,

    /// Tolerations
    #[serde(default)]
    pub tolerations: Vec<Toleration>,

    /// Priority class name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority_class_name: Option<String>,

    /// DNS config
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_config: Option<PodDNSConfig>,
}

/// Pod-level security context
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PodSecurityContext {
    /// Run as non-root (applies to all containers)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_as_non_root: Option<bool>,

    /// User ID to run as
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_as_user: Option<i64>,

    /// Group ID to run as
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_as_group: Option<i64>,

    /// FSGroup
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fs_group: Option<i64>,

    /// SELinux options
    #[serde(skip_serializing_if = "Option::is_none")]
    pub se_linux_options: Option<super::containers::SELinuxOptions>,

    /// Sysctls
    #[serde(default)]
    pub sysctls: Vec<Sysctl>,
}

/// Sysctl setting
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sysctl {
    pub name: String,
    pub value: String,
}

/// Volume specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    /// Volume name
    pub name: String,

    /// Host path volume
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_path: Option<HostPathVolumeSource>,

    /// ConfigMap volume
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_map: Option<ConfigMapVolumeSource>,

    /// Secret volume
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<SecretVolumeSource>,

    /// Persistent volume claim
    #[serde(skip_serializing_if = "Option::is_none")]
    pub persistent_volume_claim: Option<PersistentVolumeClaimVolumeSource>,

    /// Empty dir
    #[serde(skip_serializing_if = "Option::is_none")]
    pub empty_dir: Option<EmptyDirVolumeSource>,
}

/// Host path volume source
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostPathVolumeSource {
    /// Path on the host
    pub path: String,

    /// Type (Directory, File, Socket, etc.)
    #[serde(skip_serializing_if = "Option::is_none", rename = "type")]
    pub type_: Option<String>,
}

/// ConfigMap volume source
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigMapVolumeSource {
    /// ConfigMap name
    pub name: String,
}

/// Secret volume source
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretVolumeSource {
    /// Secret name
    pub secret_name: String,
}

/// Persistent volume claim volume source
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistentVolumeClaimVolumeSource {
    /// Claim name
    pub claim_name: String,

    /// Read only
    #[serde(default)]
    pub read_only: bool,
}

/// Empty dir volume source
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmptyDirVolumeSource {
    /// Storage medium (e.g., "Memory")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,

    /// Size limit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_limit: Option<String>,
}

/// Affinity rules
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Affinity {
    /// Node affinity
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_affinity: Option<NodeAffinity>,

    /// Pod affinity
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_affinity: Option<PodAffinity>,

    /// Pod anti-affinity
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_anti_affinity: Option<PodAntiAffinity>,
}

/// Node affinity
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeAffinity {
    /// Required node selector terms
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_during_scheduling_ignored_during_execution: Option<NodeSelector>,
}

/// Node selector
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeSelector {
    /// Node selector terms
    pub node_selector_terms: Vec<serde_json::Value>, // Simplified for now
}

/// Pod affinity (simplified)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PodAffinity {
    // Simplified - will be expanded if needed
    #[serde(flatten)]
    pub data: serde_json::Value,
}

/// Pod anti-affinity (simplified)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PodAntiAffinity {
    // Simplified - will be expanded if needed
    #[serde(flatten)]
    pub data: serde_json::Value,
}

/// Toleration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Toleration {
    /// Key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// Operator (Exists, Equal)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<String>,

    /// Value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,

    /// Effect (NoSchedule, PreferNoSchedule, NoExecute)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
}

/// Pod DNS config
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PodDNSConfig {
    /// Nameservers
    #[serde(default)]
    pub nameservers: Vec<String>,

    /// Searches
    #[serde(default)]
    pub searches: Vec<String>,

    /// Options
    #[serde(default)]
    pub options: Vec<PodDNSConfigOption>,
}

/// Pod DNS config option
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PodDNSConfigOption {
    /// Option name
    pub name: String,

    /// Option value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pod_spec_deserialization() {
        let yaml = r#"
containers:
  - name: nginx
    image: nginx:1.19
initContainers:
  - name: init
    image: busybox
hostNetwork: true
hostPID: false
restartPolicy: Always
"#;

        let pod_spec: PodSpec = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(pod_spec.containers.len(), 1);
        assert_eq!(pod_spec.init_containers.len(), 1);
        assert_eq!(pod_spec.host_network, true);
        assert_eq!(pod_spec.host_pid, false);
        assert_eq!(pod_spec.restart_policy, Some("Always".to_string()));
    }

    #[test]
    fn test_volume_deserialization() {
        let yaml = r#"
name: data
hostPath:
  path: /data
  type: Directory
"#;

        let volume: Volume = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(volume.name, "data");
        let host_path = volume.host_path.unwrap();
        assert_eq!(host_path.path, "/data");
        assert_eq!(host_path.type_, Some("Directory".to_string()));
    }

    #[test]
    fn test_pod_template_spec_deserialization() {
        let yaml = r#"
metadata:
  labels:
    app: nginx
spec:
  containers:
    - name: nginx
      image: nginx:1.19
"#;

        let template: PodTemplateSpec = serde_yaml::from_str(yaml).unwrap();
        let metadata = template.metadata.unwrap();
        assert_eq!(metadata.labels.get("app"), Some(&"nginx".to_string()));
        assert_eq!(template.spec.containers.len(), 1);
    }
}
