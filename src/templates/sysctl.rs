//! Sysctl check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        // Check raw JSON for sysctls since it's not in our typed spec yet
        if let Some(sysctls) = object.k8s_object.raw
            .pointer("/spec/template/spec/securityContext/sysctls")
            .or_else(|| object.k8s_object.raw.pointer("/spec/securityContext/sysctls"))
        {
            if let Some(arr) = sysctls.as_array() {
                if !arr.is_empty() {
                    return vec![Diagnostic::new(
                        "Pod uses sysctls which may be unsafe".to_string()
                    )];
                }
            }
        }
        Vec::new()
    }))
}

pub fn sysctl_template() -> Template {
    Template::new(
        "sysctl",
        "No Unsafe Sysctls",
        "Checks that pods don't use potentially unsafe sysctl settings",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(sysctl_template);
