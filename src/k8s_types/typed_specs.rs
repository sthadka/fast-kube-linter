//! Typed spec definitions for check-oriented object categories
//!
//! This module defines the spec structs for the TypedSpec enum variants.
//! Each spec type consolidates fields from multiple similar Kubernetes
//! resource types.

use super::workload::PodTemplateSpec;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Spec for deployment-like workloads
///
/// Covers: Deployment, DaemonSet, StatefulSet, ReplicaSet, Pod, ReplicationController
///
/// All these types share common patterns:
/// - They have a pod template (or are a pod directly)
/// - They have label selectors (except Pod)
/// - Some have replica counts
/// - They have update strategies
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentLikeSpec {
    /// Pod template specification
    ///
    /// For Deployment/StatefulSet/etc: spec.template
    /// For Pod: the pod spec is promoted to a template
    pub pod_template: PodTemplateSpec,

    /// Label selector for matching pods
    ///
    /// Not present for Pod resources (they don't select other pods)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<LabelSelector>,

    /// Desired number of replicas
    ///
    /// Present for Deployment, StatefulSet, ReplicaSet, ReplicationController
    /// Not present for DaemonSet (runs on all nodes) or Pod
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replicas: Option<i32>,

    /// Update strategy (for Deployment, StatefulSet, DaemonSet)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<serde_json::Value>, // Simplified for now

    /// Service name (for StatefulSet)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_name: Option<String>,

    /// Volume claim templates (for StatefulSet)
    #[serde(default)]
    pub volume_claim_templates: Vec<serde_json::Value>, // Simplified for now
}

impl DeploymentLikeSpec {
    /// Create a new DeploymentLikeSpec with just a pod template
    pub fn new(pod_template: PodTemplateSpec) -> Self {
        Self {
            pod_template,
            selector: None,
            replicas: None,
            strategy: None,
            service_name: None,
            volume_claim_templates: Vec::new(),
        }
    }

    /// Builder method to set selector
    pub fn with_selector(mut self, selector: LabelSelector) -> Self {
        self.selector = Some(selector);
        self
    }

    /// Builder method to set replicas
    pub fn with_replicas(mut self, replicas: i32) -> Self {
        self.replicas = Some(replicas);
        self
    }
}

/// Label selector for matching objects
///
/// Used in Deployments, Services, NetworkPolicies, etc.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelSelector {
    /// Match labels (equality-based)
    ///
    /// All labels must match exactly
    #[serde(default)]
    pub match_labels: HashMap<String, String>,

    /// Match expressions (set-based)
    ///
    /// More flexible matching with In, NotIn, Exists, DoesNotExist operators
    #[serde(default)]
    pub match_expressions: Vec<LabelSelectorRequirement>,
}

impl LabelSelector {
    /// Create a new label selector with match labels
    pub fn from_labels(labels: HashMap<String, String>) -> Self {
        Self {
            match_labels: labels,
            match_expressions: Vec::new(),
        }
    }

    /// Check if this selector matches a set of labels
    pub fn matches(&self, labels: &HashMap<String, String>) -> bool {
        // Check match_labels
        for (key, value) in &self.match_labels {
            if labels.get(key) != Some(value) {
                return false;
            }
        }

        // Check match_expressions
        for expr in &self.match_expressions {
            if !expr.matches(labels) {
                return false;
            }
        }

        true
    }
}

/// Label selector requirement (for match expressions)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelSelectorRequirement {
    /// Label key
    pub key: String,

    /// Operator (In, NotIn, Exists, DoesNotExist)
    pub operator: String,

    /// Values (for In/NotIn operators)
    #[serde(default)]
    pub values: Vec<String>,
}

