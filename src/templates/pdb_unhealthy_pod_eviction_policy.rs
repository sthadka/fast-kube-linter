//! PDB unhealthy pod eviction policy check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        if let Some(TypedSpec::Pdb(pdb_spec)) = &object.k8s_object.typed {
            // Check if unhealthyPodEvictionPolicy is set to a problematic value
            if let Some(policy) = &pdb_spec.unhealthy_pod_eviction_policy {
                if policy == "AlwaysAllow" {
                    return vec![Diagnostic::new(
                        "PodDisruptionBudget has unhealthyPodEvictionPolicy set to AlwaysAllow, which may allow eviction of unhealthy pods".to_string()
                    )];
                }
            }
        }

        Vec::new()
    }))
}

pub fn pdb_unhealthy_pod_eviction_policy_template() -> Template {
    Template::new(
        "pdb-unhealthy-pod-eviction-policy",
        "PDB Unhealthy Pod Eviction Policy",
        "Checks that PodDisruptionBudgets have appropriate unhealthyPodEvictionPolicy settings",
    )
    .supports("PDB")
    .build(parse_params, instantiate)
}

crate::register_template!(pdb_unhealthy_pod_eviction_policy_template);
