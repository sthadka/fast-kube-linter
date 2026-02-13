//! CPU requirements check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::templates::util::per_container_check;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(per_container_check(|container| {
        let mut diagnostics = Vec::new();

        if let Some(resources) = &container.resources {
            // Check CPU requests
            let has_cpu_requests = resources.requests.as_ref()
                .and_then(|r| r.cpu.as_ref())
                .is_some();
            if !has_cpu_requests {
                diagnostics.push(Diagnostic::new(format!(
                    "Container '{}' does not have CPU requests set",
                    container.name
                )));
            }

            // Check CPU limits
            let has_cpu_limits = resources.limits.as_ref()
                .and_then(|r| r.cpu.as_ref())
                .is_some();
            if !has_cpu_limits {
                diagnostics.push(Diagnostic::new(format!(
                    "Container '{}' does not have CPU limits set",
                    container.name
                )));
            }
        } else {
            diagnostics.push(Diagnostic::new(format!(
                "Container '{}' does not have resource requirements (CPU requests/limits) set",
                container.name
            )));
        }

        diagnostics
    }))
}

pub fn cpu_requirements_template() -> Template {
    Template::new(
        "cpu-requirements",
        "CPU Requirements",
        "Checks that containers have CPU requests and limits set",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(cpu_requirements_template);
