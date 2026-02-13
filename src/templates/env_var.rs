//! Environment variable check template

use crate::check::{CheckFn, ParamType, ParameterDesc, Template};
use crate::diagnostic::Diagnostic;
use crate::extract;
use crate::matcher::StringMatcher;
use serde::Deserialize;
use std::any::Any;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EnvVarParams {
    #[serde(default)]
    block_list: Vec<String>,
    #[serde(default)]
    allow_list: Vec<String>,
}

fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let params: EnvVarParams = serde_json::from_value(params)?;
    Ok(Box::new(params))
}

fn instantiate(params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    let params = params.downcast::<EnvVarParams>()
        .map_err(|_| anyhow::anyhow!("Failed to downcast params"))?;

    let matcher = StringMatcher::new(params.allow_list, params.block_list)?;

    Ok(Box::new(move |_ctx, object| {
        let mut diagnostics = Vec::new();

        for container in extract::containers(object) {
            for env in &container.env {
                if matcher.is_blocked(&env.name) {
                    diagnostics.push(Diagnostic::new(format!(
                        "Container '{}' uses disallowed environment variable '{}'",
                        container.name, env.name
                    )));
                }
            }
        }

        diagnostics
    }))
}

pub fn env_var_template() -> Template {
    Template::new(
        "env-var",
        "Environment Variable Names",
        "Checks that containers don't use disallowed environment variable names",
    )
    .supports("DeploymentLike")
    .parameter(ParameterDesc::optional(
        "blockList",
        ParamType::StringArray,
        "Regex patterns for environment variable names to block",
        serde_json::json!([]),
    ))
    .parameter(ParameterDesc::optional(
        "allowList",
        ParamType::StringArray,
        "Regex patterns for environment variable names to allow (if non-empty, only these are allowed)",
        serde_json::json!([]),
    ))
    .build(parse_params, instantiate)
}

crate::register_template!(env_var_template);
