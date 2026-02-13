//! Run as non-root check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::templates::util::per_container_check;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(per_container_check(|container| {
        if let Some(security_context) = &container.security_context {
            if security_context.run_as_non_root != Some(true) {
                return vec![Diagnostic::new(format!(
                    "Container '{}' does not have runAsNonRoot set to true",
                    container.name
                ))];
            }
        } else {
            return vec![Diagnostic::new(format!(
                "Container '{}' does not have a security context with runAsNonRoot set to true",
                container.name
            ))];
        }
        Vec::new()
    }))
}

pub fn run_as_non_root_template() -> Template {
    Template::new(
        "run-as-non-root",
        "Run as Non-Root",
        "Checks that containers run as non-root user",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(run_as_non_root_template);
