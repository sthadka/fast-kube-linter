//! Service type check template

use crate::check::{CheckFn, ParamType, ParameterDesc, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use serde::Deserialize;
use std::any::Any;
use std::collections::HashSet;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServiceTypeParams {
    forbidden_types: Vec<String>,
}

fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let params: ServiceTypeParams = serde_json::from_value(params)?;
    Ok(Box::new(params))
}

fn instantiate(params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    let params = params.downcast::<ServiceTypeParams>()
        .map_err(|_| anyhow::anyhow!("Failed to downcast params"))?;
    
    let forbidden: HashSet<String> = params.forbidden_types.into_iter().collect();
    
    Ok(Box::new(move |_ctx, object| {
        if let Some(TypedSpec::Service(svc_spec)) = &object.k8s_object.typed {
            if let Some(svc_type) = &svc_spec.service_type {
                if forbidden.contains(svc_type) {
                    return vec![Diagnostic::new(format!(
                        "Service uses forbidden type '{}'",
                        svc_type
                    ))];
                }
            }
        }

        Vec::new()
    }))
}

pub fn service_type_template() -> Template {
    Template::new(
        "service-type",
        "Service Type Validation",
        "Checks that services don't use forbidden types (e.g., LoadBalancer, NodePort)",
    )
    .supports("Service")
    .parameter(ParameterDesc::required(
        "forbiddenTypes",
        ParamType::StringArray,
        "List of forbidden service types (e.g., LoadBalancer, NodePort)",
    ))
    .build(parse_params, instantiate)
}

crate::register_template!(service_type_template);
