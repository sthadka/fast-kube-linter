//! Host network check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        if crate::templates::util::is_host_network(object) {
            vec![Diagnostic::new("Pod uses host network".to_string())]
        } else {
            Vec::new()
        }
    }))
}

pub fn host_network_template() -> Template {
    Template::new(
        "host-network",
        "No Host Network",
        "Checks that pods don't use host network",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(host_network_template);
