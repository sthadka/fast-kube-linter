//! Kustomize directory rendering support
//!
//! This module provides functionality for rendering Kustomize directories by shelling out
//! to the `kustomize` or `kubectl kustomize` command line tools.

use super::yaml_parser::{parse_yaml, ParseResult};
use super::{InvalidObject, LintContextImpl, Object, ObjectMetadata};
use anyhow::{Context as AnyhowContext, Result};
use std::path::Path;
use std::process::Command;

/// Render a Kustomize directory and create a LintContext
///
/// # Arguments
///
/// * `dir_path` - Path to the Kustomize directory (containing kustomization.yaml)
///
/// # Returns
///
/// A LintContextImpl containing the rendered objects, or an error if rendering fails
pub fn render_kustomize(dir_path: &Path) -> Result<LintContextImpl> {
    // Try kustomize first, then kubectl kustomize
    let rendered_yaml = if is_kustomize_available() {
        render_with_kustomize(dir_path)?
    } else if is_kubectl_kustomize_available() {
        render_with_kubectl_kustomize(dir_path)?
    } else {
        anyhow::bail!(
            "Neither 'kustomize' nor 'kubectl kustomize' command found in PATH. \
             Install kustomize (https://kubectl.docs.kubernetes.io/installation/kustomize/) \
             or kubectl to lint Kustomize directories"
        );
    };

    // Parse the rendered YAML
    let parse_result = parse_yaml(&rendered_yaml)
        .with_context(|| format!("Failed to parse rendered YAML from {}", dir_path.display()))?;

    // Create context from parsed objects
    let mut ctx = LintContextImpl::new();
    add_parse_result_to_context(&mut ctx, parse_result, &format!("{} (kustomize)", dir_path.display()));

    Ok(ctx)
}

/// Render using kustomize build command
fn render_with_kustomize(dir_path: &Path) -> Result<String> {
    let output = Command::new("kustomize")
        .arg("build")
        .arg(dir_path)
        .output()
        .with_context(|| format!("Failed to execute kustomize build on {}", dir_path.display()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!(
            "kustomize build failed for {}: {}",
            dir_path.display(),
            stderr
        );
    }

    String::from_utf8(output.stdout)
        .context("kustomize build output is not valid UTF-8")
}

/// Render using kubectl kustomize command
fn render_with_kubectl_kustomize(dir_path: &Path) -> Result<String> {
    let output = Command::new("kubectl")
        .arg("kustomize")
        .arg(dir_path)
        .output()
        .with_context(|| format!("Failed to execute kubectl kustomize on {}", dir_path.display()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!(
            "kubectl kustomize failed for {}: {}",
            dir_path.display(),
            stderr
        );
    }

    String::from_utf8(output.stdout)
        .context("kubectl kustomize output is not valid UTF-8")
}

/// Check if kustomize binary is available in PATH
fn is_kustomize_available() -> bool {
    Command::new("kustomize")
        .arg("version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Check if kubectl with kustomize subcommand is available
fn is_kubectl_kustomize_available() -> bool {
    Command::new("kubectl")
        .arg("version")
        .arg("--client")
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
    fn test_is_kustomize_available() {
        // This test depends on whether kustomize is installed
        // We just check it doesn't panic
        let _ = is_kustomize_available();
    }

    #[test]
    fn test_is_kubectl_kustomize_available() {
        // This test depends on whether kubectl is installed
        // We just check it doesn't panic
        let _ = is_kubectl_kustomize_available();
    }

    #[test]
    fn test_render_kustomize_not_available() {
        if is_kustomize_available() || is_kubectl_kustomize_available() {
            // Skip if kustomize or kubectl is installed
            return;
        }

        let temp_dir = TempDir::new().unwrap();
        let kustomization_yaml = r#"
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
resources:
  - deployment.yaml
"#;
        fs::write(temp_dir.path().join("kustomization.yaml"), kustomization_yaml).unwrap();

        let result = render_kustomize(temp_dir.path());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("command found in PATH"));
    }

    #[test]
    fn test_render_simple_kustomize() {
        if !is_kustomize_available() && !is_kubectl_kustomize_available() {
            // Skip if neither kustomize nor kubectl is installed
            eprintln!("Skipping test_render_simple_kustomize: kustomize/kubectl not installed");
            return;
        }

        let temp_dir = TempDir::new().unwrap();

        // Create a simple deployment
        let deployment_yaml = r#"
apiVersion: apps/v1
kind: Deployment
metadata:
  name: test-deployment
spec:
  replicas: 1
  selector:
    matchLabels:
      app: test
  template:
    metadata:
      labels:
        app: test
    spec:
      containers:
      - name: nginx
        image: nginx:1.19
"#;
        fs::write(temp_dir.path().join("deployment.yaml"), deployment_yaml).unwrap();

        // Create kustomization.yaml
        let kustomization_yaml = r#"
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
resources:
  - deployment.yaml
"#;
        fs::write(temp_dir.path().join("kustomization.yaml"), kustomization_yaml).unwrap();

        // Render the kustomization
        let ctx = render_kustomize(temp_dir.path()).unwrap();

        // Verify we got objects
        assert!(ctx.objects().len() > 0, "Should have rendered at least one object");

        // Verify the object is the deployment
        let deployment = &ctx.objects()[0];
        assert_eq!(deployment.k8s_object.gvk.kind, "Deployment");
        assert_eq!(deployment.k8s_object.metadata.name, "test-deployment");
    }
}
