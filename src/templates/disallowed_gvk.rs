//! Disallowed GroupVersionKind check template

use crate::check::{CheckFn, ParamType, ParameterDesc, Template};
use crate::diagnostic::Diagnostic;
use serde::Deserialize;
use std::any::Any;
use std::collections::HashSet;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DisallowedGvkParams {
    disallowed_kinds: Vec<String>,
}

fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let params: DisallowedGvkParams = serde_json::from_value(params)?;
    Ok(Box::new(params))
}

fn instantiate(params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    let params = params.downcast::<DisallowedGvkParams>()
        .map_err(|_| anyhow::anyhow!("Failed to downcast params"))?;
    
    let disallowed: HashSet<String> = params.disallowed_kinds.into_iter().collect();
    
    Ok(Box::new(move |_ctx, object| {
        if disallowed.contains(&object.k8s_object.gvk.kind) {
            return vec![Diagnostic::new(format!(
                "Disallowed resource kind '{}'",
                object.k8s_object.gvk.kind
            ))];
        }
        Vec::new()
    }))
}

pub fn disallowed_gvk_template() -> Template {
    Template::new(
        "disallowed-gvk",
        "Disallowed Resource Kinds",
        "Checks that disallowed resource kinds are not used",
    )
    .supports("Any")
    .parameter(ParameterDesc::required(
        "disallowedKinds",
        ParamType::StringArray,
        "List of Kubernetes resource kinds that are not allowed",
    ))
    .build(parse_params, instantiate)
}

crate::register_template!(disallowed_gvk_template);
