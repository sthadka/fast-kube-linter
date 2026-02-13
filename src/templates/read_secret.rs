//! Read secret check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::extract;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        let mut diagnostics = Vec::new();

        // Check env vars
        for container in extract::containers(object) {
            for env in &container.env {
                if let Some(value_from) = &env.value_from {
                    if value_from.secret_key_ref.is_some() {
                        diagnostics.push(Diagnostic::new(format!(
                            "Container '{}' reads from secret via environment variable '{}'",
                            container.name, env.name
                        )));
                    }
                }
            }
        }

        // Check volume mounts
        if let Some(pod_spec) = extract::pod_spec(object) {
            for volume in &pod_spec.volumes {
                if volume.secret.is_some() {
                    diagnostics.push(Diagnostic::new(format!(
                        "Pod mounts secret via volume '{}'",
                        volume.name
                    )));
                }
            }
        }

        diagnostics
    }))
}

pub fn read_secret_template() -> Template {
    Template::new(
        "read-secret",
        "No Secret Access",
        "Checks that pods don't access secrets via env vars or volume mounts",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(read_secret_template);
