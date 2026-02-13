//! Image pull policy check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::templates::util::per_container_check;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(per_container_check(|container| {
        // Check if image pull policy is set to Always or IfNotPresent
        if let Some(policy) = &container.image_pull_policy {
            if policy != "Always" && policy != "IfNotPresent" {
                return vec![Diagnostic::new(format!(
                    "Container '{}' has invalid imagePullPolicy '{}' (should be 'Always' or 'IfNotPresent')",
                    container.name, policy
                ))];
            }
        } else {
            // If using latest tag or no tag, should have explicit pull policy
            if let Some(image) = &container.image {
                if image.ends_with(":latest") || !image.contains(':') {
                    return vec![Diagnostic::new(format!(
                        "Container '{}' uses :latest tag or no tag but does not specify imagePullPolicy",
                        container.name
                    ))];
                }
            }
        }
        Vec::new()
    }))
}

pub fn image_pull_policy_template() -> Template {
    Template::new(
        "image-pull-policy",
        "Image Pull Policy",
        "Checks that containers have appropriate imagePullPolicy set",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(image_pull_policy_template);
