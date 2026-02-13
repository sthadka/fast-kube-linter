//! Extract module for accessing typed data from Kubernetes objects
//!
//! This module provides typed accessor functions for common fields across different
//! resource types, using the TypedSpec enum for efficient access.

pub mod raw;

use crate::context::Object;
use crate::k8s_types::{
    Container, DeploymentLikeSpec, LabelSelector, PodSpec, PodTemplateSpec, TypedSpec,
};

/// Extract pod template spec from an object
///
/// Works for: Deployment, DaemonSet, StatefulSet, ReplicaSet, Pod, etc.
///
/// # Returns
///
/// `Some(&PodTemplateSpec)` if the object has a pod template, `None` otherwise.
pub fn pod_template_spec(object: &Object) -> Option<&PodTemplateSpec> {
    match object.k8s_object.typed.as_ref()? {
        TypedSpec::DeploymentLike(spec) => Some(&spec.pod_template),
        _ => None,
    }
}

/// Extract pod spec from an object
///
/// Works for: Deployment, DaemonSet, StatefulSet, ReplicaSet, Pod, etc.
///
/// # Returns
///
/// `Some(&PodSpec)` if the object has a pod spec, `None` otherwise.
pub fn pod_spec(object: &Object) -> Option<&PodSpec> {
    pod_template_spec(object).map(|t| &t.spec)
}

/// Extract all containers (both regular and init containers) from an object
///
/// Returns an iterator over all containers in the pod spec.
///
/// # Example
///
/// ```no_run
/// use fast_kube_linter::extract::containers;
///
/// fn check_all_containers(object: &fast_kube_linter::context::Object) {
///     for container in containers(object) {
///         println!("Container: {}", container.name);
///     }
/// }
/// ```
pub fn containers(object: &Object) -> impl Iterator<Item = &Container> {
    pod_spec(object)
        .into_iter()
        .flat_map(|spec| spec.containers.iter().chain(spec.init_containers.iter()))
}

/// Extract only regular containers from an object
///
/// Excludes init containers.
pub fn regular_containers(object: &Object) -> impl Iterator<Item = &Container> {
    pod_spec(object)
        .into_iter()
        .flat_map(|spec| spec.containers.iter())
}

/// Extract only init containers from an object
///
/// Excludes regular containers.
pub fn init_containers(object: &Object) -> impl Iterator<Item = &Container> {
    pod_spec(object)
        .into_iter()
        .flat_map(|spec| spec.init_containers.iter())
}

/// Extract label selector from an object
///
/// Works for: Deployment, DaemonSet, StatefulSet, ReplicaSet, Service, NetworkPolicy, etc.
///
/// # Returns
///
/// `Some(&LabelSelector)` if the object has a selector, `None` otherwise.
pub fn selector(object: &Object) -> Option<&LabelSelector> {
    match object.k8s_object.typed.as_ref()? {
        TypedSpec::DeploymentLike(spec) => spec.selector.as_ref(),
        TypedSpec::Pdb(spec) => spec.selector.as_ref(),
        TypedSpec::NetworkPolicy(spec) => Some(&spec.pod_selector),
        _ => None,
    }
}

/// Extract replica count from an object
///
/// Works for: Deployment, StatefulSet, ReplicaSet, ReplicationController
///
/// Note: Does not apply to DaemonSet (runs on all nodes) or Pod (single instance).
///
/// # Returns
///
/// `Some(i32)` if the object has a replica count, `None` otherwise.
pub fn replicas(object: &Object) -> Option<i32> {
    match object.k8s_object.typed.as_ref()? {
        TypedSpec::DeploymentLike(spec) => spec.replicas,
        _ => None,
    }
}

/// Check if an object has any containers
pub fn has_containers(object: &Object) -> bool {
    containers(object).next().is_some()
}

/// Count total containers (regular + init) in an object
pub fn container_count(object: &Object) -> usize {
    containers(object).count()
}

/// Check if an object is a workload type (has containers)
pub fn is_workload(object: &Object) -> bool {
    matches!(
        object.k8s_object.typed.as_ref(),
        Some(TypedSpec::DeploymentLike(_))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::ObjectMetadata;
    use crate::k8s_types::{GroupVersionKind, KubeObject, ObjectMeta};
    use std::collections::HashMap;

    fn create_test_deployment(name: &str, replicas: Option<i32>) -> Object {
        let container = Container {
            name: "nginx".to_string(),
            image: Some("nginx:1.19".to_string()),
            security_context: None,
            image_pull_policy: None,
            resources: None,
            ports: Vec::new(),
            env: Vec::new(),
            volume_mounts: Vec::new(),
            liveness_probe: None,
            readiness_probe: None,
            startup_probe: None,
        };

        let pod_template = PodTemplateSpec {
            metadata: None,
            spec: PodSpec {
                containers: vec![container.clone()],
                init_containers: vec![container],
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

        let mut spec = DeploymentLikeSpec::new(pod_template);
        if let Some(r) = replicas {
            spec = spec.with_replicas(r);
        }

        let gvk = GroupVersionKind::new("apps", "v1", "Deployment");
        let meta = ObjectMeta::new(name);
        let raw = serde_json::json!({});
        let k8s_obj = KubeObject::with_typed(gvk, meta, raw, TypedSpec::DeploymentLike(spec));

        let obj_meta = ObjectMetadata::new("test.yaml", vec![]);
        Object::new(obj_meta, k8s_obj)
    }

    #[test]
    fn test_pod_template_spec() {
        let obj = create_test_deployment("test", Some(3));
        let template = pod_template_spec(&obj);
        assert!(template.is_some());
    }

    #[test]
    fn test_pod_spec() {
        let obj = create_test_deployment("test", Some(3));
        let spec = pod_spec(&obj);
        assert!(spec.is_some());
        assert_eq!(spec.unwrap().containers.len(), 1);
    }

    #[test]
    fn test_containers() {
        let obj = create_test_deployment("test", Some(3));
        let containers: Vec<_> = containers(&obj).collect();
        // Should have 2 containers: 1 regular + 1 init
        assert_eq!(containers.len(), 2);
    }

    #[test]
    fn test_regular_containers() {
        let obj = create_test_deployment("test", Some(3));
        let containers: Vec<_> = regular_containers(&obj).collect();
        assert_eq!(containers.len(), 1);
    }

    #[test]
    fn test_init_containers() {
        let obj = create_test_deployment("test", Some(3));
        let containers: Vec<_> = init_containers(&obj).collect();
        assert_eq!(containers.len(), 1);
    }

    #[test]
    fn test_replicas() {
        let obj = create_test_deployment("test", Some(3));
        assert_eq!(replicas(&obj), Some(3));

        let obj_no_replicas = create_test_deployment("test", None);
        assert_eq!(replicas(&obj_no_replicas), None);
    }

    #[test]
    fn test_has_containers() {
        let obj = create_test_deployment("test", Some(3));
        assert!(has_containers(&obj));
    }

    #[test]
    fn test_container_count() {
        let obj = create_test_deployment("test", Some(3));
        assert_eq!(container_count(&obj), 2); // 1 regular + 1 init
    }

    #[test]
    fn test_is_workload() {
        let obj = create_test_deployment("test", Some(3));
        assert!(is_workload(&obj));
    }
}
