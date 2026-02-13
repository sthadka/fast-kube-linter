//! Helm chart rendering support
//!
//! This module provides functionality for rendering Helm charts by shelling out
//! to the `helm` command line tool.

use super::yaml_parser::{parse_yaml, ParseResult};
use super::{InvalidObject, LintContextImpl, Object, ObjectMetadata};
use anyhow::{Context as AnyhowContext, Result};
use std::path::Path;
use std::process::Command;

/// Render a Helm chart and create a LintContext
///
/// # Arguments
///
/// * `chart_path` - Path to the Helm chart directory (containing Chart.yaml)
///
/// # Returns
///
/// A LintContextImpl containing the rendered objects, or an error if rendering fails
pub fn render_helm_chart(chart_path: &Path) -> Result<LintContextImpl> {
    // Check if helm binary is available
    if !is_helm_available() {
        anyhow::bail!(
            "helm command not found in PATH. Install helm to lint Helm charts: https://helm.sh/docs/intro/install/"
        );
    }

    // Run helm template to render the chart
    let output = Command::new("helm")
        .arg("template")
        .arg("release-name") // Use a placeholder release name
        .arg(chart_path)
        .output()
        .with_context(|| format!("Failed to execute helm template on {}", chart_path.display()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!(
            "helm template failed for {}: {}",
            chart_path.display(),
            stderr
        );
    }

    // Parse the rendered YAML
    let rendered_yaml = String::from_utf8(output.stdout)
        .context("helm template output is not valid UTF-8")?;

    let parse_result = parse_yaml(&rendered_yaml)
        .with_context(|| format!("Failed to parse rendered YAML from {}", chart_path.display()))?;

    // Create context from parsed objects
    let mut ctx = LintContextImpl::new();
    add_parse_result_to_context(&mut ctx, parse_result, &format!("{} (helm)", chart_path.display()));

    Ok(ctx)
}

/// Check if helm binary is available in PATH
fn is_helm_available() -> bool {
    Command::new("helm")
        .arg("version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Add parse result to context
fn add_parse_result_to_context(
    ctx: &mut LintContextImpl,
    parse_result: ParseResult,
    file_path: &str,
) {
    for k8s_object in parse_result.objects {
        let metadata = ObjectMetadata::new(file_path, vec![]);
        let object = Object::new(metadata, k8s_object);
        ctx.add_object(object);
    }
    for error in parse_result.errors {
        let metadata = ObjectMetadata::new(file_path, vec![]);
        ctx.add_invalid_object(InvalidObject::new(metadata, error.error));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::LintContext;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_is_helm_available() {
        // This test depends on whether helm is installed
        // We just check it doesn't panic
        let _ = is_helm_available();
    }

    #[test]
    fn test_render_helm_chart_not_available() {
        if is_helm_available() {
            // Skip if helm is installed
            return;
        }

        let temp_dir = TempDir::new().unwrap();
        let chart_yaml = r#"
apiVersion: v2
name: test-chart
version: 1.0.0
"#;
        fs::write(temp_dir.path().join("Chart.yaml"), chart_yaml).unwrap();

        let result = render_helm_chart(temp_dir.path());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("helm command not found"));
    }

    #[test]
    fn test_render_simple_helm_chart() {
        if !is_helm_available() {
            // Skip if helm not installed
            eprintln!("Skipping test_render_simple_helm_chart: helm not installed");
            return;
        }

        let temp_dir = TempDir::new().unwrap();

        // Create a minimal Helm chart
        let chart_yaml = r#"
apiVersion: v2
name: test-chart
version: 1.0.0
description: A test chart
"#;
        fs::write(temp_dir.path().join("Chart.yaml"), chart_yaml).unwrap();

        // Create templates directory
        let templates_dir = temp_dir.path().join("templates");
        fs::create_dir(&templates_dir).unwrap();

        // Create a simple template
        let pod_template = r#"
apiVersion: v1
kind: Pod
metadata:
  name: test-pod
spec:
  containers:
  - name: nginx
    image: nginx:1.19
"#;
        fs::write(templates_dir.join("pod.yaml"), pod_template).unwrap();

        // Render the chart
        let ctx = render_helm_chart(temp_dir.path()).unwrap();

        // Verify we got objects
        assert!(ctx.objects().len() > 0, "Should have rendered at least one object");

        // Verify the object is the pod
        let pod = &ctx.objects()[0];
        assert_eq!(pod.k8s_object.gvk.kind, "Pod");
        assert_eq!(pod.k8s_object.metadata.name, "test-pod");
    }
}
