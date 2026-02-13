//! Volume claim templates (StatefulSet) check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        // Check if this is a StatefulSet with volumeClaimTemplates
        if object.k8s_object.gvk.kind == "StatefulSet" {
            // Use raw JSON pointer access directly on the object's raw field
            if let Some(vcts) = object.k8s_object.raw.pointer("/spec/volumeClaimTemplates") {
                if let Some(vcts_arr) = vcts.as_array() {
                    for (idx, vct) in vcts_arr.iter().enumerate() {
                        // Check if storageClassName is specified
                        let has_storage_class = vct.pointer("/spec/storageClassName").is_some();

                        if !has_storage_class {
                            return vec![Diagnostic::new(format!(
                                "StatefulSet volumeClaimTemplate {} does not specify storageClassName",
                                idx
                            ))];
                        }
                    }
                }
            }
        }

        Vec::new()
    }))
}

pub fn volume_claim_templates_template() -> Template {
    Template::new(
        "volume-claim-templates",
        "Volume Claim Template Storage Class",
        "Checks that StatefulSet volumeClaimTemplates specify storageClassName",
    )
    .supports("Any")
    .build(parse_params, instantiate)
}

crate::register_template!(volume_claim_templates_template);
