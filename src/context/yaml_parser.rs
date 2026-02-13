//! YAML parsing for Kubernetes manifests
//!
//! This module handles parsing of Kubernetes YAML files, including:
//! - Multi-document YAML splitting (documents separated by ---)
//! - Extraction of GVK (Group/Version/Kind) and metadata
//! - Eager extraction of TypedSpec for known resource types
//! - Handling of Kubernetes List objects
//! - File size enforcement

use crate::k8s_types::{
    GroupVersionKind, KubeObject, ObjectMeta, TypedSpec, DeploymentLikeSpec, PodTemplateSpec,
};
use anyhow::{anyhow, Result};
use serde_json::Value;

/// Maximum file size for YAML parsing (10MB)
const MAX_FILE_SIZE: usize = 10 * 1024 * 1024;

/// Parse result containing successfully parsed objects and errors
#[derive(Debug)]
pub struct ParseResult {
    pub objects: Vec<KubeObject>,
    pub errors: Vec<ParseError>,
}

/// Error that occurred during parsing
#[derive(Debug)]
pub struct ParseError {
    pub document_index: usize,
    pub error: String,
}

/// Parse YAML content into Kubernetes objects
///
/// Handles:
/// - Multi-document YAML (--- separators)
/// - Single documents
/// - Kubernetes List objects (splits into individual items)
/// - Empty documents (skips them)
///
/// Returns both successfully parsed objects and any errors encountered.
pub fn parse_yaml(content: &str) -> Result<ParseResult> {
    // Enforce max file size
    if content.len() > MAX_FILE_SIZE {
        return Err(anyhow!(
            "YAML file too large: {} bytes (max: {} bytes)",
            content.len(),
            MAX_FILE_SIZE
        ));
    }

    let mut objects = Vec::new();
    let mut errors = Vec::new();

    // Split into documents using yaml-rust2
    let docs = match yaml_rust2::YamlLoader::load_from_str(content) {
        Ok(docs) => docs,
        Err(e) => {
            return Err(anyhow!("Failed to parse YAML: {}", e));
        }
    };

    // Process each document
    for (index, doc) in docs.iter().enumerate() {
        // Skip empty documents
        if doc.is_null() || doc.is_badvalue() {
            continue;
        }

        // Convert YAML to JSON string, then parse to serde_json::Value
        let json_str = match serde_json::to_string(&yaml_to_json(doc)) {
            Ok(s) => s,
            Err(e) => {
                errors.push(ParseError {
                    document_index: index,
                    error: format!("Failed to convert YAML to JSON: {}", e),
                });
                continue;
            }
        };

        let value: Value = match serde_json::from_str(&json_str) {
            Ok(v) => v,
            Err(e) => {
                errors.push(ParseError {
                    document_index: index,
                    error: format!("Failed to parse JSON: {}", e),
                });
                continue;
            }
        };

        // Parse the document
        match parse_document(&value) {
            Ok(mut parsed_objects) => {
                objects.append(&mut parsed_objects);
            }
            Err(e) => {
                errors.push(ParseError {
                    document_index: index,
                    error: e.to_string(),
                });
            }
        }
    }

    Ok(ParseResult { objects, errors })
}

/// Convert yaml_rust2::Yaml to serde_json::Value
fn yaml_to_json(yaml: &yaml_rust2::Yaml) -> Value {
    match yaml {
        yaml_rust2::Yaml::Real(s) | yaml_rust2::Yaml::String(s) => {
            Value::String(s.clone())
        }
        yaml_rust2::Yaml::Integer(i) => {
            Value::Number(serde_json::Number::from(*i))
        }
        yaml_rust2::Yaml::Boolean(b) => Value::Bool(*b),
        yaml_rust2::Yaml::Array(arr) => {
            Value::Array(arr.iter().map(yaml_to_json).collect())
        }
        yaml_rust2::Yaml::Hash(hash) => {
            let mut map = serde_json::Map::new();
            for (k, v) in hash {
                if let yaml_rust2::Yaml::String(key) = k {
                    map.insert(key.clone(), yaml_to_json(v));
                }
            }
            Value::Object(map)
        }
        yaml_rust2::Yaml::Null => Value::Null,
        _ => Value::Null,
    }
}

