//! Access to resources check template

use crate::check::{CheckFn, ParamType, ParameterDesc, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use serde::Deserialize;
use std::any::Any;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AccessParams {
    resources: Vec<String>,
}

fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let params: AccessParams = serde_json::from_value(params)?;
    Ok(Box::new(params))
}

fn instantiate(params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    let params = params.downcast::<AccessParams>()
        .map_err(|_| anyhow::anyhow!("Failed to downcast params"))?;
    
    let sensitive_resources: Vec<String> = params.resources.clone();
    
    Ok(Box::new(move |_ctx, object| {
        let mut diagnostics = Vec::new();

        if let Some(TypedSpec::RbacRole(role_spec)) = &object.k8s_object.typed {
            // Check each rule
            for (idx, rule) in role_spec.rules.iter().enumerate() {
                // Check if rule grants access to sensitive resources
                for resource in &rule.resources {
                    if sensitive_resources.contains(resource) {
                        let verbs = rule.verbs.join(", ");
                        diagnostics.push(Diagnostic::new(format!(
                            "Role '{}' rule {} grants access to sensitive resource '{}' with verbs: {}",
                            object.k8s_object.metadata.name, idx, resource, verbs
                        )));
                    }
                }
            }
        }

        diagnostics
    }))
}

pub fn access_to_resources_template() -> Template {
    Template::new(
        "access-to-resources",
        "Access to Sensitive Resources",
        "Checks for RBAC rules granting access to specific sensitive resources",
    )
    .supports("RbacRole")
    .parameter(ParameterDesc::required(
        "resources",
        ParamType::StringArray,
        "List of sensitive resource names to check for (e.g., secrets, configmaps)",
    ))
    .build(parse_params, instantiate)
}

crate::register_template!(access_to_resources_template);
