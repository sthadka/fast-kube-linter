//! Ports check template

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
            if container.ports.is_empty() {
                diagnostics.push(Diagnostic::new(format!(
                    "Container '{}' does not specify any ports",
                    container.name
                )));
            }
        }

        diagnostics
    }))
}

pub fn ports_template() -> Template {
    Template::new(
        "ports",
        "Container Ports Specified",
        "Checks that containers specify their ports",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(ports_template);
