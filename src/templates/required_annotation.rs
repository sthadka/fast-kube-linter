//! Required annotation check template

use crate::check::{CheckFn, ParamType, ParameterDesc, Template};
use crate::diagnostic::Diagnostic;
use serde::Deserialize;
use std::any::Any;

#[derive(Debug, Deserialize)]
struct RequiredAnnotationParams {
    key: String,
}

fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let params: RequiredAnnotationParams = serde_json::from_value(params)?;
    Ok(Box::new(params))
}

fn instantiate(params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    let params = params.downcast::<RequiredAnnotationParams>()
        .map_err(|_| anyhow::anyhow!("Failed to downcast params"))?;
    
    let key = params.key.clone();
    
    Ok(Box::new(move |_ctx, object| {
        if !object.k8s_object.metadata.annotations.contains_key(&key) {
            return vec![Diagnostic::new(format!(
                "Object is missing required annotation '{}'",
                key
            ))];
        }
        Vec::new()
    }))
}

pub fn required_annotation_template() -> Template {
    Template::new(
        "required-annotation",
        "Required Annotation",
        "Checks that objects have a required annotation",
    )
    .supports("Any")
    .parameter(ParameterDesc::required(
        "key",
        ParamType::String,
        "The annotation key that must be present",
    ))
    .build(parse_params, instantiate)
}

crate::register_template!(required_annotation_template);
