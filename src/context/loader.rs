//! File loading and context creation
//!
//! This module provides functionality for discovering and loading Kubernetes YAML files
//! from the filesystem or stdin.

use super::{helm, kustomize};
use super::yaml_parser::{parse_yaml, ParseResult};
use super::{InvalidObject, LintContextImpl, Object, ObjectMetadata};
use anyhow::{Context as AnyhowContext, Result};
use globset::{Glob, GlobSet, GlobSetBuilder};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Warning types for file loading
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadWarning {
    /// Helm chart detected but not supported yet
    HelmNotSupported(PathBuf),
    /// Kustomize directory detected but not supported yet
    KustomizeNotSupported(PathBuf),
}

/// Result of loading files
#[derive(Debug)]
pub struct LoadResult {
    /// Lint contexts created from loaded files
    pub contexts: Vec<LintContextImpl>,
    /// Warnings encountered during loading
    pub warnings: Vec<LoadWarning>,
}

impl LoadResult {
    /// Create a new LoadResult
    pub fn new(contexts: Vec<LintContextImpl>, warnings: Vec<LoadWarning>) -> Self {
        Self {
            contexts,
            warnings,
        }
    }
}

/// Create lint contexts from input paths
///
/// # Arguments
///
/// * `paths` - List of file or directory paths to load (use "-" for stdin)
/// * `exclude_patterns` - Optional glob patterns for paths to exclude
///
/// # Returns
///
/// A LoadResult containing contexts and any warnings encountered.
///
/// # Example
///
/// ```no_run
/// use fast_kube_linter::context::loader::create_contexts;
///
/// let result = create_contexts(&["./manifests".to_string()], None).unwrap();
/// println!("Loaded {} context(s)", result.contexts.len());
/// ```
pub fn create_contexts(
    paths: &[String],
    exclude_patterns: Option<&[String]>,
) -> Result<LoadResult> {
    let mut all_contexts = Vec::new();
    let mut warnings = Vec::new();

    // Build exclude globset
    let exclude_set = if let Some(patterns) = exclude_patterns {
        build_globset(patterns)?
    } else {
        build_globset(&[])?
    };

    for path_str in paths {
        if path_str == "-" {
            // Read from stdin
            let ctx = load_from_stdin()?;
            all_contexts.push(ctx);
        } else {
            let path = Path::new(path_str);
            if path.is_file() {
                // Load single file
                let ctx = load_file(path)?;
                all_contexts.push(ctx);
            } else if path.is_dir() {
                // Walk directory
                let (contexts, dir_warnings) = load_directory(path, &exclude_set)?;
                all_contexts.extend(contexts);
                warnings.extend(dir_warnings);
            } else {
                anyhow::bail!("Path does not exist: {}", path_str);
            }
        }
    }

    Ok(LoadResult::new(all_contexts, warnings))
}

/// Build a globset from patterns
fn build_globset(patterns: &[String]) -> Result<GlobSet> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let glob = Glob::new(pattern)
            .with_context(|| format!("Invalid glob pattern: {}", pattern))?;
        builder.add(glob);
    }
    Ok(builder.build()?)
}

/// Load YAML from stdin
fn load_from_stdin() -> Result<LintContextImpl> {
    let mut content = String::new();
    io::stdin()
        .read_to_string(&mut content)
        .context("Failed to read from stdin")?;

    let parse_result = parse_yaml(&content).context("Failed to parse YAML from stdin")?;
    let mut ctx = LintContextImpl::new();
    add_parse_result_to_context(&mut ctx, parse_result, "<stdin>");
    Ok(ctx)
}

/// Load a single YAML file
fn load_file(path: &Path) -> Result<LintContextImpl> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    let parse_result = parse_yaml(&content)
        .with_context(|| format!("Failed to parse YAML from {}", path.display()))?;

    let mut ctx = LintContextImpl::new();
    add_parse_result_to_context(&mut ctx, parse_result, &path.display().to_string());
    Ok(ctx)
}

