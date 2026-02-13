//! Dangling service check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::extract;
use crate::k8s_types::TypedSpec;
use std::any::Any;
use std::collections::HashMap;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|ctx, object| {
        // Only check Services
        if let Some(TypedSpec::Service(svc_spec)) = &object.k8s_object.typed {
            // If service has no selector, skip
            if svc_spec.selector.is_empty() {
                return Vec::new();
            }

            // Collect all pod labels from deployments/daemonsets/statefulsets
            let mut found_match = false;
            for other in ctx.objects().iter() {
                // Get pod template labels from deployment-like objects
                if let Some(pts) = extract::pod_template_spec(other) {
                    if let Some(metadata) = &pts.metadata {
                        if selector_matches_labels(&svc_spec.selector, &metadata.labels) {
                            found_match = true;
                            break;
                        }
                    }
                }
            }

            if !found_match {
                return vec![Diagnostic::new(format!(
                    "Service '{}' has a selector that does not match any pods",
                    object.k8s_object.metadata.name
                ))];
            }
        }

        Vec::new()
    }))
}

/// Check if selector matches all labels
fn selector_matches_labels(
    selector: &HashMap<String, String>,
    labels: &HashMap<String, String>,
) -> bool {
    selector
        .iter()
        .all(|(key, value)| labels.get(key) == Some(value))
}

pub fn dangling_service_template() -> Template {
    Template::new(
        "dangling-service",
        "No Dangling Services",
        "Checks that Services have selectors matching at least one pod",
    )
    .supports("Service")
    .build(parse_params, instantiate)
}

crate::register_template!(dangling_service_template);
