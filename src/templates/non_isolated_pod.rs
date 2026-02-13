//! Non-isolated pod check template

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
        // Get pod labels
        let pod_labels = match extract::pod_template_spec(object) {
            Some(pts) => match &pts.metadata {
                Some(metadata) => &metadata.labels,
                None => return Vec::new(),
            },
            None => return Vec::new(),
        };

        // Check if any NetworkPolicy in the same namespace selects this pod
        let namespace = &object.k8s_object.metadata.namespace;
        let mut is_isolated = false;

        for other in ctx.objects().iter() {
            if other.k8s_object.gvk.kind == "NetworkPolicy"
                && other.k8s_object.metadata.namespace == *namespace
            {
                if let Some(TypedSpec::NetworkPolicy(np_spec)) = &other.k8s_object.typed {
                    let selector = &np_spec.pod_selector.match_labels;

                    // Empty selector matches all pods in namespace
                    if selector.is_empty() || selector_matches(selector, pod_labels) {
                        is_isolated = true;
                        break;
                    }
                }
            }
        }

        if !is_isolated {
            return vec![Diagnostic::new(format!(
                "Pod '{}' is not selected by any NetworkPolicy (not network-isolated)",
                object.k8s_object.metadata.name
            ))];
        }

        Vec::new()
    }))
}

fn selector_matches(
    selector: &HashMap<String, String>,
    labels: &HashMap<String, String>,
) -> bool {
    selector
        .iter()
        .all(|(key, value)| labels.get(key) == Some(value))
}

pub fn non_isolated_pod_template() -> Template {
    Template::new(
        "non-isolated-pod",
        "Pods Should Be Network-Isolated",
        "Checks that pods are selected by at least one NetworkPolicy",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(non_isolated_pod_template);
