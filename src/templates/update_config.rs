//! Update config (rolling update strategy) check template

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
            // Check if update strategy is specified
            // This is a placeholder check - would need more detailed strategy info in TypedSpec
            // For now, just ensure deployment has reasonable defaults
            
            // Check if replicas is set and > 0 for update strategies to make sense
            if let Some(replicas) = spec.replicas {
                if replicas == 0 {
                    return vec![Diagnostic::new(
                        "Deployment has replicas set to 0, update strategy will not apply".to_string()
                    )];
                }
            }
        }

        Vec::new()
    }))
}

pub fn update_config_template() -> Template {
    Template::new(
        "update-config",
        "Update Configuration",
        "Checks deployment update configuration",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(update_config_template);
