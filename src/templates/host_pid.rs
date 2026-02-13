//! Host PID check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        if crate::templates::util::is_host_pid(object) {
            vec![Diagnostic::new("Pod uses host PID namespace".to_string())]
        } else {
            Vec::new()
        }
    }))
}

pub fn host_pid_template() -> Template {
    Template::new(
        "host-pid",
        "No Host PID",
        "Checks that pods don't use host PID namespace",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(host_pid_template);
