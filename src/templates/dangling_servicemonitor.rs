//! Dangling service monitor check template (placeholder)

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, _object| {
        // ServiceMonitor is a Prometheus CRD, not a core Kubernetes type
        // This is a placeholder template for now
        // Would need CRD support to fully implement
        Vec::new()
    }))
}

pub fn dangling_servicemonitor_template() -> Template {
    Template::new(
        "dangling-servicemonitor",
        "No Dangling Service Monitors",
        "Checks that ServiceMonitors reference existing services (CRD placeholder)",
    )
    .supports("Any")
    .build(parse_params, instantiate)
}

crate::register_template!(dangling_servicemonitor_template);