/// Load all YAML files from a directory
fn load_directory(
    dir: &Path,
    exclude_set: &GlobSet,
) -> Result<(Vec<LintContextImpl>, Vec<LoadWarning>)> {
    let mut contexts = Vec::new();
    let mut warnings = Vec::new();
    let mut processed_helm_charts = std::collections::HashSet::new();
    let mut processed_kustomize_dirs = std::collections::HashSet::new();

    for entry in WalkDir::new(dir)
        .follow_links(true)
        .into_iter()
        .filter_entry(|e| {
            // Skip excluded paths
            !exclude_set.is_match(e.path())
        })
    {
        let entry = entry?;
        let path = entry.path();

        // Skip directories
        if !path.is_file() {
            // Check for Helm/Kustomize markers
            if path.is_dir() {
                if is_helm_chart(path) {
                    // Try to render the Helm chart
                    match helm::render_helm_chart(path) {
                        Ok(ctx) => {
                            contexts.push(ctx);
                            processed_helm_charts.insert(path.to_path_buf());
                        }
                        Err(e) => {
                            // If helm rendering fails, add a warning
                            eprintln!("Warning: Failed to render Helm chart at {}: {}", path.display(), e);
                            warnings.push(LoadWarning::HelmNotSupported(path.to_path_buf()));
                        }
                    }
                } else if is_kustomize_dir(path) {
                    // Try to render the Kustomize directory
                    match kustomize::render_kustomize(path) {
                        Ok(ctx) => {
                            contexts.push(ctx);
                            processed_kustomize_dirs.insert(path.to_path_buf());
                        }
                        Err(e) => {
                            // If kustomize rendering fails, add a warning
                            eprintln!("Warning: Failed to render Kustomize directory at {}: {}", path.display(), e);
                            warnings.push(LoadWarning::KustomizeNotSupported(path.to_path_buf()));
                        }
                    }
                }
            }
            continue;
        }

        // Check if file is a YAML file
        if !is_yaml_file(path) {
            continue;
        }

        // Skip YAML files that are part of a processed Helm chart or Kustomize directory
        if is_part_of_helm_chart(path, &processed_helm_charts) {
            continue;
        }
        if is_part_of_kustomize_dir(path, &processed_kustomize_dirs) {
            continue;
        }

        // Load the file
        match load_file(path) {
            Ok(ctx) => contexts.push(ctx),
            Err(e) => {
                // Log error but continue processing other files
                eprintln!("Warning: Failed to load {}: {}", path.display(), e);
            }
        }
    }

    Ok((contexts, warnings))
}

/// Check if a path is a YAML file
fn is_yaml_file(path: &Path) -> bool {
    if let Some(ext) = path.extension() {
        let ext_str = ext.to_string_lossy().to_lowercase();
        ext_str == "yaml" || ext_str == "yml"
    } else {
        false
    }
}

/// Check if a directory contains a Helm chart
fn is_helm_chart(path: &Path) -> bool {
    path.join("Chart.yaml").exists() || path.join("Chart.yml").exists()
}

/// Check if a directory contains Kustomize files
fn is_kustomize_dir(path: &Path) -> bool {
    path.join("kustomization.yaml").exists() || path.join("kustomization.yml").exists()
}

/// Check if a file is part of a Helm chart directory that has already been processed
fn is_part_of_helm_chart(
    file_path: &Path,
    processed_helm_charts: &std::collections::HashSet<PathBuf>,
) -> bool {
    // Check if any parent directory of this file is a processed Helm chart
    let mut current = file_path;
    while let Some(parent) = current.parent() {
        if processed_helm_charts.contains(parent) {
            return true;
        }
        current = parent;
    }
    false
}

