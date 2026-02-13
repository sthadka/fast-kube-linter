//! Host IPC check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        if crate::templates::util::is_host_ipc(object) {
            vec![Diagnostic::new("Pod uses host IPC namespace".to_string())]
        } else {
            Vec::new()
        }
    }))
}

pub fn host_ipc_template() -> Template {
    Template::new(
        "host-ipc",
        "No Host IPC",
        "Checks that pods don't use host IPC namespace",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(host_ipc_template);
