//! Dangling network policy peer check template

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
            let mut diagnostics = Vec::new();

            // Check ingress rules
            for (idx, rule) in np_spec.ingress.iter().enumerate() {
                for (peer_idx, peer) in rule.from.iter().enumerate() {
                    if let Some(pod_selector) = &peer.pod_selector {
                        if !pod_selector.match_labels.is_empty() {
                            let mut found = false;
                            for other in ctx.objects().iter() {
                                if let Some(pts) = extract::pod_template_spec(other) {
                                    if let Some(metadata) = &pts.metadata {
                                        if selector_matches(&pod_selector.match_labels, &metadata.labels) {
                                            found = true;
                                            break;
                                        }
                                    }
                                }
                            }

                            if !found {
                                diagnostics.push(Diagnostic::new(format!(
                                    "NetworkPolicy '{}' ingress rule {} peer {} podSelector does not match any pods",
                                    object.k8s_object.metadata.name, idx, peer_idx
                                )));
                            }
                        }
                    }
                }
            }

            return diagnostics;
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

pub fn dangling_networkpolicypeer_template() -> Template {
    Template::new(
        "dangling-networkpolicypeer",
        "No Dangling Network Policy Peers",
        "Checks that NetworkPolicy peer selectors match existing pods",
    )
    .supports("NetworkPolicy")
    .build(parse_params, instantiate)
}

crate::register_template!(dangling_networkpolicypeer_template);
