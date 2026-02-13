//! Privileged ports check template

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
            for port in &container.ports {
                // Ports < 1024 are privileged on most systems
                if port.container_port < 1024 {
                    diagnostics.push(Diagnostic::new(format!(
                        "Container '{}' uses privileged port {}",
                        container.name, port.container_port
                    )));
                }
            }
        }

        diagnostics
    }))
}

pub fn privileged_ports_template() -> Template {
    Template::new(
        "privileged-ports",
        "No Privileged Ports",
        "Checks that containers don't use privileged ports (<1024)",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(privileged_ports_template);
