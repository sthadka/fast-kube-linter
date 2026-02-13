//! Check registry
//!
//! This module provides a registry for instantiated checks, loading them from
//! Check definitions and linking them with their template implementations.

use crate::check::{CheckFn, Template};
use crate::config::Check;
use crate::context::Object;
use crate::diagnostic::DiagnosticWithContext;
use crate::object_kinds;
use crate::templates;
use anyhow::{anyhow, Context, Result};

/// An instantiated check ready to run against objects
pub struct InstantiatedCheck {
    /// The check definition
    pub check: Check,
    /// The instantiated check function
    pub check_fn: CheckFn,
}

impl InstantiatedCheck {
    /// Create a new instantiated check
    pub fn new(check: Check, check_fn: CheckFn) -> Self {
        Self { check, check_fn }
    }

    /// Run the check against an object
    ///
    /// Returns diagnostics with full context (check name, remediation, object).
    pub fn run(
        &self,
        ctx: &dyn crate::context::LintContext,
        object: &Object,
    ) -> Vec<DiagnosticWithContext> {
        // Check if this check applies to the object's kind
        if !self.applies_to(object) {
            return Vec::new();
        }

        // Run the check function
        let diagnostics = (self.check_fn)(ctx, object);

        // Wrap diagnostics with context
        diagnostics
            .into_iter()
            .map(|diagnostic| DiagnosticWithContext {
                diagnostic,
                check: self.check.name.clone(),
                remediation: self.check.remediation.clone(),
                object: object.clone(),
            })
            .collect()
    }

    /// Check if this check applies to the given object
    fn applies_to(&self, object: &Object) -> bool {
        if let Some(scope) = &self.check.scope {
            // Check if any of the object kind matchers match this object
            for kind_name in &scope.object_kinds {
                if let Some(matcher) = object_kinds::get_matcher(kind_name) {
                    if matcher.matches(&object.k8s_object.gvk) {
                        return true;
                    }
                }
            }
            false
        } else {
            // No scope means applies to all objects
            true
        }
    }
}

/// Registry of instantiated checks
pub struct CheckRegistry {
    checks: Vec<InstantiatedCheck>,
}

impl CheckRegistry {
    /// Create a new empty check registry
    pub fn new() -> Self {
        Self {
            checks: Vec::new(),
        }
    }

    /// Register a check from a Check definition
    ///
    /// This looks up the template by key, validates and parses parameters,
    /// and instantiates the check function.
    pub fn register(&mut self, check: Check) -> Result<()> {
        // Look up the template
        let template = templates::get_template(&check.template)
            .ok_or_else(|| anyhow!("Template '{}' not found", check.template))?;

        // Instantiate the check
        let check_fn = instantiate_check(template, &check)?;

        // Add to registry
        self.checks.push(InstantiatedCheck::new(check, check_fn));

        Ok(())
    }

    /// Register multiple checks
    pub fn register_all(&mut self, checks: Vec<Check>) -> Result<()> {
        for check in checks {
            let check_name = check.name.clone();
            self.register(check)
                .with_context(|| format!("Failed to register check '{}'", check_name))?;
        }
        Ok(())
    }

    /// Get all registered checks
    pub fn checks(&self) -> &[InstantiatedCheck] {
        &self.checks
    }

    /// Run all checks against all objects in a context
    ///
    /// Returns all diagnostics with context.
    pub fn run_all(
        &self,
        ctx: &dyn crate::context::LintContext,
    ) -> Vec<DiagnosticWithContext> {
        let mut all_diagnostics = Vec::new();

        for object in ctx.objects() {
            for check in &self.checks {
                let diagnostics = check.run(ctx, object);
                all_diagnostics.extend(diagnostics);
            }
        }

        all_diagnostics
    }
}

