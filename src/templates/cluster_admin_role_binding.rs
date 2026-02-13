//! Cluster admin role binding check template

use crate::check::{CheckFn, Template};
use crate::diagnostic::Diagnostic;
use crate::k8s_types::TypedSpec;
use std::any::Any;

fn parse_params(_params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    Ok(Box::new(()))
}

fn instantiate(_params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    Ok(Box::new(|_ctx, object| {
        if let Some(TypedSpec::RbacBinding(binding_spec)) = &object.k8s_object.typed {
            // Check if this is a ClusterRoleBinding (not namespaced)
            let is_cluster_binding = object.k8s_object.gvk.kind == "ClusterRoleBinding";
            
            // Check if binding references cluster-admin role
            if binding_spec.role_ref.name == "cluster-admin" {
                let subjects_desc = if binding_spec.subjects.is_empty() {
                    "no subjects".to_string()
                } else {
                    let subject_names: Vec<String> = binding_spec.subjects.iter()
                        .map(|s| format!("{}:{}", s.kind, s.name))
                        .collect();
                    subject_names.join(", ")
                };

                return vec![Diagnostic::new(format!(
                    "{} '{}' grants cluster-admin role to: {}",
                    if is_cluster_binding { "ClusterRoleBinding" } else { "RoleBinding" },
                    object.k8s_object.metadata.name,
                    subjects_desc
                ))];
            }
        }

        Vec::new()
    }))
}

pub fn cluster_admin_role_binding_template() -> Template {
    Template::new(
        "cluster-admin-role-binding",
        "No Cluster Admin Role Bindings",
        "Checks for role bindings that grant cluster-admin privileges",
    )
    .supports("RbacBinding")
    .build(parse_params, instantiate)
}

crate::register_template!(cluster_admin_role_binding_template);
