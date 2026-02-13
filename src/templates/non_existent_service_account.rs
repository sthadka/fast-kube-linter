//! Non-existent service account check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::extract;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|ctx, object| {
        if let Some(pod_spec) = extract::pod_spec(object) {
            // Skip if no service account specified
            let sa_name = match &pod_spec.service_account_name {
                Some(name) if !name.is_empty() => name,
                _ => return Vec::new(),
            };

            // "default" service account always exists
            if sa_name == "default" {
                return Vec::new();
            }

            // Check if service account exists in the same namespace
            let namespace = &object.k8s_object.metadata.namespace;
            let mut found = false;

            for other in ctx.objects().iter() {
                if other.k8s_object.gvk.kind == "ServiceAccount"
                    && other.k8s_object.metadata.name == *sa_name
                    && other.k8s_object.metadata.namespace == *namespace
                {
                    found = true;
                    break;
                }
            }

            if !found {
                return vec![Diagnostic::new(format!(
                    "Pod references non-existent ServiceAccount '{}'",
                    sa_name
                ))];
            }
        }

        Vec::new()
    }))
}

pub fn non_existent_service_account_template() -> Template {
    Template::new(
        "non-existent-service-account",
        "Service Account Exists",
        "Checks that pods reference existing service accounts",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(non_existent_service_account_template);
