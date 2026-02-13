//! Container-related types for Kubernetes objects
//!
//! This module defines check-oriented structs for container specifications,
//! including only the fields that checks actually inspect.

use serde::{Deserialize, Serialize};

/// Container specification
///
/// Contains fields that checks commonly inspect. This is not a complete
/// representation of the Kubernetes Container spec - only the fields
/// we need for linting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Container {
    /// Container name
    pub name: String,

    /// Container image (e.g., "nginx:1.19")
    /// Required for latest-tag check
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,

    /// Image pull policy (Always, IfNotPresent, Never)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_pull_policy: Option<String>,

    /// Security context settings
    /// Required for privileged, read-only-root-fs, and other security checks
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_context: Option<SecurityContext>,

    /// Resource requirements (CPU, memory)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<Resources>,

    /// Container ports
    #[serde(default)]
    pub ports: Vec<ContainerPort>,

    /// Environment variables
    #[serde(default)]
    pub env: Vec<EnvVar>,

    /// Volume mounts
    #[serde(default)]
    pub volume_mounts: Vec<VolumeMount>,

    /// Liveness probe
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liveness_probe: Option<Probe>,

    /// Readiness probe
    #[serde(skip_serializing_if = "Option::is_none")]
    pub readiness_probe: Option<Probe>,

    /// Startup probe
    #[serde(skip_serializing_if = "Option::is_none")]
    pub startup_probe: Option<Probe>,
}

/// Security context for a container
///
/// Contains security-related settings that many checks inspect.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityContext {
    /// Whether the container runs in privileged mode
    /// Required for privileged check
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privileged: Option<bool>,

    /// Whether the root filesystem is read-only
    /// Required for read-only-root-fs check
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_only_root_filesystem: Option<bool>,

    /// Whether privilege escalation is allowed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_privilege_escalation: Option<bool>,

    /// Run as non-root user
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_as_non_root: Option<bool>,

    /// User ID to run the container as
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_as_user: Option<i64>,

    /// Group ID to run the container as
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_as_group: Option<i64>,

    /// Linux capabilities
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<Capabilities>,

    /// SELinux options
    #[serde(skip_serializing_if = "Option::is_none")]
    pub se_linux_options: Option<SELinuxOptions>,

    /// Proc mount type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proc_mount: Option<String>,
}

/// Linux capabilities (add/drop)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Capabilities {
    /// Capabilities to add
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add: Vec<String>,

    /// Capabilities to drop
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drop: Vec<String>,
}

/// SELinux options
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SELinuxOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

/// Resource requirements (requests and limits)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resources {
    /// Resource requests (minimum required)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requests: Option<ResourceList>,

    /// Resource limits (maximum allowed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<ResourceList>,
}

/// Resource list (CPU, memory, etc.)
///
/// Values are stored as strings to preserve Kubernetes quantity format
/// (e.g., "100m" for 100 millicores, "128Mi" for 128 mebibytes)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourceList {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<String>,

    // Allow other resource types to be present but not parsed
    #[serde(flatten)]
    pub other: std::collections::HashMap<String, String>,
}

/// Container port specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerPort {
    /// Port number
    pub container_port: i32,

    /// Port name (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// Protocol (TCP, UDP, SCTP)
    #[serde(default = "default_protocol")]
    pub protocol: String,

    /// Host port (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_port: Option<i32>,
}

fn default_protocol() -> String {
    "TCP".to_string()
}

/// Environment variable
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvVar {
    /// Variable name
    pub name: String,

    /// Variable value (direct value)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,

    /// Variable value from a source (ConfigMap, Secret, etc.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_from: Option<EnvVarSource>,
}

/// Environment variable source
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvVarSource {
    /// From a ConfigMap key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_map_key_ref: Option<KeyRef>,

    /// From a Secret key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_key_ref: Option<KeyRef>,

    /// From a field in the object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_ref: Option<FieldRef>,
}

/// Reference to a key in a ConfigMap or Secret
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyRef {
    /// Name of the ConfigMap/Secret
    pub name: String,

    /// Key within the ConfigMap/Secret
    pub key: String,

    /// Whether the reference is optional
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional: Option<bool>,
}

/// Reference to a field in the object
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldRef {
    /// Field path (e.g., "metadata.name")
    pub field_path: String,

    /// API version (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_version: Option<String>,
}

/// Volume mount
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeMount {
    /// Volume name
    pub name: String,

    /// Mount path within the container
    pub mount_path: String,

    /// Whether the mount is read-only
    #[serde(default)]
    pub read_only: bool,

    /// Sub-path within the volume
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_path: Option<String>,
}

/// Probe (liveness, readiness, startup)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    /// HTTP GET probe
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_get: Option<HTTPGetAction>,

    /// TCP socket probe
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcp_socket: Option<TCPSocketAction>,

    /// Exec probe
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exec: Option<ExecAction>,

    /// Initial delay before probing (seconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_delay_seconds: Option<i32>,

    /// Probe period (seconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_seconds: Option<i32>,

    /// Probe timeout (seconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i32>,

    /// Success threshold
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_threshold: Option<i32>,

    /// Failure threshold
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_threshold: Option<i32>,
}

/// HTTP GET action for probe
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HTTPGetAction {
    /// Path to access
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,

    /// Port (number or name)
    pub port: serde_json::Value, // Can be int or string

    /// Host to connect to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,

    /// Scheme (HTTP or HTTPS)
    #[serde(default = "default_http_scheme")]
    pub scheme: String,
}

fn default_http_scheme() -> String {
    "HTTP".to_string()
}

/// TCP socket action for probe
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TCPSocketAction {
    /// Port (number or name)
    pub port: serde_json::Value, // Can be int or string

    /// Host to connect to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
}

/// Exec action for probe
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecAction {
    /// Command to execute
    #[serde(default)]
    pub command: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_container_deserialization() {
        let yaml = r#"
name: nginx
image: nginx:1.19
securityContext:
  privileged: false
  readOnlyRootFilesystem: true
resources:
  requests:
    cpu: "100m"
    memory: "128Mi"
  limits:
    cpu: "200m"
    memory: "256Mi"
"#;

        let container: Container = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(container.name, "nginx");
        assert_eq!(container.image, Some("nginx:1.19".to_string()));

        let sec_ctx = container.security_context.unwrap();
        assert_eq!(sec_ctx.privileged, Some(false));
        assert_eq!(sec_ctx.read_only_root_filesystem, Some(true));

        let resources = container.resources.unwrap();
        let requests = resources.requests.unwrap();
        assert_eq!(requests.cpu, Some("100m".to_string()));
        assert_eq!(requests.memory, Some("128Mi".to_string()));
    }

    #[test]
    fn test_security_context_privileged() {
        let yaml = r#"
privileged: true
allowPrivilegeEscalation: false
"#;

        let sec_ctx: SecurityContext = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(sec_ctx.privileged, Some(true));
        assert_eq!(sec_ctx.allow_privilege_escalation, Some(false));
    }

    #[test]
    fn test_probe_deserialization() {
        let yaml = r#"
httpGet:
  path: /health
  port: 8080
  scheme: HTTP
initialDelaySeconds: 10
periodSeconds: 5
"#;

        let probe: Probe = serde_yaml::from_str(yaml).unwrap();
        let http_get = probe.http_get.unwrap();
        assert_eq!(http_get.path, Some("/health".to_string()));
        assert_eq!(probe.initial_delay_seconds, Some(10));
        assert_eq!(probe.period_seconds, Some(5));
    }
}
