//! Networking-related Kubernetes types
//!
//! This module defines types for networking resources like Service, Ingress, and NetworkPolicy.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Service specification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ServiceSpec {
    /// Service type (ClusterIP, NodePort, LoadBalancer, ExternalName)
    #[serde(rename = "type")]
    pub service_type: Option<String>,

    /// Selector for pods this service targets
    #[serde(default)]
    pub selector: HashMap<String, String>,

    /// List of ports exposed by this service
    #[serde(default)]
    pub ports: Vec<ServicePort>,

    /// External IPs for this service
    #[serde(default)]
    pub external_i_ps: Vec<String>,

    /// LoadBalancer IP (for LoadBalancer type services)
    pub load_balancer_ip: Option<String>,

    /// External name (for ExternalName type services)
    pub external_name: Option<String>,
}

/// Service port specification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ServicePort {
    /// Name of this port
    pub name: Option<String>,

    /// Protocol (TCP, UDP, SCTP)
    pub protocol: Option<String>,

    /// Port number
    pub port: i32,

    /// Target port on the pod
    pub target_port: Option<serde_json::Value>, // Can be int or string

    /// Node port (for NodePort/LoadBalancer services)
    pub node_port: Option<i32>,
}

/// Ingress specification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IngressSpec {
    /// Ingress class name
    pub ingress_class_name: Option<String>,

    /// Default backend
    pub default_backend: Option<IngressBackend>,

    /// TLS configuration
    #[serde(default)]
    pub tls: Vec<IngressTLS>,

    /// Routing rules
    #[serde(default)]
    pub rules: Vec<IngressRule>,
}

/// Ingress backend
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IngressBackend {
    /// Service backend
    pub service: Option<IngressServiceBackend>,

    /// Resource backend
    pub resource: Option<serde_json::Value>,
}

/// Ingress service backend
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IngressServiceBackend {
    /// Service name
    pub name: String,

    /// Service port
    pub port: Option<ServiceBackendPort>,
}

/// Service backend port
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ServiceBackendPort {
    /// Port name
    pub name: Option<String>,

    /// Port number
    pub number: Option<i32>,
}

/// Ingress TLS configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IngressTLS {
    /// Hosts covered by the TLS certificate
    #[serde(default)]
    pub hosts: Vec<String>,

    /// Secret name containing the TLS certificate
    pub secret_name: Option<String>,
}

/// Ingress rule
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IngressRule {
    /// Host name for this rule
    pub host: Option<String>,

    /// HTTP rule configuration
    pub http: Option<HTTPIngressRuleValue>,
}

/// HTTP ingress rule value
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HTTPIngressRuleValue {
    /// Paths for HTTP rule
    #[serde(default)]
    pub paths: Vec<HTTPIngressPath>,
}

/// HTTP ingress path
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HTTPIngressPath {
    /// Path value
    pub path: Option<String>,

    /// Path type (Exact, Prefix, ImplementationSpecific)
    pub path_type: Option<String>,

    /// Backend for this path
    pub backend: IngressBackend,
}

/// Network policy specification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkPolicySpec {
    /// Pod selector
    pub pod_selector: super::typed_specs::LabelSelector,

    /// Ingress rules
    #[serde(default)]
    pub ingress: Vec<NetworkPolicyIngressRule>,

    /// Egress rules
    #[serde(default)]
    pub egress: Vec<NetworkPolicyEgressRule>,

    /// Policy types (Ingress, Egress)
    #[serde(default)]
    pub policy_types: Vec<String>,
}

/// Network policy ingress rule
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkPolicyIngressRule {
    /// Ports allowed by this rule
    #[serde(default)]
    pub ports: Vec<NetworkPolicyPort>,

    /// Sources allowed by this rule
    #[serde(default)]
    pub from: Vec<NetworkPolicyPeer>,
}

/// Network policy egress rule
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkPolicyEgressRule {
    /// Ports allowed by this rule
    #[serde(default)]
    pub ports: Vec<NetworkPolicyPort>,

    /// Destinations allowed by this rule
    #[serde(default)]
    pub to: Vec<NetworkPolicyPeer>,
}

/// Network policy port
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkPolicyPort {
    /// Protocol (TCP, UDP, SCTP)
    pub protocol: Option<String>,

    /// Port number or name
    pub port: Option<serde_json::Value>, // Can be int or string

    /// End port (for port ranges)
    pub end_port: Option<i32>,
}

/// Network policy peer
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkPolicyPeer {
    /// Pod selector
    pub pod_selector: Option<super::typed_specs::LabelSelector>,

    /// Namespace selector
    pub namespace_selector: Option<super::typed_specs::LabelSelector>,

    /// IP block
    pub ip_block: Option<IPBlock>,
}

/// IP block for network policy
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IPBlock {
    /// CIDR block
    pub cidr: String,

    /// Exceptions to the CIDR block
    #[serde(default)]
    pub except: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_spec_deserialization() {
        let yaml = r#"
type: ClusterIP
selector:
  app: nginx
ports:
  - port: 80
    targetPort: 8080
    protocol: TCP
"#;
        let spec: ServiceSpec = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(spec.service_type, Some("ClusterIP".to_string()));
        assert_eq!(spec.selector.get("app"), Some(&"nginx".to_string()));
        assert_eq!(spec.ports.len(), 1);
        assert_eq!(spec.ports[0].port, 80);
    }

    #[test]
    fn test_ingress_spec_deserialization() {
        let yaml = r#"
ingressClassName: nginx
rules:
  - host: example.com
    http:
      paths:
        - path: /
          pathType: Prefix
          backend:
            service:
              name: my-service
              port:
                number: 80
"#;
        let spec: IngressSpec = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(
            spec.ingress_class_name,
            Some("nginx".to_string())
        );
        assert_eq!(spec.rules.len(), 1);
        assert_eq!(spec.rules[0].host, Some("example.com".to_string()));
    }

    #[test]
    fn test_network_policy_spec_deserialization() {
        let yaml = r#"
podSelector:
  matchLabels:
    app: db
policyTypes:
  - Ingress
ingress:
  - from:
      - podSelector:
          matchLabels:
            app: web
    ports:
      - protocol: TCP
        port: 3306
"#;
        let spec: NetworkPolicySpec = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(spec.pod_selector.match_labels.get("app"), Some(&"db".to_string()));
        assert_eq!(spec.policy_types, vec!["Ingress"]);
        assert_eq!(spec.ingress.len(), 1);
    }
}
