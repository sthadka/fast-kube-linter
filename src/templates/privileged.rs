//! Privileged container check template
//!
//! This template checks for containers running in privileged mode,
//! which gives the container unrestricted access to the host system.

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::templates::util::per_container_check;
use serde::Deserialize;
use std::any::Any;

/// Parameters for the privileged container check
///
/// This check has no parameters - it simply checks if any container
/// has `securityContext.privileged: true`.
#[derive(Debug, Clone, Deserialize)]
struct PrivilegedParams {
    // No parameters for this simple check
}

impl Default for PrivilegedParams {
    fn default() -> Self {
        Self {}
    }
}

/// Parse and validate parameters for the privileged check
fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    // Even though we have no parameters, we still parse to validate
    // that no unexpected parameters were provided
    let parsed: PrivilegedParams = if params.is_null() {
        PrivilegedParams::default()
    } else {
        serde_json::from_value(params)?
    };

    Ok(Box::new(parsed))
}

/// Instantiate the privileged check from parsed parameters
fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    // We don't need to downcast params since we have no parameters
    Ok(per_container_check(|container| {
        // Check if the container has privileged mode enabled
        if let Some(security_context) = &container.security_context {
            if security_context.privileged == Some(true) {
                return vec![Diagnostic::new(format!(
                    "Container '{}' is running in privileged mode",
                    container.name
                ))];
            }
        }

        Vec::new()
    }))
}

/// Create the privileged container check template
pub fn privileged_template() -> Template {
    Template::new(
        "privileged",
        "Privileged Container",
        "Checks for containers running in privileged mode, which grants unrestricted access to the host",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

// Register the template
crate::register_template!(privileged_template);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{LintContextImpl, Object, ObjectMetadata};
    use crate::k8s_types::{
        Container, DeploymentLikeSpec, GroupVersionKind, KubeObject, ObjectMeta, PodSpec,
        PodTemplateSpec, SecurityContext, TypedSpec,
    };

    fn create_test_pod_with_security_context(
        container_name: &str,
        privileged: Option<bool>,
    ) -> Object {
        let container = Container {
            name: container_name.to_string(),
            image: Some("nginx:1.19".to_string()),
            security_context: Some(SecurityContext {
                privileged,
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
    fn test_privileged_template_registration() {
        // Test that the template is registered
        let template = privileged_template();
        assert_eq!(template.key, "privileged");
        assert_eq!(template.human_name, "Privileged Container");
        assert!(template
            .supported_object_kinds
            .contains(&"DeploymentLike".to_string()));
    }

    #[test]
    fn test_detects_privileged_container() {
        let obj = create_test_pod_with_security_context("nginx", Some(true));
        let ctx = LintContextImpl::new();

        let check = instantiate(Box::new(PrivilegedParams::default())).unwrap();
        let diagnostics = check(&ctx as &dyn crate::context::LintContext, &obj);

        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("nginx"));
        assert!(diagnostics[0].message.contains("privileged mode"));
    }

    #[test]
    fn test_does_not_flag_non_privileged_container() {
        let obj = create_test_pod_with_security_context("nginx", Some(false));
        let ctx = LintContextImpl::new();

        let check = instantiate(Box::new(PrivilegedParams::default())).unwrap();
        let diagnostics = check(&ctx as &dyn crate::context::LintContext, &obj);

        assert_eq!(diagnostics.len(), 0);
    }

    #[test]
    fn test_does_not_flag_when_privileged_not_set() {
        let obj = create_test_pod_with_security_context("nginx", None);
        let ctx = LintContextImpl::new();

        let check = instantiate(Box::new(PrivilegedParams::default())).unwrap();
        let diagnostics = check(&ctx as &dyn crate::context::LintContext, &obj);

        // When privileged is not set, it defaults to false, so no diagnostic
        assert_eq!(diagnostics.len(), 0);
    }

    #[test]
    fn test_parse_params_empty() {
        let result = parse_params(serde_json::Value::Null);
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_params_with_empty_object() {
        let result = parse_params(serde_json::json!({}));
        assert!(result.is_ok());
    }
}
