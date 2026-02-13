//! Environment variable value-from check template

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

        for container in extract::containers(object) {
            for env in &container.env {
                if env.value_from.is_some() {
                    diagnostics.push(Diagnostic::new(format!(
                        "Container '{}' has environment variable '{}' using valueFrom (consider using direct values for transparency)",
                        container.name, env.name
                    )));
                }
            }
        }

        diagnostics
    }))
}

pub fn env_var_value_from_template() -> Template {
    Template::new(
        "env-var-value-from",
        "No Environment Variables from ValueFrom",
        "Checks that containers don't use environment variables from valueFrom sources",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(env_var_value_from_template);
