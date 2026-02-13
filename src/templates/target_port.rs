//! Target port check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        if let Some(TypedSpec::Service(svc_spec)) = &object.k8s_object.typed {
            let mut diagnostics = Vec::new();

            for port in &svc_spec.ports {
                // Warn if targetPort is not specified (defaults to port value)
                if port.target_port.is_none() {
                    diagnostics.push(Diagnostic::new(format!(
                        "Service port '{}' does not specify targetPort (defaults to port value)",
                        port.port
                    )));
                }
            }

            return diagnostics;
        }

        Vec::new()
    }))
}

pub fn target_port_template() -> Template {
    Template::new(
        "target-port",
        "Target Port Specified",
        "Checks that service ports explicitly specify targetPort",
    )
    .supports("Service")
    .build(parse_params, instantiate)
}

crate::register_template!(target_port_template);
