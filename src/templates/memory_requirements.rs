//! Memory requirements check template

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
            // Check memory requests
            let has_memory_requests = resources.requests.as_ref()
                .and_then(|r| r.memory.as_ref())
                .is_some();
            if !has_memory_requests {
                diagnostics.push(Diagnostic::new(format!(
                    "Container '{}' does not have memory requests set",
                    container.name
                )));
            }

            // Check memory limits
            let has_memory_limits = resources.limits.as_ref()
                .and_then(|r| r.memory.as_ref())
                .is_some();
            if !has_memory_limits {
                diagnostics.push(Diagnostic::new(format!(
                    "Container '{}' does not have memory limits set",
                    container.name
                )));
            }
        } else {
            diagnostics.push(Diagnostic::new(format!(
                "Container '{}' does not have resource requirements (memory requests/limits) set",
                container.name
            )));
        }

        diagnostics
    }))
}

pub fn memory_requirements_template() -> Template {
    Template::new(
        "memory-requirements",
        "Memory Requirements",
        "Checks that containers have memory requests and limits set",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(memory_requirements_template);
