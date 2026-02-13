//! Policy-related Kubernetes types
//!
//! This module defines types for policy resources like PodDisruptionBudget and HorizontalPodAutoscaler.

use serde::{Deserialize, Serialize};

/// PodDisruptionBudget specification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PdbSpec {
    /// Minimum available pods
    pub min_available: Option<serde_json::Value>, // Can be int or string (percentage)

    /// Maximum unavailable pods
    pub max_unavailable: Option<serde_json::Value>, // Can be int or string (percentage)

    /// Selector for pods this PDB applies to
    pub selector: Option<super::typed_specs::LabelSelector>,

    /// Unhealthy pod eviction policy
    pub unhealthy_pod_eviction_policy: Option<String>,
}

/// HorizontalPodAutoscaler specification (v2 API)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HpaSpec {
    /// Reference to the scaled resource
    pub scale_target_ref: CrossVersionObjectReference,

    /// Minimum replicas
    pub min_replicas: Option<i32>,

    /// Maximum replicas
    pub max_replicas: i32,

    /// Metrics to use for scaling
    #[serde(default)]
    pub metrics: Vec<MetricSpec>,

    /// Behavior configuration
    pub behavior: Option<HpaScalingBehavior>,

    // v1 API fields (for backwards compatibility)
    /// Target CPU utilization percentage (v1)
    #[serde(rename = "targetCPUUtilizationPercentage")]
    pub target_cpu_utilization_percentage: Option<i32>,
}

/// Cross-version object reference
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CrossVersionObjectReference {
    /// API version
    pub api_version: Option<String>,

    /// Kind
    pub kind: String,

    /// Name
    pub name: String,
}

/// Metric specification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MetricSpec {
    /// Metric type (Resource, Pods, Object, External, ContainerResource)
    #[serde(rename = "type")]
    pub metric_type: String,

    /// Resource metric
    pub resource: Option<ResourceMetricSource>,

    /// Pods metric
    pub pods: Option<PodsMetricSource>,

    /// Object metric
    pub object: Option<ObjectMetricSource>,

    /// External metric
    pub external: Option<ExternalMetricSource>,

    /// Container resource metric
    pub container_resource: Option<ContainerResourceMetricSource>,
}

/// Resource metric source
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResourceMetricSource {
    /// Resource name (cpu, memory)
    pub name: String,

    /// Target utilization
    pub target: MetricTarget,
}

/// Pods metric source
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PodsMetricSource {
    /// Metric identifier
    pub metric: MetricIdentifier,

    /// Target value
    pub target: MetricTarget,
}

/// Object metric source
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ObjectMetricSource {
    /// Described object
    pub described_object: CrossVersionObjectReference,

    /// Metric identifier
    pub metric: MetricIdentifier,

    /// Target value
    pub target: MetricTarget,
}

/// External metric source
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExternalMetricSource {
    /// Metric identifier
    pub metric: MetricIdentifier,

    /// Target value
    pub target: MetricTarget,
}

/// Container resource metric source
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ContainerResourceMetricSource {
    /// Resource name (cpu, memory)
    pub name: String,

    /// Container name
    pub container: String,

    /// Target utilization
    pub target: MetricTarget,
}

/// Metric identifier
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MetricIdentifier {
    /// Metric name
    pub name: String,

    /// Selector
    pub selector: Option<super::typed_specs::LabelSelector>,
}

/// Metric target
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MetricTarget {
    /// Target type (Utilization, Value, AverageValue)
    #[serde(rename = "type")]
    pub target_type: String,

    /// Target value
    pub value: Option<String>,

    /// Target average value
    pub average_value: Option<String>,

    /// Target average utilization
    pub average_utilization: Option<i32>,
}

/// HPA scaling behavior
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HpaScalingBehavior {
    /// Scale up behavior
    pub scale_up: Option<HpaScalingRules>,

    /// Scale down behavior
    pub scale_down: Option<HpaScalingRules>,
}

/// HPA scaling rules
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HpaScalingRules {
    /// Stabilization window
    pub stabilization_window_seconds: Option<i32>,

    /// Select policy (Max, Min, Disabled)
    pub select_policy: Option<String>,

    /// Policies
    #[serde(default)]
    pub policies: Vec<HpaScalingPolicy>,
}

/// HPA scaling policy
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HpaScalingPolicy {
    /// Policy type (Pods, Percent)
    #[serde(rename = "type")]
    pub policy_type: String,

    /// Value
    pub value: i32,

    /// Period seconds
    pub period_seconds: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdb_spec_deserialization() {
        let yaml = r#"
minAvailable: 1
selector:
  matchLabels:
    app: myapp
"#;
        let spec: PdbSpec = serde_yaml::from_str(yaml).unwrap();
        assert!(spec.min_available.is_some());
        assert!(spec.selector.is_some());
    }

    #[test]
    fn test_hpa_spec_v2_deserialization() {
        let yaml = r#"
scaleTargetRef:
  apiVersion: apps/v1
  kind: Deployment
  name: my-deployment
minReplicas: 2
maxReplicas: 10
metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 80
"#;
        let spec: HpaSpec = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(spec.scale_target_ref.kind, "Deployment");
        assert_eq!(spec.min_replicas, Some(2));
        assert_eq!(spec.max_replicas, 10);
        assert_eq!(spec.metrics.len(), 1);
        assert_eq!(spec.metrics[0].metric_type, "Resource");
    }

    #[test]
    fn test_hpa_spec_v1_deserialization() {
        let yaml = r#"
scaleTargetRef:
  kind: Deployment
  name: my-deployment
minReplicas: 1
maxReplicas: 5
targetCPUUtilizationPercentage: 50
"#;
        let spec: HpaSpec = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(spec.target_cpu_utilization_percentage, Some(50));
    }
}
