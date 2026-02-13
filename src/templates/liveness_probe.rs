//! Liveness probe check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::templates::util::per_non_init_container_check;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(per_non_init_container_check(|container| {
        if container.liveness_probe.is_none() {
            return vec![Diagnostic::new(format!(
                "Container '{}' does not have a liveness probe",
                container.name
            ))];
        }
        Vec::new()
    }))
}

pub fn liveness_probe_template() -> Template {
    Template::new(
        "liveness-probe",
        "Liveness Probe",
        "Checks that containers have liveness probes defined",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(liveness_probe_template);
