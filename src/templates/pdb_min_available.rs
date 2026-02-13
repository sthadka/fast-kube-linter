//! PDB min available check template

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
            // Check if minAvailable is set and validate it
            if let Some(min_avail) = &pdb_spec.min_available {
                // Check if it's set to 100% (overly restrictive)
                if min_avail == "100%" {
                    return vec![Diagnostic::new(
                        "PodDisruptionBudget has minAvailable set to 100%, which prevents all voluntary evictions".to_string()
                    )];
                }
            }
        }

        Vec::new()
    }))
}

pub fn pdb_min_available_template() -> Template {
    Template::new(
        "pdb-min-available",
        "PDB Min Available",
        "Checks that PodDisruptionBudgets have reasonable minAvailable settings",
    )
    .supports("PDB")
    .build(parse_params, instantiate)
}

crate::register_template!(pdb_min_available_template);
