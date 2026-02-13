//! Run engine
//!
//! This module provides the core linting engine that runs checks against objects.

use crate::context::LintContext;
use crate::diagnostic::DiagnosticWithContext;
use crate::ignore;
use crate::registry::CheckRegistry;
use rayon::prelude::*;
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Result of running lint checks
#[derive(Debug)]
pub struct LintResult {
    /// All diagnostics found
    pub diagnostics: Vec<DiagnosticWithContext>,
    /// Number of checks run
    pub checks_run: usize,
    /// Number of objects checked
    pub objects_checked: usize,
}

impl LintResult {
    /// Create a new LintResult
    pub fn new(
        diagnostics: Vec<DiagnosticWithContext>,
        checks_run: usize,
        objects_checked: usize,
    ) -> Self {
        Self {
            diagnostics,
            checks_run,
            objects_checked,
        }
    }

    /// Check if any diagnostics were found
    pub fn has_diagnostics(&self) -> bool {
        !self.diagnostics.is_empty()
    }

    /// Get the number of diagnostics
    pub fn diagnostic_count(&self) -> usize {
        self.diagnostics.len()
    }

    /// Get diagnostics grouped by object
    pub fn diagnostics_by_object(&self) -> Vec<(&str, Vec<&DiagnosticWithContext>)> {
        let mut grouped: std::collections::HashMap<&str, Vec<&DiagnosticWithContext>> =
            std::collections::HashMap::new();

        for diagnostic in &self.diagnostics {
            let key = &diagnostic.object.k8s_object.metadata.name;
            grouped.entry(key).or_default().push(diagnostic);
        }

        let mut result: Vec<_> = grouped.into_iter().collect();
        result.sort_by_key(|(name, _)| *name);
        result
    }
}

