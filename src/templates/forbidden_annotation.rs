//! Forbidden annotation check template

use crate::check::{CheckFn, ParamType, ParameterDesc, Template};
use crate::diagnostic::Diagnostic;
use crate::matcher::StringMatcher;
use serde::Deserialize;
use std::any::Any;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ForbiddenAnnotationParams {
    #[serde(default)]
    block_list: Vec<String>,
}

fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let params: ForbiddenAnnotationParams = serde_json::from_value(params)?;
    Ok(Box::new(params))
}

fn instantiate(params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    let params = params.downcast::<ForbiddenAnnotationParams>()
        .map_err(|_| anyhow::anyhow!("Failed to downcast params"))?;
    
    let matcher = StringMatcher::new(Vec::new(), params.block_list)?;
    
    Ok(Box::new(move |_ctx, object| {
        let mut diagnostics = Vec::new();

        for (key, _value) in &object.k8s_object.metadata.annotations {
            if matcher.is_blocked(key) {
                diagnostics.push(Diagnostic::new(format!(
                    "Object has forbidden annotation '{}'",
                    key
                )));
            }
        }

        diagnostics
    }))
}

pub fn forbidden_annotation_template() -> Template {
    Template::new(
        "forbidden-annotation",
        "Forbidden Annotations",
        "Checks that objects don't have forbidden annotations",
    )
    .supports("Any")
    .parameter(ParameterDesc::required(
        "blockList",
        ParamType::StringArray,
        "Regex patterns for annotation keys to block",
    ))
    .build(parse_params, instantiate)
}

crate::register_template!(forbidden_annotation_template);
