//! Dangling HPA check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::{GroupVersionKind, TypedSpec};
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|ctx, object| {
        if let Some(TypedSpec::Hpa(hpa_spec)) = &object.k8s_object.typed {
            // Get target reference
            let target_name = &hpa_spec.scale_target_ref.name;
            let target_kind = &hpa_spec.scale_target_ref.kind;

            // Check if target exists
            let mut found = false;
            for other in ctx.objects().iter() {
                if other.k8s_object.gvk.kind == *target_kind
                    && other.k8s_object.metadata.name == *target_name
                {
                    found = true;
                    break;
                }
            }

            if !found {
                return vec![Diagnostic::new(format!(
                    "HorizontalPodAutoscaler '{}' targets non-existent {} '{}'",
                    object.k8s_object.metadata.name, target_kind, target_name
                ))];
            }
        }

        Vec::new()
    }))
}

pub fn dangling_hpa_template() -> Template {
    Template::new(
        "dangling-hpa",
        "No Dangling HPAs",
        "Checks that HPAs target existing resources",
    )
    .supports("HPA")
    .build(parse_params, instantiate)
}

crate::register_template!(dangling_hpa_template);
