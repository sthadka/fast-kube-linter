//! Utility functions for template implementations
//!
//! This module provides helper functions that reduce boilerplate when
//! implementing check templates, particularly for common patterns like
//! checking all containers in a pod template.

use crate::check::CheckFn;
use crate::diagnostic::Diagnostic;
use crate::k8s_types::{Container, TypedSpec};

/// Create a check that runs on every container in a pod template
///
/// This helper extracts all containers (both regular and init containers)
/// from DeploymentLike objects and runs the provided check function on each.
///
/// # Example
///
/// ```
/// use fast_kube_linter::templates::util::per_container_check;
/// use fast_kube_linter::diagnostic::Diagnostic;
///
/// let check = per_container_check(|container| {
///     if let Some(sec_ctx) = &container.security_context {
///         if sec_ctx.privileged == Some(true) {
///             return vec![Diagnostic::new(format!(
///                 "Container '{}' is privileged",
///                 container.name
///             ))];
///         }
///     }
///     Vec::new()
/// });
/// ```
pub fn per_container_check<F>(check_fn: F) -> CheckFn
where
    F: Fn(&Container) -> Vec<Diagnostic> + Send + Sync + 'static,
{
    Box::new(move |_ctx, object| {
        let mut diagnostics = Vec::new();

        // Only check objects with DeploymentLike typed specs
        if let Some(TypedSpec::DeploymentLike(spec)) = &object.k8s_object.typed {
            // Check regular containers
            for container in &spec.pod_template.spec.containers {
                diagnostics.extend(check_fn(container));
            }

            // Check init containers
            for container in &spec.pod_template.spec.init_containers {
                diagnostics.extend(check_fn(container));
            }
        }

        diagnostics
    })
}

/// Create a check that runs only on non-init containers
///
/// This is similar to `per_container_check` but skips init containers.
/// Useful for checks that only make sense for long-running containers.
pub fn per_non_init_container_check<F>(check_fn: F) -> CheckFn
where
    F: Fn(&Container) -> Vec<Diagnostic> + Send + Sync + 'static,
{
    Box::new(move |_ctx, object| {
        let mut diagnostics = Vec::new();

        if let Some(TypedSpec::DeploymentLike(spec)) = &object.k8s_object.typed {
            for container in &spec.pod_template.spec.containers {
                diagnostics.extend(check_fn(container));
            }
        }

        diagnostics
    })
}

/// Create a check that runs only on init containers
///
/// This is similar to `per_container_check` but only checks init containers.
pub fn per_init_container_check<F>(check_fn: F) -> CheckFn
where
    F: Fn(&Container) -> Vec<Diagnostic> + Send + Sync + 'static,
{
    Box::new(move |_ctx, object| {
        let mut diagnostics = Vec::new();

        if let Some(TypedSpec::DeploymentLike(spec)) = &object.k8s_object.typed {
            for container in &spec.pod_template.spec.init_containers {
                diagnostics.extend(check_fn(container));
            }
        }

        diagnostics
    })
}

// Common matcher functions

/// Check if the object uses host network
///
/// Returns `true` if the pod spec has `hostNetwork: true`.
pub fn is_host_network(object: &crate::context::Object) -> bool {
    if let Some(TypedSpec::DeploymentLike(spec)) = &object.k8s_object.typed {
        spec.pod_template.spec.host_network
    } else {
        false
    }
}

/// Check if the object uses host PID namespace
///
/// Returns `true` if the pod spec has `hostPID: true`.
pub fn is_host_pid(object: &crate::context::Object) -> bool {
    if let Some(TypedSpec::DeploymentLike(spec)) = &object.k8s_object.typed {
        spec.pod_template.spec.host_pid
    } else {
        false
    }
}

/// Check if the object uses host IPC namespace
///
/// Returns `true` if the pod spec has `hostIPC: true`.
pub fn is_host_ipc(object: &crate::context::Object) -> bool {
    if let Some(TypedSpec::DeploymentLike(spec)) = &object.k8s_object.typed {
        spec.pod_template.spec.host_ipc
    } else {
        false
    }
}

