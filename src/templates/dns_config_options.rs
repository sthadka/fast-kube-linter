//! DNS config options check template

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
            if let Some(dns_config) = &spec.pod_template.spec.dns_config {
                // Check for unsafe DNS options
                for option in &dns_config.options {
                    if option.name == "ndots" {
                        if let Some(value) = &option.value {
                            if let Ok(ndots) = value.parse::<i32>() {
                                if ndots > 5 {
                                    return vec![Diagnostic::new(format!(
                                        "Pod uses high ndots value: {} (>5 can cause performance issues)",
                                        ndots
                                    ))];
                                }
                            }
                        }
                    }
                }
            }
        }
        Vec::new()
    }))
}

pub fn dns_config_options_template() -> Template {
    Template::new(
        "dns-config-options",
        "Safe DNS Config Options",
        "Checks for potentially unsafe DNS configuration options",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(dns_config_options_template);
