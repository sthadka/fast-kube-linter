//! Privilege escalation check template
//!
//! This template checks that containers don't allow privilege escalation.

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::templates::util::per_container_check;
use std::any::Any;

/// Parse parameters (none required for this check)
fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

/// Instantiate the privilege escalation check
fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(per_container_check(|container| {
        if let Some(security_context) = &container.security_context {
            // Check if allowPrivilegeEscalation is explicitly set to true
            // Note: If not set, it defaults to true when privileged=true, false otherwise
            if security_context.allow_privilege_escalation == Some(true) {
                return vec![Diagnostic::new(format!(
                    "Container '{}' allows privilege escalation",
                    container.name
                ))];
            }
        } else {
            // No security context means default behavior (which may allow escalation)
            return vec![Diagnostic::new(format!(
                "Container '{}' does not have a security context with allowPrivilegeEscalation set to false",
                container.name
            ))];
        }

        Vec::new()
    }))
}

/// Create the privilege escalation check template
pub fn privilege_escalation_template() -> Template {
    Template::new(
        "privilege-escalation",
        "No Privilege Escalation",
        "Checks that containers have allowPrivilegeEscalation set to false",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(privilege_escalation_template);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{LintContext, LintContextImpl, Object, ObjectMetadata};
    use crate::k8s_types::{
        Container, DeploymentLikeSpec, GroupVersionKind, KubeObject, ObjectMeta, PodSpec,
        PodTemplateSpec, SecurityContext, TypedSpec,
    };

    fn create_test_pod_with_escalation(allow_escalation: Option<bool>) -> Object {
        let container = Container {
            name: "nginx".to_string(),
            image: Some("nginx:1.19".to_string()),
            security_context: Some(SecurityContext {
                privileged: None,
                read_only_root_filesystem: None,
                run_as_non_root: None,
                run_as_user: None,
                run_as_group: None,
                capabilities: None,
                allow_privilege_escalation: allow_escalation,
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
        let k8s_obj = KubeObject::with_typed(gvk, meta, raw, TypedSpec::DeploymentLike(spec));

        let obj_meta = ObjectMetadata::new("test.yaml", vec![]);
        Object::new(obj_meta, k8s_obj)
    }

    #[test]
    fn test_detects_privilege_escalation_allowed() {
        let obj = create_test_pod_with_escalation(Some(true));
        let ctx = LintContextImpl::new();

        let check = instantiate(Box::new(())).unwrap();
        let diagnostics = check(&ctx as &dyn LintContext, &obj);

        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("allows privilege escalation"));
    }

    #[test]
    fn test_allows_privilege_escalation_false() {
        let obj = create_test_pod_with_escalation(Some(false));
        let ctx = LintContextImpl::new();

        let check = instantiate(Box::new(())).unwrap();
        let diagnostics = check(&ctx as &dyn LintContext, &obj);

        assert_eq!(diagnostics.len(), 0);
    }
}
