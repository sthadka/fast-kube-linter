//! Example showing a deployment that passes all policy checks
//!
//! Run with: cargo run --example passing_check

use fast_kube_linter::{
    check::CheckFn,
    context::{LintContext, LintContextImpl, Object, ObjectMetadata},
    context::yaml_parser::parse_yaml,
    diagnostic::Diagnostic,
    k8s_types::TypedSpec,
};

fn main() {
    println!("=== Fast Kube Linter - Passing Check Example ===\n");

    // Sample YAML with secure configuration
    let yaml = r#"
apiVersion: apps/v1
kind: Deployment
metadata:
  name: secure-deployment
  namespace: production
  labels:
    app: web
    environment: production
spec:
  replicas: 3
  selector:
    matchLabels:
      app: web
  template:
    metadata:
      labels:
        app: web
    spec:
      containers:
        - name: nginx
          image: nginx:1.21.6  # Explicit version tag
          securityContext:
            privileged: false
            readOnlyRootFilesystem: true
            runAsNonRoot: true
            runAsUser: 1000
            allowPrivilegeEscalation: false
            capabilities:
              drop:
                - ALL
          resources:
            requests:
              cpu: "100m"
              memory: "128Mi"
            limits:
              cpu: "200m"
              memory: "256Mi"
"#;

    println!("Parsing secure deployment YAML...");
    let parse_result = parse_yaml(yaml).expect("Failed to parse YAML");
    println!("Found {} objects\n", parse_result.objects.len());

    let mut ctx = LintContextImpl::new();
    for k8s_obj in parse_result.objects {
        let obj_meta = ObjectMetadata::new("secure.yaml", vec![]);
        ctx.add_object(Object::new(obj_meta, k8s_obj));
    }

    // Same checks as basic_check example
    let checks: Vec<(&str, CheckFn)> = vec![
        (
            "no-privileged-containers",
            Box::new(|_ctx, obj| {
                let mut diagnostics = Vec::new();
                if let Some(TypedSpec::DeploymentLike(spec)) = &obj.k8s_object.typed {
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
            }),
        ),
        (
            "read-only-root-filesystem",
            Box::new(|_ctx, obj| {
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
                        }
                    }
                }
                diagnostics
            }),
        ),
        (
            "no-latest-tag",
            Box::new(|_ctx, obj| {
                let mut diagnostics = Vec::new();
                if let Some(TypedSpec::DeploymentLike(spec)) = &obj.k8s_object.typed {
                    for container in &spec.pod_template.spec.containers {
                        if let Some(image) = &container.image {
                            if image.ends_with(":latest") || !image.contains(':') {
                                diagnostics.push(Diagnostic::new(format!(
                                    "Container '{}' uses 'latest' tag",
                                    container.name
                                )));
                            }
                        }
                    }
                }
                diagnostics
            }),
        ),
    ];

    println!("Running {} policy checks...\n", checks.len());

    let mut total_issues = 0;

    for obj in ctx.objects() {
        let obj_name = format!(
            "{}/{} ({})",
            obj.k8s_object.metadata.namespace.as_deref().unwrap_or("default"),
            obj.k8s_object.metadata.name,
            obj.k8s_object.gvk.kind
        );

        println!("Checking: {}", obj_name);

        for (check_name, check_fn) in &checks {
            let diagnostics = check_fn(&ctx as &dyn LintContext, obj);
            if diagnostics.is_empty() {
                println!("  ✅ [{}] PASS", check_name);
            } else {
                for diag in diagnostics {
                    println!("  ❌ [{}] {}", check_name, diag.message);
                    total_issues += 1;
                }
            }
        }
        println!();
    }

    println!("=== Summary ===");
    println!("Total objects checked: {}", ctx.objects().len());
    println!("Total checks run: {}", checks.len());
    println!("Total issues found: {}", total_issues);

    if total_issues > 0 {
        println!("\n⚠️  {} policy violation(s) detected!", total_issues);
        std::process::exit(1);
    } else {
        println!("\n✅ All security checks passed!");
        println!("This deployment follows best practices:");
        println!("  - No privileged containers");
        println!("  - Read-only root filesystem");
        println!("  - Explicit version tags (no :latest)");
    }
}