/// Check if any container in the object is privileged
///
/// Returns `true` if at least one container (regular or init) has `privileged: true`.
pub fn has_privileged_containers(object: &crate::context::Object) -> bool {
    if let Some(TypedSpec::DeploymentLike(spec)) = &object.k8s_object.typed {
        // Check regular containers
        for container in &spec.pod_template.spec.containers {
            if let Some(security_context) = &container.security_context {
                if security_context.privileged == Some(true) {
                    return true;
                }
            }
        }

        // Check init containers
        for container in &spec.pod_template.spec.init_containers {
            if let Some(security_context) = &container.security_context {
                if security_context.privileged == Some(true) {
                    return true;
                }
            }
        }
    }

    false
}

// Helper functions for diagnostics

/// Create a diagnostic message for a container
///
/// Formats the message as "Container '{name}': {message}".
pub fn make_container_diagnostic(container_name: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(format!("Container '{}': {}", container_name, message.into()))
}

/// Create a diagnostic message for a pod
///
/// Formats the message as "Pod: {message}".
pub fn make_pod_diagnostic(message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(format!("Pod: {}", message.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{LintContext, LintContextImpl, Object, ObjectMetadata};
    use crate::k8s_types::{
        Container, DeploymentLikeSpec, GroupVersionKind, KubeObject, ObjectMeta, PodSpec,
        PodTemplateSpec, SecurityContext,
    };

    fn create_test_object_with_containers(
        containers: Vec<Container>,
        init_containers: Vec<Container>,
    ) -> Object {
        let pod_template = PodTemplateSpec {
            metadata: None,
            spec: PodSpec {
                containers,
                init_containers,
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

        let spec = DeploymentLikeSpec::new(pod_template);
        let gvk = GroupVersionKind::new("apps", "v1", "Deployment");
        let meta = ObjectMeta::new("test-deployment");
        let raw = serde_json::json!({});

        let k8s_obj = KubeObject::new(gvk, meta, raw);
        let k8s_obj = KubeObject {
            typed: Some(TypedSpec::DeploymentLike(spec)),
            ..k8s_obj
        };

        let obj_meta = ObjectMetadata::new("test.yaml", vec![]);
        Object::new(obj_meta, k8s_obj)
    }

    #[test]
    fn test_per_container_check() {
        let container1 = Container {
            name: "container1".to_string(),
            image: Some("nginx:1.19".to_string()),
            security_context: Some(SecurityContext {
                privileged: Some(true),
                read_only_root_filesystem: None,
                allow_privilege_escalation: None,
                run_as_non_root: None,
                run_as_user: None,
                run_as_group: None,
                capabilities: None,
                se_linux_options: None,
                proc_mount: None,
            }),
            image_pull_policy: None,
            resources: None,
            ports: Vec::new(),
            env: Vec::new(),
            volume_mounts: Vec::new(),
            liveness_probe: None,
            readiness_probe: None,
            startup_probe: None,
        };

        let container2 = Container {
            name: "container2".to_string(),
            image: Some("busybox".to_string()),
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

        let init_container = Container {
            name: "init".to_string(),
            image: Some("init:1.0".to_string()),
            security_context: Some(SecurityContext {
                privileged: Some(true),
                read_only_root_filesystem: None,
                allow_privilege_escalation: None,
                run_as_non_root: None,
                run_as_user: None,
                run_as_group: None,
                capabilities: None,
                se_linux_options: None,
                proc_mount: None,
            }),
            image_pull_policy: None,
            resources: None,
            ports: Vec::new(),
            env: Vec::new(),
            volume_mounts: Vec::new(),
            liveness_probe: None,
            readiness_probe: None,
            startup_probe: None,
        };

        let obj = create_test_object_with_containers(
            vec![container1, container2],
            vec![init_container],
        );

        let ctx = LintContextImpl::new();

        // Check that counts privileged containers
        let check = per_container_check(|container| {
            if let Some(sec_ctx) = &container.security_context {
                if sec_ctx.privileged == Some(true) {
                    return vec![Diagnostic::new(format!(
                        "Container '{}' is privileged",
                        container.name
                    ))];
                }
            }
            Vec::new()
        });

        let diagnostics = check(&ctx as &dyn LintContext, &obj);
        // Should find 2 privileged containers (1 regular + 1 init)
        assert_eq!(diagnostics.len(), 2);
    }

    #[test]
    fn test_per_non_init_container_check() {
        let container = Container {
            name: "container1".to_string(),
            image: Some("nginx:1.19".to_string()),
            security_context: Some(SecurityContext {
                privileged: Some(true),
                read_only_root_filesystem: None,
                allow_privilege_escalation: None,
                run_as_non_root: None,
                run_as_user: None,
                run_as_group: None,
                capabilities: None,
                se_linux_options: None,
                proc_mount: None,
            }),
            image_pull_policy: None,
            resources: None,
            ports: Vec::new(),
            env: Vec::new(),
            volume_mounts: Vec::new(),
            liveness_probe: None,
            readiness_probe: None,
            startup_probe: None,
        };

        let init_container = Container {
            name: "init".to_string(),
            image: Some("init:1.0".to_string()),
            security_context: Some(SecurityContext {
                privileged: Some(true),
                read_only_root_filesystem: None,
                allow_privilege_escalation: None,
                run_as_non_root: None,
                run_as_user: None,
                run_as_group: None,
                capabilities: None,
                se_linux_options: None,
                proc_mount: None,
            }),
            image_pull_policy: None,
            resources: None,
            ports: Vec::new(),
            env: Vec::new(),
            volume_mounts: Vec::new(),
            liveness_probe: None,
            readiness_probe: None,
            startup_probe: None,
        };

        let obj = create_test_object_with_containers(vec![container], vec![init_container]);

        let ctx = LintContextImpl::new();

        let check = per_non_init_container_check(|container| {
            if let Some(sec_ctx) = &container.security_context {
                if sec_ctx.privileged == Some(true) {
                    return vec![Diagnostic::new(format!(
                        "Container '{}' is privileged",
                        container.name
                    ))];
                }
            }
            Vec::new()
        });

        let diagnostics = check(&ctx as &dyn LintContext, &obj);
        // Should only find 1 privileged container (not the init container)
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("container1"));
    }

    #[test]
    fn test_per_init_container_check() {
        let container = Container {
            name: "container1".to_string(),
            image: Some("nginx:1.19".to_string()),
            security_context: Some(SecurityContext {
                privileged: Some(true),
                read_only_root_filesystem: None,
                allow_privilege_escalation: None,
                run_as_non_root: None,
                run_as_user: None,
                run_as_group: None,
                capabilities: None,
                se_linux_options: None,
                proc_mount: None,
            }),
            image_pull_policy: None,
            resources: None,
            ports: Vec::new(),
            env: Vec::new(),
            volume_mounts: Vec::new(),
            liveness_probe: None,
            readiness_probe: None,
            startup_probe: None,
        };

        let init_container = Container {
            name: "init".to_string(),
            image: Some("init:1.0".to_string()),
            security_context: Some(SecurityContext {
                privileged: Some(true),
                read_only_root_filesystem: None,
                allow_privilege_escalation: None,
                run_as_non_root: None,
                run_as_user: None,
                run_as_group: None,
                capabilities: None,
                se_linux_options: None,
                proc_mount: None,
            }),
            image_pull_policy: None,
            resources: None,
            ports: Vec::new(),
            env: Vec::new(),
            volume_mounts: Vec::new(),
            liveness_probe: None,
            readiness_probe: None,
            startup_probe: None,
        };

        let obj = create_test_object_with_containers(vec![container], vec![init_container]);

        let ctx = LintContextImpl::new();

        let check = per_init_container_check(|container| {
            if let Some(sec_ctx) = &container.security_context {
                if sec_ctx.privileged == Some(true) {
                    return vec![Diagnostic::new(format!(
                        "Container '{}' is privileged",
                        container.name
                    ))];
                }
            }
            Vec::new()
        });

        let diagnostics = check(&ctx as &dyn LintContext, &obj);
        // Should only find 1 privileged init container
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("init"));
    }

    #[test]
    fn test_is_host_network() {
        let container = Container {
            name: "test".to_string(),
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

        let mut obj = create_test_object_with_containers(vec![container], vec![]);

        // Should be false by default
        assert!(!is_host_network(&obj));

        // Enable host network
        if let Some(TypedSpec::DeploymentLike(spec)) = &mut obj.k8s_object.typed {
            spec.pod_template.spec.host_network = true;
        }

        assert!(is_host_network(&obj));
    }

    #[test]
    fn test_is_host_pid() {
        let container = Container {
            name: "test".to_string(),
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

        let mut obj = create_test_object_with_containers(vec![container], vec![]);

        assert!(!is_host_pid(&obj));

        if let Some(TypedSpec::DeploymentLike(spec)) = &mut obj.k8s_object.typed {
            spec.pod_template.spec.host_pid = true;
        }

        assert!(is_host_pid(&obj));
    }

    #[test]
    fn test_is_host_ipc() {
        let container = Container {
            name: "test".to_string(),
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

        let mut obj = create_test_object_with_containers(vec![container], vec![]);

        assert!(!is_host_ipc(&obj));

        if let Some(TypedSpec::DeploymentLike(spec)) = &mut obj.k8s_object.typed {
            spec.pod_template.spec.host_ipc = true;
        }

        assert!(is_host_ipc(&obj));
    }

    #[test]
    fn test_has_privileged_containers() {
        let container = Container {
            name: "test".to_string(),
            image: Some("nginx:1.19".to_string()),
            security_context: Some(SecurityContext {
                privileged: Some(true),
                read_only_root_filesystem: None,
                allow_privilege_escalation: None,
                run_as_non_root: None,
                run_as_user: None,
                run_as_group: None,
                capabilities: None,
                se_linux_options: None,
                proc_mount: None,
            }),
            image_pull_policy: None,
            resources: None,
            ports: Vec::new(),
            env: Vec::new(),
            volume_mounts: Vec::new(),
            liveness_probe: None,
            readiness_probe: None,
            startup_probe: None,
        };

        let obj = create_test_object_with_containers(vec![container], vec![]);
        assert!(has_privileged_containers(&obj));

        // Test without privileged containers
        let safe_container = Container {
            name: "safe".to_string(),
            image: Some("nginx:1.19".to_string()),
            security_context: Some(SecurityContext {
                privileged: Some(false),
                read_only_root_filesystem: None,
                allow_privilege_escalation: None,
                run_as_non_root: None,
                run_as_user: None,
                run_as_group: None,
                capabilities: None,
                se_linux_options: None,
                proc_mount: None,
            }),
            image_pull_policy: None,
            resources: None,
            ports: Vec::new(),
            env: Vec::new(),
            volume_mounts: Vec::new(),
            liveness_probe: None,
            readiness_probe: None,
            startup_probe: None,
        };

        let safe_obj = create_test_object_with_containers(vec![safe_container], vec![]);
        assert!(!has_privileged_containers(&safe_obj));
    }

    #[test]
    fn test_make_container_diagnostic() {
        let diag = make_container_diagnostic("nginx", "is using latest tag");
        assert_eq!(diag.message, "Container 'nginx': is using latest tag");
    }

    #[test]
    fn test_make_pod_diagnostic() {
        let diag = make_pod_diagnostic("uses host network");
        assert_eq!(diag.message, "Pod: uses host network");
    }
}
