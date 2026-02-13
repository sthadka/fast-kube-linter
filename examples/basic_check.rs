//! Basic example demonstrating a simple policy check
//!
//! This example shows how to:
//! 1. Parse Kubernetes YAML
//! 2. Create a simple check function
//! 3. Run the check against parsed objects
//! 4. Display diagnostics
//!
//! Run with: cargo run --example basic_check

use fast_kube_linter::{
    check::CheckFn,
    context::{LintContext, LintContextImpl, Object, ObjectMetadata},
    context::yaml_parser::parse_yaml,
    diagnostic::Diagnostic,
    k8s_types::TypedSpec,
};

fn main() {
    println!("=== Fast Kube Linter - Basic Policy Check Example ===\n");

    // Sample YAML with a privileged container (security issue)
    let yaml = r#"
apiVersion: v1
kind: Pod
metadata:
  name: bad-pod
  namespace: default
spec:
  containers:
    - name: privileged-container
      image: nginx:latest
      securityContext:
        privileged: true
        readOnlyRootFilesystem: false
---
apiVersion: apps/v1
kind: Deployment
metadata:
  name: good-deployment
  namespace: production
spec:
  replicas: 3
  selector:
    matchLabels:
      app: nginx
  template:
    metadata:
      labels:
        app: nginx
    spec:
      containers:
        - name: nginx
          image: nginx:1.19
          securityContext:
            privileged: false
            readOnlyRootFilesystem: true
"#;

    println!("Parsing YAML...");
    let parse_result = parse_yaml(yaml).expect("Failed to parse YAML");

    println!("Found {} objects", parse_result.objects.len());
    if !parse_result.errors.is_empty() {
        println!("Parse errors: {}", parse_result.errors.len());
    }
    println!();

    // Create a lint context with the parsed objects
    let mut ctx = LintContextImpl::new();
    for k8s_obj in parse_result.objects {
        let obj_meta = ObjectMetadata::new("example.yaml", vec![]);
        ctx.add_object(Object::new(obj_meta, k8s_obj));
    }

    // Create a simple "privileged container" check
    let privileged_check: CheckFn = Box::new(|_ctx, obj| {
        let mut diagnostics = Vec::new();

        // Only check objects with typed specs
        if let Some(TypedSpec::DeploymentLike(spec)) = &obj.k8s_object.typed {
            // Check all containers in the pod template
            for container in &spec.pod_template.spec.containers {
                if let Some(sec_ctx) = &container.security_context {
                    if sec_ctx.privileged == Some(true) {
                        diagnostics.push(Diagnostic::new(format!(
                            "Container '{}' is running in privileged mode",
                            container.name
                        )));
                    }
                }
            }
        }

        diagnostics
    });

    // Create a "read-only root filesystem" check
    let readonly_check: CheckFn = Box::new(|_ctx, obj| {
        let mut diagnostics = Vec::new();

        if let Some(TypedSpec::DeploymentLike(spec)) = &obj.k8s_object.typed {
            for container in &spec.pod_template.spec.containers {
                if let Some(sec_ctx) = &container.security_context {
                    if sec_ctx.read_only_root_filesystem != Some(true) {
                        diagnostics.push(Diagnostic::new(format!(
                            "Container '{}' does not have read-only root filesystem",
                            container.name
                        )));
                    }
                } else {
                    diagnostics.push(Diagnostic::new(format!(
                        "Container '{}' has no security context (should set readOnlyRootFilesystem: true)",
                        container.name
                    )));
                }
            }
        }

        diagnostics
    });

    // Create a "latest tag" check
    let latest_tag_check: CheckFn = Box::new(|_ctx, obj| {
        let mut diagnostics = Vec::new();

        if let Some(TypedSpec::DeploymentLike(spec)) = &obj.k8s_object.typed {
            for container in &spec.pod_template.spec.containers {
                if let Some(image) = &container.image {
                    if image.ends_with(":latest") || !image.contains(':') {
                        diagnostics.push(Diagnostic::new(format!(
                            "Container '{}' uses image '{}' with 'latest' tag (should use explicit version)",
                            container.name, image
                        )));
                    }
                }
            }
        }

        diagnostics
    });

    // Run all checks
    println!("Running policy checks...\n");

    let checks = vec![
        ("privileged-containers", privileged_check),
        ("read-only-root-filesystem", readonly_check),
        ("no-latest-tag", latest_tag_check),
    ];

    let mut total_issues = 0;

    for obj in ctx.objects() {
        let obj_name = format!(
            "{}/{} ({})",
            obj.k8s_object.metadata.namespace.as_deref().unwrap_or("default"),
            obj.k8s_object.metadata.name,
            obj.k8s_object.gvk.kind
        );

        let mut obj_issues = Vec::new();

        for (check_name, check_fn) in &checks {
            let diagnostics = check_fn(&ctx as &dyn LintContext, obj);
            for diag in diagnostics {
                obj_issues.push((check_name, diag));
            }
        }

        if !obj_issues.is_empty() {
            println!("📋 Object: {}", obj_name);
            for (check_name, diag) in obj_issues {
                println!("  ❌ [{}] {}", check_name, diag.message);
                total_issues += 1;
            }
            println!();
        }
    }

    // Summary
    println!("=== Summary ===");
    println!("Total objects checked: {}", ctx.objects().len());
    println!("Total issues found: {}", total_issues);

    if total_issues > 0 {
        println!("\n⚠️  Policy violations detected!");
        std::process::exit(1);
    } else {
        println!("\n✅ All checks passed!");
    }
}