/// Check if a file is part of a Kustomize directory that has already been processed
fn is_part_of_kustomize_dir(
    file_path: &Path,
    processed_kustomize_dirs: &std::collections::HashSet<PathBuf>,
) -> bool {
    // Check if any parent directory of this file is a processed Kustomize directory
    let mut current = file_path;
    while let Some(parent) = current.parent() {
        if processed_kustomize_dirs.contains(parent) {
            return true;
        }
        current = parent;
    }
    false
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
    use super::super::LintContext;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_is_yaml_file() {
        assert!(is_yaml_file(Path::new("test.yaml")));
        assert!(is_yaml_file(Path::new("test.yml")));
        assert!(is_yaml_file(Path::new("TEST.YAML")));
        assert!(!is_yaml_file(Path::new("test.txt")));
        assert!(!is_yaml_file(Path::new("test")));
    }

    #[test]
    fn test_load_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("deployment.yaml");

        let yaml = r#"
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
        fs::write(&file_path, yaml).unwrap();

        let ctx = load_file(&file_path).unwrap();
        assert_eq!(ctx.objects().len(), 1);
        assert_eq!(ctx.objects()[0].k8s_object.metadata.name, "test-deployment");
    }

    #[test]
    fn test_load_directory() {
        let temp_dir = TempDir::new().unwrap();

        // Create some YAML files
        let file1 = temp_dir.path().join("deployment.yaml");
        let file2 = temp_dir.path().join("service.yaml");
        let file3 = temp_dir.path().join("README.md");

        fs::write(&file1, "apiVersion: v1\nkind: Pod\nmetadata:\n  name: pod1").unwrap();
        fs::write(&file2, "apiVersion: v1\nkind: Service\nmetadata:\n  name: svc1").unwrap();
        fs::write(&file3, "# Not YAML").unwrap();

        let exclude_set = build_globset(&[]).unwrap();
        let (contexts, warnings) = load_directory(temp_dir.path(), &exclude_set).unwrap();

        // Should load 2 contexts (one per YAML file)
        assert_eq!(contexts.len(), 2);
        assert_eq!(warnings.len(), 0);
    }

    #[test]
    fn test_load_directory_with_exclude() {
        let temp_dir = TempDir::new().unwrap();

        // Create some YAML files
        let file1 = temp_dir.path().join("deployment.yaml");
        let file2 = temp_dir.path().join("ignored.yaml");

        fs::write(&file1, "apiVersion: v1\nkind: Pod\nmetadata:\n  name: pod1").unwrap();
        fs::write(&file2, "apiVersion: v1\nkind: Service\nmetadata:\n  name: svc1").unwrap();

        let exclude_set = build_globset(&["**/ignored.yaml".to_string()]).unwrap();
        let (contexts, _) = load_directory(temp_dir.path(), &exclude_set).unwrap();

        // Should only load 1 context (ignored.yaml is excluded)
        assert_eq!(contexts.len(), 1);
    }

    #[test]
    fn test_helm_detection() {
        let temp_dir = TempDir::new().unwrap();
        fs::write(temp_dir.path().join("Chart.yaml"), "name: mychart").unwrap();

        assert!(is_helm_chart(temp_dir.path()));
        assert!(!is_helm_chart(Path::new("/nonexistent")));
    }

    #[test]
    fn test_kustomize_detection() {
        let temp_dir = TempDir::new().unwrap();
        fs::write(temp_dir.path().join("kustomization.yaml"), "resources: []").unwrap();

        assert!(is_kustomize_dir(temp_dir.path()));
        assert!(!is_kustomize_dir(Path::new("/nonexistent")));
    }

    #[test]
    fn test_create_contexts_single_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("deployment.yaml");

        fs::write(&file_path, "apiVersion: v1\nkind: Pod\nmetadata:\n  name: pod1").unwrap();

        let result = create_contexts(&[file_path.display().to_string()], None).unwrap();

        assert_eq!(result.contexts.len(), 1);
        assert_eq!(result.warnings.len(), 0);
    }

    #[test]
    fn test_create_contexts_directory() {
        let temp_dir = TempDir::new().unwrap();

        fs::write(
            temp_dir.path().join("pod.yaml"),
            "apiVersion: v1\nkind: Pod\nmetadata:\n  name: pod1",
        )
        .unwrap();
        fs::write(
            temp_dir.path().join("svc.yaml"),
            "apiVersion: v1\nkind: Service\nmetadata:\n  name: svc1",
        )
        .unwrap();

        let result = create_contexts(&[temp_dir.path().display().to_string()], None).unwrap();

        assert_eq!(result.contexts.len(), 2);
    }

    #[test]
    fn test_create_contexts_with_helm_warning() {
        let temp_dir = TempDir::new().unwrap();
        fs::write(temp_dir.path().join("Chart.yaml"), "name: mychart").unwrap();

        let result = create_contexts(&[temp_dir.path().display().to_string()], None).unwrap();

        assert_eq!(result.warnings.len(), 1);
        assert!(matches!(
            result.warnings[0],
            LoadWarning::HelmNotSupported(_)
        ));
    }
}
