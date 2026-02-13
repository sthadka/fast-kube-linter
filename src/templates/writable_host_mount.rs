//! Writable host mount check template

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
                if let Some(_host_path) = &volume.host_path {
                    // Check if any container mounts this volume as writable
                    for container in &spec.pod_template.spec.containers {
                        for mount in &container.volume_mounts {
                            if mount.name == volume.name && !mount.read_only {
                                return vec![Diagnostic::new(format!(
                                    "Container '{}' mounts hostPath volume '{}' as writable",
                                    container.name, volume.name
                                ))];
                            }
                        }
                    }
                }
            }
        }
        Vec::new()
    }))
}

pub fn writable_host_mount_template() -> Template {
    Template::new(
        "writable-host-mount",
        "No Writable Host Mounts",
        "Checks that hostPath volumes are not mounted as writable",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(writable_host_mount_template);