/// Run lint checks against contexts
///
/// # Arguments
///
/// * `contexts` - List of lint contexts to check
/// * `registry` - Check registry containing instantiated checks
/// * `check_names` - Optional list of check names to run (None = run all)
///
/// # Returns
///
/// A LintResult containing all diagnostics and summary information.
///
/// # Example
///
/// ```no_run
/// use fast_kube_linter::run::run;
/// use fast_kube_linter::context::LintContextImpl;
/// use fast_kube_linter::registry::CheckRegistry;
/// use fast_kube_linter::builtinchecks;
///
/// let mut registry = CheckRegistry::new();
/// let checks = builtinchecks::get_builtin_checks().unwrap();
/// registry.register_all(checks).unwrap();
///
/// let ctx = LintContextImpl::new();
/// let contexts: Vec<&dyn LintContext> = vec![&ctx];
///
/// let result = run(&contexts, &registry, None);
/// println!("Found {} diagnostics", result.diagnostic_count());
/// ```
pub fn run(
    contexts: &[&dyn LintContext],
    registry: &CheckRegistry,
    check_names: Option<&[String]>,
) -> LintResult {
    // Build a set of enabled check names for quick lookup
    let enabled_checks: Option<HashSet<&str>> = check_names.map(|names| {
        names.iter().map(|s| s.as_str()).collect()
    });

    // Count how many checks we're actually running
    let checks_run = if let Some(ref enabled) = enabled_checks {
        // Count how many checks from the registry match the enabled set
        registry
            .checks()
            .iter()
            .filter(|c| enabled.contains(c.check.name.as_str()))
            .count()
    } else {
        registry.checks().len()
    };

    // Use atomic counter for objects checked across threads
    let objects_checked = AtomicUsize::new(0);

    // Iterate over contexts sequentially, but parallelize object processing within each context
    // This is necessary because cross-object checks must stay within a single LintContext
    let all_diagnostics: Vec<DiagnosticWithContext> = contexts
        .iter()
        .flat_map(|context| {
            // Parallelize across objects within this context
            context
                .objects()
                .par_iter()
                .flat_map(|object| {
                    objects_checked.fetch_add(1, Ordering::Relaxed);

                    // Run each check against this object (sequentially for each object)
                    let mut object_diagnostics = Vec::new();
                    for inst_check in registry.checks() {
                        // Filter by check names if specified
                        if let Some(ref enabled) = enabled_checks {
                            if !enabled.contains(inst_check.check.name.as_str()) {
                                continue;
                            }
                        }

                        // Check if this check is ignored for this object
                        if ignore::is_check_ignored(
                            &object.k8s_object.metadata,
                            &inst_check.check.name,
                        ) {
                            continue;
                        }

                        // Run the check
                        let diagnostics = inst_check.run(*context, object);
                        object_diagnostics.extend(diagnostics);
                    }
                    object_diagnostics
                })
                .collect::<Vec<_>>()
        })
        .collect();

    LintResult::new(
        all_diagnostics,
        checks_run,
        objects_checked.load(Ordering::Relaxed),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtinchecks;
    use crate::context::{LintContextImpl, Object, ObjectMetadata};
    use crate::k8s_types::{
        Container, DeploymentLikeSpec, GroupVersionKind, KubeObject, ObjectMeta, PodSpec,
        PodTemplateSpec, SecurityContext, TypedSpec,
    };
    use crate::registry::CheckRegistry;

    fn create_privileged_pod(name: &str) -> Object {
        let container = Container {
            name: "nginx".to_string(),
            image: Some("nginx:latest".to_string()),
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
        let meta = ObjectMeta::new(name);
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
    fn test_run_all_checks() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();
        registry.register_all(checks).unwrap();

        let obj = create_privileged_pod("test-deployment");
        let mut ctx = LintContextImpl::new();
        ctx.add_object(obj);

        let contexts: Vec<&dyn LintContext> = vec![&ctx];
        let result = run(&contexts, &registry, None);

        // Should have diagnostics
        assert!(result.has_diagnostics());
        assert_eq!(result.checks_run, 27); // All 27 built-in checks
        assert_eq!(result.objects_checked, 1);

        // Should have diagnostics from multiple checks
        assert!(result.diagnostic_count() >= 2);
    }

    #[test]
    fn test_run_specific_checks() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();
        registry.register_all(checks).unwrap();

        let obj = create_privileged_pod("test-deployment");
        let mut ctx = LintContextImpl::new();
        ctx.add_object(obj);

        let contexts: Vec<&dyn LintContext> = vec![&ctx];
        let check_names = vec!["no-privileged-containers".to_string()];
        let result = run(&contexts, &registry, Some(&check_names));

        assert!(result.has_diagnostics());
        assert_eq!(result.checks_run, 1); // Only 1 check run
        assert_eq!(result.objects_checked, 1);

        // Should only have diagnostics from privileged check
        assert_eq!(result.diagnostic_count(), 1);
        assert_eq!(result.diagnostics[0].check, "no-privileged-containers");
    }

    #[test]
    fn test_run_with_ignore_annotation() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();
        registry.register_all(checks).unwrap();

        let mut obj = create_privileged_pod("test-deployment");
        // Add ignore annotation
        obj.k8s_object.metadata.annotations.insert(
            "ignore-check.kube-linter.io/no-privileged-containers".to_string(),
            "This is a test".to_string(),
        );

        let mut ctx = LintContextImpl::new();
        ctx.add_object(obj);

        let contexts: Vec<&dyn LintContext> = vec![&ctx];
        let result = run(&contexts, &registry, None);

        // Should not have privileged diagnostic (it's ignored)
        for diagnostic in &result.diagnostics {
            assert_ne!(diagnostic.check, "no-privileged-containers");
        }
    }

    #[test]
    fn test_run_multiple_contexts() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();
        registry.register_all(checks).unwrap();

        let obj1 = create_privileged_pod("deployment-1");
        let obj2 = create_privileged_pod("deployment-2");

        let mut ctx1 = LintContextImpl::new();
        ctx1.add_object(obj1);

        let mut ctx2 = LintContextImpl::new();
        ctx2.add_object(obj2);

        let contexts: Vec<&dyn LintContext> = vec![&ctx1, &ctx2];
        let result = run(&contexts, &registry, None);

        assert!(result.has_diagnostics());
        assert_eq!(result.objects_checked, 2);

        // Should have diagnostics from both objects
        let by_object = result.diagnostics_by_object();
        assert_eq!(by_object.len(), 2);
    }

    #[test]
    fn test_run_with_no_objects() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();
        registry.register_all(checks).unwrap();

        let ctx = LintContextImpl::new();
        let contexts: Vec<&dyn LintContext> = vec![&ctx];
        let result = run(&contexts, &registry, None);

        assert!(!result.has_diagnostics());
        assert_eq!(result.objects_checked, 0);
        assert_eq!(result.diagnostic_count(), 0);
    }

    #[test]
    fn test_diagnostics_by_object() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();
        registry.register_all(checks).unwrap();

        let obj1 = create_privileged_pod("deployment-1");
        let obj2 = create_privileged_pod("deployment-2");

        let mut ctx = LintContextImpl::new();
        ctx.add_object(obj1);
        ctx.add_object(obj2);

        let contexts: Vec<&dyn LintContext> = vec![&ctx];
        let result = run(&contexts, &registry, None);

        let by_object = result.diagnostics_by_object();
        assert_eq!(by_object.len(), 2);

        // Each object should have multiple diagnostics
        for (_name, diagnostics) in by_object {
            assert!(!diagnostics.is_empty());
        }
    }
}
