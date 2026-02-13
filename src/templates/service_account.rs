//! Service account check template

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
            // Check if service account name is set (should use serviceAccountName, not deprecated serviceAccount)
            if spec.pod_template.spec.service_account_name.is_none() &&
               spec.pod_template.spec.service_account.is_none() {
                return vec![Diagnostic::new(
                    "Pod does not specify a serviceAccountName".to_string()
                )];
            }
        }
        Vec::new()
    }))
}

pub fn service_account_template() -> Template {
    Template::new(
        "service-account",
        "Service Account Required",
        "Checks that pods specify a service account",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(service_account_template);
