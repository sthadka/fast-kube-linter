//! Minimum replicas check template

use crate::check::{CheckFn, ParamType, ParameterDesc, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use serde::Deserialize;
use std::any::Any;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MinReplicasParams {
    #[serde(default = "default_min_replicas")]
    min_replicas: i32,
}

fn default_min_replicas() -> i32 {
    2
}

impl Default for MinReplicasParams {
    fn default() -> Self {
        Self {
            min_replicas: default_min_replicas(),
        }
    }
}

fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let parsed: MinReplicasParams = if params.is_null() {
        MinReplicasParams::default()
    } else {
        serde_json::from_value(params)?
    };
    Ok(Box::new(parsed))
}

fn instantiate(params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    let params = params
        .downcast::<MinReplicasParams>()
        .map_err(|_| anyhow::anyhow!("Invalid params type"))?;

    let min_replicas = params.min_replicas;

    Ok(Box::new(move |_ctx, object| {
        if let Some(TypedSpec::DeploymentLike(spec)) = &object.k8s_object.typed {
            if let Some(replicas) = spec.replicas {
                if replicas < min_replicas {
                    return vec![Diagnostic::new(format!(
                        "Deployment has {} replica(s) but minimum is {}",
                        replicas, min_replicas
                    ))];
                }
            }
        }
        Vec::new()
    }))
}

pub fn minimum_replicas_template() -> Template {
    Template::new(
        "minimum-replicas",
        "Minimum Replicas",
        "Checks that deployments have a minimum number of replicas for high availability",
    )
    .supports("DeploymentLike")
    .parameter(ParameterDesc::optional(
        "minReplicas",
        ParamType::Integer,
        "Minimum number of replicas required",
        serde_json::json!(2),
    ))
    .build(parse_params, instantiate)
}

crate::register_template!(minimum_replicas_template);
