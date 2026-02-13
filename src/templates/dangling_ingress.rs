//! Dangling ingress check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|ctx, object| {
        let mut diagnostics = Vec::new();

        if let Some(TypedSpec::Ingress(ingress_spec)) = &object.k8s_object.typed {
            // Collect all service names in the same namespace
            let services: Vec<String> = ctx
                .objects()
                .iter()
                .filter(|o| {
                    matches!(o.k8s_object.typed, Some(TypedSpec::Service(_)))
                        && o.k8s_object.metadata.namespace == object.k8s_object.metadata.namespace
                })
                .map(|o| o.k8s_object.metadata.name.clone())
                .collect();

            // Check all rules and backends
            for rule in &ingress_spec.rules {
                if let Some(http) = &rule.http {
                    for path in &http.paths {
                        if let Some(svc) = &path.backend.service {
                            let service_name = &svc.name;
                            if !services.contains(service_name) {
                                diagnostics.push(Diagnostic::new(format!(
                                    "Ingress '{}' references non-existent service '{}'",
                                    object.k8s_object.metadata.name, service_name
                                )));
                            }
                        }
                    }
                }
            }
        }

        diagnostics
    }))
}

pub fn dangling_ingress_template() -> Template {
    Template::new(
        "dangling-ingress",
        "No Dangling Ingresses",
        "Checks that Ingresses reference existing services",
    )
    .supports("Ingress")
    .build(parse_params, instantiate)
}

crate::register_template!(dangling_ingress_template);
