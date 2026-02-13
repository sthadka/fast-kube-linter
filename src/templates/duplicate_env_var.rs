//! Duplicate environment variable check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::extract;
use std::any::Any;
use std::collections::HashSet;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        let mut diagnostics = Vec::new();

        for container in extract::containers(object) {
            let mut seen = HashSet::new();
            let mut duplicates = HashSet::new();

            for env in &container.env {
                if !seen.insert(&env.name) {
                    duplicates.insert(&env.name);
                }
            }

            if !duplicates.is_empty() {
                let dup_list: Vec<_> = duplicates.iter().map(|s| s.as_str()).collect();
                diagnostics.push(Diagnostic::new(format!(
                    "Container '{}' has duplicate environment variables: {}",
                    container.name,
                    dup_list.join(", ")
                )));
            }
        }

        diagnostics
    }))
}

pub fn duplicate_env_var_template() -> Template {
    Template::new(
        "duplicate-env-var",
        "No Duplicate Environment Variables",
        "Checks that containers don't define the same environment variable multiple times",
    )
    .supports("DeploymentLike")
    .build(parse_params, instantiate)
}

crate::register_template!(duplicate_env_var_template);
