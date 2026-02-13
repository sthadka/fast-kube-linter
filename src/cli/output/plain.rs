//! Plain text output formatter
//!
//! This formatter outputs lint results in a human-readable plain text format
//! with optional color support.

use crate::cli::output::{ColorMode, OutputFormatter};
use crate::run::LintResult;
use colored::*;
use std::io::Write;

/// Plain text output formatter
pub struct PlainFormatter;

impl PlainFormatter {
    /// Create a new plain text formatter
    pub fn new() -> Self {
        Self
    }
}

impl Default for PlainFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputFormatter for PlainFormatter {
    fn format(
        &self,
        result: &LintResult,
        writer: &mut dyn Write,
        color_mode: ColorMode,
    ) -> std::io::Result<()> {
        // Configure colored crate based on color mode
        if color_mode.should_use_color() {
            colored::control::set_override(true);
        } else {
            colored::control::set_override(false);
        }

        // If no diagnostics, print success message
        if !result.has_diagnostics() {
            writeln!(
                writer,
                "{}",
                "No lint errors found!".green().bold()
            )?;
            return Ok(());
        }

        // Print diagnostics grouped by object
        for (_object_name, diagnostics) in result.diagnostics_by_object() {
            for diagnostic in diagnostics {
                let obj = &diagnostic.object;
                let k8s_obj = &obj.k8s_object;

                // Get file path
                let file_path = &obj.metadata.file_path;

                // Build object identifier: namespace/name or just name
                let object_id = if let Some(ns) = &k8s_obj.metadata.namespace {
                    format!("{}/{}", ns, k8s_obj.metadata.name)
                } else {
                    k8s_obj.metadata.name.clone()
                };

                // Format GVK as apiVersion/kind
                let gvk_str = if k8s_obj.gvk.group.is_empty() {
                    format!("{}/{}", k8s_obj.gvk.version, k8s_obj.gvk.kind)
                } else {
                    format!(
                        "{}/{}/{}",
                        k8s_obj.gvk.group, k8s_obj.gvk.version, k8s_obj.gvk.kind
                    )
                };

                // Format the diagnostic line
                // Format: '<file_path>: (object: <namespace>/<name> <gvk>) <message> (check: <check_name>, remediation: <remediation>)'
                writeln!(
                    writer,
                    "{}: ({}: {} {}) {} ({}: {}, {}: {})",
                    file_path.cyan(),
                    "object".white(),
                    object_id.yellow(),
                    gvk_str.white(),
                    diagnostic.diagnostic.message.red(),
                    "check".white(),
                    diagnostic.check.cyan(),
                    "remediation".white(),
                    diagnostic.remediation.green()
                )?;
            }
        }

        // Print summary
        writeln!(writer)?;
        writeln!(
            writer,
            "{} {} diagnostic(s) found in {} object(s)",
            "Summary:".bold(),
            result.diagnostic_count().to_string().red().bold(),
            result.objects_checked.to_string().yellow()
        )?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtinchecks;
    use crate::context::{LintContext, LintContextImpl, Object, ObjectMetadata};
    use crate::k8s_types::{
        Container, DeploymentLikeSpec, GroupVersionKind, KubeObject, ObjectMeta, PodSpec,
        PodTemplateSpec, SecurityContext, TypedSpec,
    };
    use crate::registry::CheckRegistry;
    use crate::run;

    fn create_test_pod(name: &str, namespace: Option<&str>) -> Object {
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
        let mut meta = ObjectMeta::new(name);
        if let Some(ns) = namespace {
            meta.namespace = Some(ns.to_string());
        }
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
    fn test_plain_formatter_no_diagnostics() {
        let formatter = PlainFormatter::new();
        let result = LintResult::new(Vec::new(), 3, 0);
        let mut output = Vec::new();

        formatter
            .format(&result, &mut output, ColorMode::Never)
            .unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("No lint errors found!"));
    }

    #[test]
    fn test_plain_formatter_with_diagnostics() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();
        registry.register_all(checks).unwrap();

        let obj = create_test_pod("test-deployment", Some("default"));
        let mut ctx = LintContextImpl::new();
        ctx.add_object(obj);

        let contexts: Vec<&dyn LintContext> = vec![&ctx];
        let result = run::run(&contexts, &registry, None);

        let formatter = PlainFormatter::new();
        let mut output = Vec::new();

        formatter
            .format(&result, &mut output, ColorMode::Never)
            .unwrap();

        let output_str = String::from_utf8(output).unwrap();

        // Should contain file path
        assert!(output_str.contains("test.yaml"));

        // Should contain object identifier
        assert!(output_str.contains("default/test-deployment"));

        // Should contain GVK
        assert!(output_str.contains("apps/v1/Deployment"));

        // Should contain check name
        assert!(output_str.contains("check:"));

        // Should contain remediation
        assert!(output_str.contains("remediation:"));

        // Should contain summary
        assert!(output_str.contains("Summary:"));
        assert!(output_str.contains("diagnostic(s) found"));
    }

    #[test]
    fn test_plain_formatter_without_namespace() {
        let mut registry = CheckRegistry::new();
        let checks = builtinchecks::get_builtin_checks().unwrap();
        registry.register_all(checks).unwrap();

        let obj = create_test_pod("test-deployment", None);
        let mut ctx = LintContextImpl::new();
        ctx.add_object(obj);

        let contexts: Vec<&dyn LintContext> = vec![&ctx];
        let result = run::run(&contexts, &registry, None);

        let formatter = PlainFormatter::new();
        let mut output = Vec::new();

        formatter
            .format(&result, &mut output, ColorMode::Never)
            .unwrap();

        let output_str = String::from_utf8(output).unwrap();

        // Should contain object name without namespace prefix
        assert!(output_str.contains("test-deployment"));
        // Should not have namespace/ prefix
        assert!(!output_str.contains("default/test-deployment"));
    }

    #[test]
    fn test_plain_formatter_with_color() {
        let formatter = PlainFormatter::new();
        let result = LintResult::new(Vec::new(), 3, 0);
        let mut output = Vec::new();

        // Just ensure it doesn't panic with colors enabled
        formatter
            .format(&result, &mut output, ColorMode::Always)
            .unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("No lint errors found!"));
    }
}
