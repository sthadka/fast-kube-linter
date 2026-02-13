//! Mismatching selector check template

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
    Ok(Box::new(|_ctx, object| {
        if let Some(selector) = extract::selector(object) {
            if let Some(pod_template) = extract::pod_template_spec(object) {
                if let Some(metadata) = &pod_template.metadata {
                    // Check if selector matches pod template labels
                    if !selector_matches_labels(&selector.match_labels, &metadata.labels)
                    {
                        return vec![Diagnostic::new(format!(
                            "Selector does not match pod template labels for '{}'",
                            object.k8s_object.metadata.name
                        ))];
                    }
                }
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

pub fn mismatching_selector_template() -> Template {
    Template::new(
        "mismatching-selector",
        "Matching Selectors",
        "Checks that selectors match pod template labels",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(mismatching_selector_template);