/// Parse a single document into one or more KubeObject instances
///
/// Handles Kubernetes List objects by splitting them into individual items.
fn parse_document(value: &Value) -> Result<Vec<KubeObject>> {
    let obj = value.as_object().ok_or_else(|| anyhow!("Expected object"))?;

    // Extract kind
    let kind = obj
        .get("kind")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("Missing or invalid 'kind' field"))?;

    // Handle List objects
    if kind == "List" {
        return parse_list(value);
    }

    // Extract apiVersion
    let api_version = obj
        .get("apiVersion")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("Missing or invalid 'apiVersion' field"))?;

    // Create GVK
    let gvk = GroupVersionKind::from_api_version_kind(api_version, kind);

    // Extract metadata
    let metadata = extract_metadata(value)?;

    // Extract typed spec based on GVK
    let typed = extract_typed_spec(&gvk, value);

    Ok(vec![KubeObject::new(gvk, metadata, value.clone()).with_typed_opt(typed)])
}

/// Parse a Kubernetes List object into individual objects
fn parse_list(value: &Value) -> Result<Vec<KubeObject>> {
    let obj = value.as_object().ok_or_else(|| anyhow!("Expected object"))?;

    let items = obj
        .get("items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| anyhow!("List object missing 'items' array"))?;

    let mut objects = Vec::new();
    for (index, item) in items.iter().enumerate() {
        match parse_document(item) {
            Ok(mut parsed) => objects.append(&mut parsed),
            Err(e) => {
                // Log error but continue processing other items
                eprintln!("Failed to parse list item {}: {}", index, e);
            }
        }
    }

    Ok(objects)
}

/// Extract ObjectMeta from a Kubernetes object
fn extract_metadata(value: &Value) -> Result<ObjectMeta> {
    let obj = value.as_object().ok_or_else(|| anyhow!("Expected object"))?;

    let metadata_obj = obj
        .get("metadata")
        .and_then(|v| v.as_object())
        .ok_or_else(|| anyhow!("Missing or invalid 'metadata' field"))?;

    // Extract name (required)
    let name = metadata_obj
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    // Extract namespace (optional)
    let namespace = metadata_obj
        .get("namespace")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    // Extract labels (optional)
    let labels = metadata_obj
        .get("labels")
        .and_then(|v| v.as_object())
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default();

    // Extract annotations (optional)
    let annotations = metadata_obj
        .get("annotations")
        .and_then(|v| v.as_object())
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default();

    Ok(ObjectMeta {
        name,
        namespace,
        labels,
        annotations,
    })
}

/// Extract TypedSpec for known resource types
///
/// Currently supports:
/// - Deployment, DaemonSet, StatefulSet, ReplicaSet (apps/*)
/// - Pod (v1)
/// - ReplicationController (v1)
///
/// Returns None for unknown or unsupported types (they will use raw fallback).
fn extract_typed_spec(gvk: &GroupVersionKind, value: &Value) -> Option<TypedSpec> {
    // Match on group and kind to determine type
    match (gvk.group.as_str(), gvk.kind.as_str()) {
        // Deployment-like workloads from apps/* group
        ("apps", "Deployment")
        | ("apps", "DaemonSet")
        | ("apps", "StatefulSet")
        | ("apps", "ReplicaSet") => extract_deployment_like_spec(value),

        // Pod (core v1)
        ("", "Pod") => extract_pod_spec(value),

        // ReplicationController (core v1, legacy)
        ("", "ReplicationController") => extract_deployment_like_spec(value),

        // Service (core v1)
        ("", "Service") => extract_service_spec(value),

        // Ingress (networking.k8s.io)
        ("networking.k8s.io", "Ingress") => extract_ingress_spec(value),

        // NetworkPolicy (networking.k8s.io)
        ("networking.k8s.io", "NetworkPolicy") => extract_network_policy_spec(value),

        // HorizontalPodAutoscaler (autoscaling)
        ("autoscaling", "HorizontalPodAutoscaler") => extract_hpa_spec(value),

        // PodDisruptionBudget (policy)
        ("policy", "PodDisruptionBudget") => extract_pdb_spec(value),

        // Role (rbac.authorization.k8s.io)
        ("rbac.authorization.k8s.io", "Role") => extract_rbac_role_spec(value),

        // ClusterRole (rbac.authorization.k8s.io)
        ("rbac.authorization.k8s.io", "ClusterRole") => extract_rbac_role_spec(value),

        // RoleBinding (rbac.authorization.k8s.io)
        ("rbac.authorization.k8s.io", "RoleBinding") => extract_rbac_binding_spec(value),

        // ClusterRoleBinding (rbac.authorization.k8s.io)
        ("rbac.authorization.k8s.io", "ClusterRoleBinding") => extract_rbac_binding_spec(value),

        // Unknown/unsupported type - will use raw fallback
        _ => None,
    }
}

/// Extract DeploymentLikeSpec from apps/* workloads (Deployment, StatefulSet, etc.)
fn extract_deployment_like_spec(value: &Value) -> Option<TypedSpec> {
    let spec = value.get("spec")?;

    // Try to extract pod template
    let template = spec.get("template")?;
    let pod_template: PodTemplateSpec = serde_json::from_value(template.clone()).ok()?;

    // Try to extract selector (optional for some types)
    let selector = spec
        .get("selector")
        .and_then(|v| serde_json::from_value(v.clone()).ok());

    // Try to extract replicas (optional - not present in DaemonSet)
    let replicas = spec.get("replicas").and_then(|v| v.as_i64()).map(|i| i as i32);

    // Create DeploymentLikeSpec
    let mut deployment_spec = DeploymentLikeSpec::new(pod_template);
    if let Some(sel) = selector {
        deployment_spec = deployment_spec.with_selector(sel);
    }
    if let Some(rep) = replicas {
        deployment_spec = deployment_spec.with_replicas(rep);
    }

    Some(TypedSpec::DeploymentLike(deployment_spec))
}

/// Extract DeploymentLikeSpec from a Pod
///
/// Pods don't have a template - they ARE the pod spec.
/// We promote the pod spec to a template for consistency.
fn extract_pod_spec(value: &Value) -> Option<TypedSpec> {
    let spec = value.get("spec")?;

    // Create a pod template from the pod spec
    let pod_template: PodTemplateSpec = serde_json::from_value(serde_json::json!({
        "metadata": value.get("metadata"),
        "spec": spec
    }))
    .ok()?;

    Some(TypedSpec::DeploymentLike(DeploymentLikeSpec::new(
        pod_template,
    )))
}

/// Extract ServiceSpec
fn extract_service_spec(value: &Value) -> Option<TypedSpec> {
    let spec = value.get("spec")?;
    let service_spec: crate::k8s_types::ServiceSpec = serde_json::from_value(spec.clone()).ok()?;
    Some(TypedSpec::Service(service_spec))
}

/// Extract IngressSpec
fn extract_ingress_spec(value: &Value) -> Option<TypedSpec> {
    let spec = value.get("spec")?;
    let ingress_spec: crate::k8s_types::IngressSpec = serde_json::from_value(spec.clone()).ok()?;
    Some(TypedSpec::Ingress(ingress_spec))
}

/// Extract NetworkPolicySpec
fn extract_network_policy_spec(value: &Value) -> Option<TypedSpec> {
    let spec = value.get("spec")?;
    let network_policy_spec: crate::k8s_types::NetworkPolicySpec = serde_json::from_value(spec.clone()).ok()?;
    Some(TypedSpec::NetworkPolicy(network_policy_spec))
}

/// Extract HpaSpec (supports all autoscaling API versions)
fn extract_hpa_spec(value: &Value) -> Option<TypedSpec> {
    let spec = value.get("spec")?;
    let hpa_spec: crate::k8s_types::HpaSpec = serde_json::from_value(spec.clone()).ok()?;
    Some(TypedSpec::Hpa(hpa_spec))
}

/// Extract PdbSpec
fn extract_pdb_spec(value: &Value) -> Option<TypedSpec> {
    let spec = value.get("spec")?;
    let pdb_spec: crate::k8s_types::PdbSpec = serde_json::from_value(spec.clone()).ok()?;
    Some(TypedSpec::Pdb(pdb_spec))
}

/// Extract RbacRoleSpec (for Role and ClusterRole)
fn extract_rbac_role_spec(value: &Value) -> Option<TypedSpec> {
    // Roles don't have a "spec" field - the rules are at the top level
    let rules = value.get("rules")?;
    let role_spec = crate::k8s_types::RbacRoleSpec {
        rules: serde_json::from_value(rules.clone()).ok()?,
    };
    Some(TypedSpec::RbacRole(role_spec))
}

/// Extract RbacBindingSpec (for RoleBinding and ClusterRoleBinding)
fn extract_rbac_binding_spec(value: &Value) -> Option<TypedSpec> {
    // Bindings don't have a "spec" field - subjects and roleRef are at the top level
    let subjects = value.get("subjects");
    let role_ref = value.get("roleRef")?;

    let binding_spec = crate::k8s_types::RbacBindingSpec {
        subjects: if let Some(subj) = subjects {
            serde_json::from_value(subj.clone()).ok()?
        } else {
            Vec::new()
        },
        role_ref: serde_json::from_value(role_ref.clone()).ok()?,
    };
    Some(TypedSpec::RbacBinding(binding_spec))
}

impl KubeObject {
    /// Helper to create object with optional typed spec
    fn with_typed_opt(mut self, typed: Option<TypedSpec>) -> Self {
        self.typed = typed;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_single_pod() {
        let yaml = r#"
apiVersion: v1
kind: Pod
metadata:
  name: nginx
  namespace: default
  labels:
    app: nginx
  annotations:
    version: "1.0"
spec:
  containers:
    - name: nginx
      image: nginx:1.19
      securityContext:
        privileged: false
"#;

        let result = parse_yaml(yaml).unwrap();
        assert_eq!(result.objects.len(), 1);
        assert_eq!(result.errors.len(), 0);

        let obj = &result.objects[0];
        assert_eq!(obj.gvk.kind, "Pod");
        assert_eq!(obj.metadata.name, "nginx");
        assert_eq!(obj.metadata.namespace, Some("default".to_string()));
        assert_eq!(obj.metadata.labels.get("app"), Some(&"nginx".to_string()));
        assert_eq!(
            obj.metadata.annotations.get("version"),
            Some(&"1.0".to_string())
        );

        // Check that typed spec was extracted
        assert!(obj.typed.is_some());
    }

    #[test]
    fn test_parse_multi_document() {
        let yaml = r#"
apiVersion: v1
kind: Pod
metadata:
  name: pod1
spec:
  containers:
    - name: nginx
      image: nginx:1.19
---
apiVersion: v1
kind: Pod
metadata:
  name: pod2
spec:
  containers:
    - name: busybox
      image: busybox
"#;

        let result = parse_yaml(yaml).unwrap();
        assert_eq!(result.objects.len(), 2);
        assert_eq!(result.errors.len(), 0);

        assert_eq!(result.objects[0].metadata.name, "pod1");
        assert_eq!(result.objects[1].metadata.name, "pod2");
    }

    #[test]
    fn test_parse_deployment() {
        let yaml = r#"
apiVersion: apps/v1
kind: Deployment
metadata:
  name: nginx-deployment
  namespace: production
spec:
  replicas: 3
  selector:
    matchLabels:
      app: nginx
  template:
    metadata:
      labels:
        app: nginx
    spec:
      containers:
        - name: nginx
          image: nginx:1.19
"#;

        let result = parse_yaml(yaml).unwrap();
        assert_eq!(result.objects.len(), 1);

        let obj = &result.objects[0];
        assert_eq!(obj.gvk.group, "apps");
        assert_eq!(obj.gvk.kind, "Deployment");
        assert_eq!(obj.metadata.name, "nginx-deployment");
        assert_eq!(obj.metadata.namespace, Some("production".to_string()));

        // Check typed spec
        if let Some(TypedSpec::DeploymentLike(spec)) = &obj.typed {
            assert_eq!(spec.replicas, Some(3));
            assert!(spec.selector.is_some());
            assert_eq!(spec.pod_template.spec.containers.len(), 1);
        } else {
            panic!("Expected DeploymentLike typed spec");
        }
    }

    #[test]
    fn test_parse_list() {
        let yaml = r#"
apiVersion: v1
kind: List
items:
  - apiVersion: v1
    kind: Pod
    metadata:
      name: pod1
    spec:
      containers:
        - name: nginx
          image: nginx:1.19
  - apiVersion: v1
    kind: Pod
    metadata:
      name: pod2
    spec:
      containers:
        - name: busybox
          image: busybox
"#;

        let result = parse_yaml(yaml).unwrap();
        assert_eq!(result.objects.len(), 2);
        assert_eq!(result.objects[0].metadata.name, "pod1");
        assert_eq!(result.objects[1].metadata.name, "pod2");
    }

    #[test]
    fn test_parse_empty_documents() {
        let yaml = r#"
---
apiVersion: v1
kind: Pod
metadata:
  name: test
spec:
  containers:
    - name: nginx
      image: nginx
---
---
"#;

        let result = parse_yaml(yaml).unwrap();
        // Should parse only the pod, ignoring empty documents
        assert_eq!(result.objects.len(), 1);
        assert_eq!(result.objects[0].metadata.name, "test");
    }

    #[test]
    fn test_file_size_limit() {
        let large_content = "a".repeat(MAX_FILE_SIZE + 1);
        let result = parse_yaml(&large_content);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("too large"));
    }

    #[test]
    fn test_unknown_type_uses_raw() {
        let yaml = r#"
apiVersion: custom.io/v1
kind: CustomResource
metadata:
  name: my-custom
spec:
  customField: value
"#;

        let result = parse_yaml(yaml).unwrap();
        assert_eq!(result.objects.len(), 1);

        let obj = &result.objects[0];
        assert_eq!(obj.gvk.group, "custom.io");
        assert_eq!(obj.gvk.kind, "CustomResource");

        // Should not have typed spec (unknown type)
        assert!(obj.typed.is_none());

        // But should have raw data
        assert!(obj.raw.get("spec").is_some());
    }
}
