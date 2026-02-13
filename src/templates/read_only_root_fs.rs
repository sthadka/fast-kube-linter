//! Read-only root filesystem check template
//!
//! This template checks that containers have read-only root filesystems,
//! which prevents malicious processes from writing to the container's
//! root filesystem.

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::templates::util::per_container_check;
use serde::Deserialize;
use std::any::Any;

/// Parameters for the read-only root filesystem check
#[derive(Debug, Clone, Deserialize)]
struct ReadOnlyRootFsParams {
    // No parameters for this simple check
}

impl Default for ReadOnlyRootFsParams {
    fn default() -> Self {
        Self {}
    }
}

/// Parse and validate parameters
fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let parsed: ReadOnlyRootFsParams = if params.is_null() {
        ReadOnlyRootFsParams::default()
    } else {
        serde_json::from_value(params)?
    };

    Ok(Box::new(parsed))
}

/// Instantiate the read-only root filesystem check
fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(per_container_check(|container| {
        // Check if the container has read-only root filesystem enabled
        if let Some(security_context) = &container.security_context {
            if security_context.read_only_root_filesystem != Some(true) {
                return vec![Diagnostic::new(format!(
                    "Container '{}' does not have a read-only root filesystem",
                    container.name
                ))];
            }
        } else {
            // No security context means read-only root filesystem is not set
            return vec![Diagnostic::new(format!(
                "Container '{}' does not have a security context with read-only root filesystem",
                container.name
            ))];
        }

        Vec::new()
    }))
}

/// Create the read-only root filesystem check template
pub fn read_only_root_fs_template() -> Template {
    Template::new(
        "read-only-root-filesystem",
        "Read-only Root Filesystem",
        "Checks that containers have read-only root filesystems to prevent unauthorized writes",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

// Register the template
crate::register_template!(read_only_root_fs_template);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{LintContext, LintContextImpl, Object, ObjectMetadata};
    use crate::k8s_types::{
        Container, DeploymentLikeSpec, GroupVersionKind, KubeObject, ObjectMeta, PodSpec,
        PodTemplateSpec, SecurityContext, TypedSpec,
    };

    fn create_test_pod_with_security_context(
        container_name: &str,
        read_only_root_filesystem: Option<bool>,
        has_security_context: bool,
    ) -> Object {
        let container = Container {
            name: container_name.to_string(),
            image: Some("nginx:1.19".to_string()),
            security_context: if has_security_context {
                Some(SecurityContext {
                    privileged: None,
                    read_only_root_filesystem,
                    allow_privilege_escalation: None,
                    run_as_non_root: None,
                    run_as_user: None,
                    run_as_group: None,
                    capabilities: None,
                    se_linux_options: None,
                    proc_mount: None,
                })
            } else {
                None
            },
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
                containers: vec![container],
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

        let spec = DeploymentLikeSpec::new(pod_template);
        let gvk = GroupVersionKind::new("apps", "v1", "Deployment");
        let meta = ObjectMeta::new("test-deployment");
        let raw = serde_json::json!({});

        let k8s_obj = KubeObject {
            gvk,
            metadata: meta,
            raw,
            typed: Some(TypedSpec::DeploymentLike(spec)),
        };

        let obj_meta = ObjectMetadata::new("test.yaml", vec![]);
        Object::new(obj_meta, k8s_obj)
    }

    #[test]
    fn test_template_registration() {
        let template = read_only_root_fs_template();
        assert_eq!(template.key, "read-only-root-filesystem");
        assert_eq!(template.human_name, "Read-only Root Filesystem");
        assert!(template
            .supported_object_kinds
            .contains(&"DeploymentLike".to_string()));
    }

    #[test]
    fn test_detects_missing_read_only_root_filesystem() {
        let obj = create_test_pod_with_security_context("nginx", Some(false), true);
        let ctx = LintContextImpl::new();

        let check = instantiate(Box::new(ReadOnlyRootFsParams::default())).unwrap();
        let diagnostics = check(&ctx as &dyn LintContext, &obj);

        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("nginx"));
        assert!(diagnostics[0].message.contains("read-only root filesystem"));
    }

    #[test]
    fn test_detects_no_security_context() {
        let obj = create_test_pod_with_security_context("nginx", None, false);
        let ctx = LintContextImpl::new();

        let check = instantiate(Box::new(ReadOnlyRootFsParams::default())).unwrap();
        let diagnostics = check(&ctx as &dyn LintContext, &obj);

        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("nginx"));
        assert!(diagnostics[0].message.contains("security context"));
    }

    #[test]
    fn test_does_not_flag_when_read_only_set() {
        let obj = create_test_pod_with_security_context("nginx", Some(true), true);
        let ctx = LintContextImpl::new();

        let check = instantiate(Box::new(ReadOnlyRootFsParams::default())).unwrap();
        let diagnostics = check(&ctx as &dyn LintContext, &obj);

        assert_eq!(diagnostics.len(), 0);
    }

    #[test]
    fn test_detects_unset_read_only_in_security_context() {
        let obj = create_test_pod_with_security_context("nginx", None, true);
        let ctx = LintContextImpl::new();

        let check = instantiate(Box::new(ReadOnlyRootFsParams::default())).unwrap();
        let diagnostics = check(&ctx as &dyn LintContext, &obj);

        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("nginx"));
    }
}
