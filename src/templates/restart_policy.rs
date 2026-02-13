//! Restart policy check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        if let Some(TypedSpec::DeploymentLike(spec)) = &object.k8s_object.typed {
            if let Some(policy) = &spec.pod_template.spec.restart_policy {
                if policy != "Always" {
                    return vec![Diagnostic::new(format!(
                        "Pod has non-standard restartPolicy '{}' (expected 'Always')",
                        policy
                    ))];
                }
            }
        }
        Vec::new()
    }))
}

pub fn restart_policy_template() -> Template {
    Template::new(
        "restart-policy",
        "Restart Policy Always",
        "Checks that pods use 'Always' restart policy for deployments",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(restart_policy_template);
