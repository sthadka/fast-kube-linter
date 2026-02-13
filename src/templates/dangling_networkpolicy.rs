//! Dangling network policy check template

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
        if let Some(TypedSpec::NetworkPolicy(np_spec)) = &object.k8s_object.typed {
            // Check if pod selector matches any pods
            let selector = &np_spec.pod_selector.match_labels;

            if selector.is_empty() {
                // Empty selector matches all pods
                return Vec::new();
            }

            let mut found_match = false;
            for other in ctx.objects().iter() {
                if let Some(pts) = extract::pod_template_spec(other) {
                    if let Some(metadata) = &pts.metadata {
                        if selector_matches_labels(selector, &metadata.labels) {
                            found_match = true;
                            break;
                        }
                    }
                }
            }

            if !found_match {
                return vec![Diagnostic::new(format!(
                    "NetworkPolicy '{}' has a podSelector that does not match any pods",
                    object.k8s_object.metadata.name
                ))];
            }
        }

        Vec::new()
    }))
}

fn selector_matches_labels(
    selector: &HashMap<String, String>,
    labels: &HashMap<String, String>,
) -> bool {
    selector
        .iter()
        .all(|(key, value)| labels.get(key) == Some(value))
}

pub fn dangling_networkpolicy_template() -> Template {
    Template::new(
        "dangling-networkpolicy",
        "No Dangling Network Policies",
        "Checks that NetworkPolicies have selectors matching at least one pod",
    )
    .supports("NetworkPolicy")
    .build(parse_params, instantiate)
}

crate::register_template!(dangling_networkpolicy_template);
