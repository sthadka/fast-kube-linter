//! Deprecated service account field check template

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
            if spec.pod_template.spec.service_account.is_some() {
                return vec![Diagnostic::new(
                    "Pod uses deprecated 'serviceAccount' field (use 'serviceAccountName' instead)".to_string()
                )];
            }
        }
        Vec::new()
    }))
}

pub fn deprecated_service_account_template() -> Template {
    Template::new(
        "deprecated-service-account",
        "No Deprecated Service Account Field",
        "Checks that pods use serviceAccountName instead of deprecated serviceAccount",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(deprecated_service_account_template);
