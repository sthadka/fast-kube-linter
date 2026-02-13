//! Priority class check template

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
            if spec.pod_template.spec.priority_class_name.is_none() {
                return vec![Diagnostic::new(
                    "Pod does not specify a priorityClassName".to_string()
                )];
            }
        }
        Vec::new()
    }))
}

pub fn priority_class_template() -> Template {
    Template::new(
        "priority-class",
        "Priority Class Required",
        "Checks that pods specify a priority class for scheduling",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(priority_class_template);
