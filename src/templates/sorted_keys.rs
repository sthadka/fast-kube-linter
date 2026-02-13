//! Sorted keys check template (YAML formatting)

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, _object| {
        // This check would require access to the original YAML source
        // to validate key ordering, which we don't have in the parsed JSON
        // This is a placeholder that would need raw YAML access to implement properly
        Vec::new()
    }))
}

pub fn sorted_keys_template() -> Template {
    Template::new(
        "sorted-keys",
        "Sorted YAML Keys",
        "Checks that YAML keys are sorted alphabetically (placeholder - requires raw YAML)",
    )
    .supports("Any")
    .build(parse_params, instantiate)
}

crate::register_template!(sorted_keys_template);
