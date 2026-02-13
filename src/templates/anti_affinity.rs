//! Anti-affinity check template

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
            if spec.replicas.unwrap_or(1) > 1 {
                if let Some(affinity) = &spec.pod_template.spec.affinity {
                    // Check if pod anti-affinity is configured
                    if affinity.pod_anti_affinity.is_none() {
                        return vec![Diagnostic::new(
                            "Deployment with multiple replicas should use pod anti-affinity".to_string()
                        )];
                    }
                } else {
                    return vec![Diagnostic::new(
                        "Deployment with multiple replicas should use pod anti-affinity".to_string()
                    )];
                }
            }
        }
        Vec::new()
    }))
}

pub fn anti_affinity_template() -> Template {
    Template::new(
        "anti-affinity",
        "Anti-Affinity for HA",
        "Checks that deployments with multiple replicas use anti-affinity",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(anti_affinity_template);
