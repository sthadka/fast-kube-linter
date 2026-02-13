//! Node affinity check template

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
            // Check if node selector or node affinity is used
            let has_node_selector = !spec.pod_template.spec.node_selector.is_empty();
            let has_node_affinity = spec.pod_template.spec.affinity.as_ref()
                .and_then(|a| a.node_affinity.as_ref())
                .is_some();

            if !has_node_selector && !has_node_affinity {
                return vec![Diagnostic::new(
                    "Pod does not specify node selection constraints (nodeSelector or nodeAffinity)".to_string()
                )];
            }
        }
        Vec::new()
    }))
}

pub fn node_affinity_template() -> Template {
    Template::new(
        "node-affinity",
        "Node Selection Required",
        "Checks that pods specify node selection constraints",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(node_affinity_template);
