//! PDB max unavailable check template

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
            // Check if maxUnavailable is set
            if pdb_spec.max_unavailable.is_none() {
                // If minAvailable is also not set, that's a problem
                if pdb_spec.min_available.is_none() {
                    return vec![Diagnostic::new(
                        "PodDisruptionBudget must specify either minAvailable or maxUnavailable".to_string()
                    )];
                }
            } else if let Some(max_unavail) = &pdb_spec.max_unavailable {
                // Check if it's set to 0 (overly restrictive)
                if max_unavail == "0" || max_unavail == "0%" {
                    return vec![Diagnostic::new(
                        "PodDisruptionBudget has maxUnavailable set to 0, which prevents all voluntary evictions".to_string()
                    )];
                }
            }
        }

        Vec::new()
    }))
}

pub fn pdb_max_unavailable_template() -> Template {
    Template::new(
        "pdb-max-unavailable",
        "PDB Max Unavailable",
        "Checks that PodDisruptionBudgets have reasonable maxUnavailable settings",
    )
    .supports("PDB")
    .build(parse_params, instantiate)
}

crate::register_template!(pdb_max_unavailable_template);
