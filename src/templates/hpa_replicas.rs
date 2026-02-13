//! HPA replicas check template

use crate::check::{CheckFn, ParamType, ParameterDesc, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use serde::Deserialize;
use std::any::Any;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HpaReplicasParams {
    #[serde(default = "default_min_replicas")]
    min_replicas: i32,
}

fn default_min_replicas() -> i32 {
    2
}

fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let params: HpaReplicasParams = serde_json::from_value(params)?;
    Ok(Box::new(params))
}

fn instantiate(params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    let params = params.downcast::<HpaReplicasParams>()
        .map_err(|_| anyhow::anyhow!("Failed to downcast params"))?;
    
    let min_required = params.min_replicas;
    
    Ok(Box::new(move |_ctx, object| {
        if let Some(TypedSpec::Hpa(hpa_spec)) = &object.k8s_object.typed {
            // Check if minReplicas is too low
            if let Some(min_replicas) = hpa_spec.min_replicas {
                if min_replicas < min_required {
                    return vec![Diagnostic::new(format!(
                        "HorizontalPodAutoscaler has minReplicas set to {}, which is below the recommended minimum of {}",
                        min_replicas, min_required
                    ))];
                }
            }

            // Also check if maxReplicas is lower than minReplicas
            if let Some(min_replicas) = hpa_spec.min_replicas {
                if hpa_spec.max_replicas < min_replicas {
                    return vec![Diagnostic::new(format!(
                        "HorizontalPodAutoscaler has maxReplicas ({}) lower than minReplicas ({})",
                        hpa_spec.max_replicas, min_replicas
                    ))];
                }
            }
        }

        Vec::new()
    }))
}

pub fn hpa_replicas_template() -> Template {
    Template::new(
        "hpa-replicas",
        "HPA Replica Validation",
        "Checks that HorizontalPodAutoscalers have appropriate min/max replica settings",
    )
    .supports("HPA")
    .parameter(ParameterDesc::optional(
        "minReplicas",
        ParamType::Integer,
        "Minimum required replicas (default: 2)",
        serde_json::json!(2),
    ))
    .build(parse_params, instantiate)
}

crate::register_template!(hpa_replicas_template);