impl Default for CheckRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Instantiate a check from a template and check definition
fn instantiate_check(template: &Template, check: &Check) -> Result<CheckFn> {
    // Get params or use null if none specified
    let params = check.params.clone().unwrap_or(serde_json::Value::Null);

    // Parse and validate params
    let parsed = (template.parse_and_validate)(params)
        .with_context(|| format!("Failed to parse parameters for check '{}'", check.name))?;

    // Instantiate the check function
    let check_fn = (template.instantiate)(parsed)
        .with_context(|| format!("Failed to instantiate check '{}'", check.name))?;

    Ok(check_fn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtinchecks;
    use crate::context::{LintContextImpl, ObjectMetadata};
    use crate::k8s_types::{
        Container, DeploymentLikeSpec, GroupVersionKind, KubeObject, ObjectMeta, PodSpec,
        PodTemplateSpec, SecurityContext, TypedSpec,
    };

    fn create_privileged_pod() -> Object {
        let container = Container {
            name: "nginx".to_string(),
            image: Some("nginx:1.19".to_string()),
            security_context: Some(SecurityContext {
                privileged: Some(true),
                read_only_root_filesystem: None,
                run_as_non_root: None,
                run_as_user: None,
                run_as_group: None,
                capabilities: None,
                allow_privilege_escalation: None,
                se_linux_options: None,
                proc_mount: None,
            }),
            image_pull_policy: None,
            resources: None,
            ports: Vec::new(),
            env: Vec::new(),
            volume_mounts: Vec::new(),
            liveness_probe: None,
            readiness_probe: None,
            startup_probe: None,
        };

        let pod_template = PodTemplateSpec {
            metadata: None,
            spec: PodSpec {
                containers: vec![container],
                init_containers: Vec::new(),
                volumes: Vec::new(),
                restart_policy: None,
                service_account_name: None,
                service_account: None,
                host_network: false,
                host_pid: false,
                host_ipc: false,
                security_context: None,
                node_selector: std::collections::HashMap::new(),
                affinity: None,
                tolerations: Vec::new(),
                priority_class_name: None,
                dns_config: None,
            },
        };

        let spec = DeploymentLikeSpec::new(pod_template);
        let gvk = GroupVersionKind::new("apps", "v1", "Deployment");
        let meta = ObjectMeta::new("test-deployment");
        let raw = serde_json::json!({});

        let k8s_obj = KubeObject {
            gvk,
            metadata: meta,
            raw,
            typed: Some(TypedSpec::DeploymentLike(spec)),
        };

        let obj_meta = ObjectMetadata::new("test.yaml", vec![]);
        Object::new(obj_meta, k8s_obj)
    }

    #[test]
    fn test_register_builtin_checks() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();

        let result = registry.register_all(checks);
        assert!(result.is_ok());
        assert_eq!(registry.checks().len(), 11);
    }

    #[test]
    fn test_instantiated_check_run() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();
        registry.register_all(checks).unwrap();

        let obj = create_privileged_pod();
        let ctx = LintContextImpl::new();

        // Find the privileged check
        let privileged_check = registry
            .checks()
            .iter()
            .find(|c| c.check.name == "no-privileged-containers")
            .unwrap();

        let diagnostics = privileged_check.run(&ctx, &obj);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].check, "no-privileged-containers");
        assert!(diagnostics[0].diagnostic.message.contains("privileged"));
    }

    #[test]
    fn test_run_all_checks() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();
        registry.register_all(checks).unwrap();

        let obj = create_privileged_pod();
        let mut ctx = LintContextImpl::new();
        ctx.add_object(obj);

        let diagnostics = registry.run_all(&ctx);

        // Should have diagnostics from privileged and read-only-root-fs checks
        // (latest-tag should pass since we're using nginx:1.19)
        assert!(!diagnostics.is_empty());

        let check_names: Vec<_> = diagnostics.iter().map(|d| d.check.as_str()).collect();
        assert!(check_names.contains(&"no-privileged-containers"));
    }

    #[test]
    fn test_register_invalid_template() {
        let mut registry = CheckRegistry::new();
        let check = Check::new(
            "test",
            "non-existent-template",
            "Test",
            "Fix it",
        );

        let result = registry.register(check);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not found"));
    }

    #[test]
    fn test_applies_to_scope() {
        let check = Check::new(
            "test",
            "privileged",
            "Test",
            "Fix it",
        ).with_scope(vec!["DeploymentLike".to_string()]);

        let template = templates::get_template("privileged").unwrap();
        let check_fn = instantiate_check(template, &check).unwrap();
        let inst_check = InstantiatedCheck::new(check, check_fn);

        let obj = create_privileged_pod();
        assert!(inst_check.applies_to(&obj));
    }
}
