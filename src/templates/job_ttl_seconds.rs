//! Job TTL seconds check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        // Check if this is a Job or CronJob
        if object.k8s_object.gvk.kind == "Job" || object.k8s_object.gvk.kind == "CronJob" {
            // Use raw JSON pointer access
            let path = if object.k8s_object.gvk.kind == "Job" {
                "/spec/ttlSecondsAfterFinished"
            } else {
                "/spec/jobTemplate/spec/ttlSecondsAfterFinished"
            };

            if object.k8s_object.raw.pointer(path).is_none() {
                return vec![Diagnostic::new(
                    "Job does not specify ttlSecondsAfterFinished for automatic cleanup".to_string()
                )];
            }
        }

        Vec::new()
    }))
}

pub fn job_ttl_seconds_template() -> Template {
    Template::new(
        "job-ttl-seconds",
        "Job TTL Seconds",
        "Checks that Jobs specify ttlSecondsAfterFinished for automatic cleanup",
    )
    .supports("Any")
    .build(parse_params, instantiate)
}

crate::register_template!(job_ttl_seconds_template);
