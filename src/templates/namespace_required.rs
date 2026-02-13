//! Namespace required check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        if object.k8s_object.metadata.namespace.is_none() {
            vec![Diagnostic::new("Object does not specify a namespace".to_string())]
        } else {
            Vec::new()
        }
    }))
}

pub fn namespace_required_template() -> Template {
    Template::new(
        "namespace-required",
        "Namespace Required",
        "Checks that objects specify a namespace",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(namespace_required_template);
