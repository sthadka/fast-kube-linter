//! Container capabilities check template

use crate::check::{CheckFn, ParamType, ParameterDesc, Template};
use crate::diagnostic::Diagnostic;
use crate::extract;
use serde::Deserialize;
use std::any::Any;
use std::collections::HashSet;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapabilitiesParams {
    #[serde(default)]
    forbidden_capabilities: Vec<String>,
    #[serde(default)]
    required_drop_capabilities: Vec<String>,
}

fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let params: CapabilitiesParams = serde_json::from_value(params)?;
    Ok(Box::new(params))
}

fn instantiate(params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    let params = params.downcast::<CapabilitiesParams>()
        .map_err(|_| anyhow::anyhow!("Failed to downcast params"))?;

    let forbidden: HashSet<String> = params.forbidden_capabilities.into_iter().collect();
    let required_drop: HashSet<String> = params.required_drop_capabilities.into_iter().collect();

    Ok(Box::new(move |_ctx, object| {
        let mut diagnostics = Vec::new();

        for container in extract::containers(object) {
            if let Some(security_context) = &container.security_context {
                if let Some(capabilities) = &security_context.capabilities {
                    // Check for forbidden capabilities being added
                    for cap in &capabilities.add {
                        if forbidden.contains(cap) {
                            diagnostics.push(Diagnostic::new(format!(
                                "Container '{}' adds forbidden capability '{}'",
                                container.name, cap
                            )));
                        }
                    }

                    // Check for required drops
                    let dropped: HashSet<_> = capabilities.drop.iter().collect();
                    for required in &required_drop {
                        if !dropped.contains(required) {
                            diagnostics.push(Diagnostic::new(format!(
                                "Container '{}' does not drop required capability '{}'",
                                container.name, required
                            )));
                        }
                    }
                } else if !required_drop.is_empty() {
                    diagnostics.push(Diagnostic::new(format!(
                        "Container '{}' does not specify capabilities (required to drop: {})",
                        container.name,
                        required_drop.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
                    )));
                }
            }
        }

        diagnostics
    }))
}

pub fn container_capabilities_template() -> Template {
    Template::new(
        "container-capabilities",
        "Container Capabilities",
        "Checks that containers don't add forbidden capabilities and drop required ones",
    )
    .supports("DeploymentLike")
    .parameter(ParameterDesc::optional(
        "forbiddenCapabilities",
        ParamType::StringArray,
        "List of capabilities that must not be added",
        serde_json::json!([]),
    ))
    .parameter(ParameterDesc::optional(
        "requiredDropCapabilities",
        ParamType::StringArray,
        "List of capabilities that must be dropped",
        serde_json::json!([]),
    ))
    .build(parse_params, instantiate)
}

crate::register_template!(container_capabilities_template);
