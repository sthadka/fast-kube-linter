//! Host mounts check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        if let Some(TypedSpec::DeploymentLike(spec)) = &object.k8s_object.typed {
            for volume in &spec.pod_template.spec.volumes {
                if volume.host_path.is_some() {
                    return vec![Diagnostic::new(format!(
                        "Pod uses hostPath volume '{}'",
                        volume.name
                    ))];
                }
            }
        }
        Vec::new()
    }))
}

pub fn host_mounts_template() -> Template {
    Template::new(
        "host-mounts",
        "No Host Mounts",
        "Checks that pods don't use hostPath volumes",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(host_mounts_template);
