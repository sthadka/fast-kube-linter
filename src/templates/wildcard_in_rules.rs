//! Wildcard in RBAC rules check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        let mut diagnostics = Vec::new();

        if let Some(TypedSpec::RbacRole(role_spec)) = &object.k8s_object.typed {
            // Check each rule for wildcards
            for (idx, rule) in role_spec.rules.iter().enumerate() {
                let mut issues = Vec::new();

                // Check for wildcard in verbs
                if rule.verbs.contains(&"*".to_string()) {
                    issues.push("verbs");
                }

                // Check for wildcard in resources
                if rule.resources.contains(&"*".to_string()) {
                    issues.push("resources");
                }

                // Check for wildcard in API groups
                if rule.api_groups.contains(&"*".to_string()) {
                    issues.push("apiGroups");
                }

                if !issues.is_empty() {
                    diagnostics.push(Diagnostic::new(format!(
                        "Role '{}' rule {} uses wildcards in: {}",
                        object.k8s_object.metadata.name,
                        idx,
                        issues.join(", ")
                    )));
                }
            }
        }

        diagnostics
    }))
}

pub fn wildcard_in_rules_template() -> Template {
    Template::new(
        "wildcard-in-rules",
        "No Wildcards in RBAC Rules",
        "Checks for wildcard usage in RBAC role rules (verbs, resources, apiGroups)",
    )
    .supports("RbacRole")
    .build(parse_params, instantiate)
}

crate::register_template!(wildcard_in_rules_template);