impl LabelSelectorRequirement {
    /// Check if this requirement matches a set of labels
    pub fn matches(&self, labels: &HashMap<String, String>) -> bool {
        match self.operator.as_str() {
            "In" => {
                if let Some(value) = labels.get(&self.key) {
                    self.values.contains(value)
                } else {
                    false
                }
            }
            "NotIn" => {
                if let Some(value) = labels.get(&self.key) {
                    !self.values.contains(value)
                } else {
                    true // Key doesn't exist, so it's not in the values
                }
            }
            "Exists" => labels.contains_key(&self.key),
            "DoesNotExist" => !labels.contains_key(&self.key),
            _ => false, // Unknown operator
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::k8s_types::workload::{PodMetadata, PodSpec};

    #[test]
    fn test_deployment_like_spec_creation() {
        let pod_template = PodTemplateSpec {
            metadata: Some(PodMetadata {
                name: None,
                labels: HashMap::new(),
                annotations: HashMap::new(),
            }),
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
                node_selector: HashMap::new(),
                affinity: None,
                tolerations: Vec::new(),
                priority_class_name: None,
                dns_config: None,
            },
        };

        let spec = DeploymentLikeSpec::new(pod_template)
            .with_replicas(3)
            .with_selector(LabelSelector::from_labels(
                [("app".to_string(), "nginx".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
            ));

        assert_eq!(spec.replicas, Some(3));
        assert!(spec.selector.is_some());
    }

    #[test]
    fn test_label_selector_matches() {
        let selector = LabelSelector {
            match_labels: [("app".to_string(), "nginx".to_string())]
                .iter()
                .cloned()
                .collect(),
            match_expressions: vec![LabelSelectorRequirement {
                key: "env".to_string(),
                operator: "In".to_string(),
                values: vec!["prod".to_string(), "staging".to_string()],
            }],
        };

        // Should match
        let labels1: HashMap<String, String> = [
            ("app".to_string(), "nginx".to_string()),
            ("env".to_string(), "prod".to_string()),
        ]
        .iter()
        .cloned()
        .collect();
        assert!(selector.matches(&labels1));

        // Should not match (wrong app value)
        let labels2: HashMap<String, String> = [
            ("app".to_string(), "apache".to_string()),
            ("env".to_string(), "prod".to_string()),
        ]
        .iter()
        .cloned()
        .collect();
        assert!(!selector.matches(&labels2));

        // Should not match (env not in allowed values)
        let labels3: HashMap<String, String> = [
            ("app".to_string(), "nginx".to_string()),
            ("env".to_string(), "dev".to_string()),
        ]
        .iter()
        .cloned()
        .collect();
        assert!(!selector.matches(&labels3));
    }

    #[test]
    fn test_label_selector_requirement_operators() {
        let labels: HashMap<String, String> = [
            ("app".to_string(), "nginx".to_string()),
            ("env".to_string(), "prod".to_string()),
        ]
        .iter()
        .cloned()
        .collect();

        // In operator
        let req_in = LabelSelectorRequirement {
            key: "env".to_string(),
            operator: "In".to_string(),
            values: vec!["prod".to_string(), "staging".to_string()],
        };
        assert!(req_in.matches(&labels));

        // NotIn operator
        let req_not_in = LabelSelectorRequirement {
            key: "env".to_string(),
            operator: "NotIn".to_string(),
            values: vec!["dev".to_string()],
        };
        assert!(req_not_in.matches(&labels));

        // Exists operator
        let req_exists = LabelSelectorRequirement {
            key: "app".to_string(),
            operator: "Exists".to_string(),
            values: Vec::new(),
        };
        assert!(req_exists.matches(&labels));

        // DoesNotExist operator
        let req_not_exists = LabelSelectorRequirement {
            key: "version".to_string(),
            operator: "DoesNotExist".to_string(),
            values: Vec::new(),
        };
        assert!(req_not_exists.matches(&labels));
    }

    #[test]
    fn test_deployment_like_spec_deserialization() {
        let yaml = r#"
podTemplate:
  spec:
    containers:
      - name: nginx
        image: nginx:1.19
selector:
  matchLabels:
    app: nginx
replicas: 3
"#;

        let spec: DeploymentLikeSpec = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(spec.replicas, Some(3));
        assert_eq!(spec.pod_template.spec.containers.len(), 1);

        let selector = spec.selector.unwrap();
        assert_eq!(selector.match_labels.get("app"), Some(&"nginx".to_string()));
    }
}
