//! Unsafe proc mount check template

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
            if let Some(proc_mount) = &security_context.proc_mount {
                if proc_mount.to_lowercase() == "unmasked" {
                    return vec![Diagnostic::new(format!(
                        "Container '{}' uses unsafe procMount type 'Unmasked'",
                        container.name
                    ))];
                }
            }
        }
        Vec::new()
    }))
}

pub fn unsafe_proc_mount_template() -> Template {
    Template::new(
        "unsafe-proc-mount",
        "No Unsafe Proc Mount",
        "Checks that containers don't use Unmasked procMount",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(unsafe_proc_mount_template);
