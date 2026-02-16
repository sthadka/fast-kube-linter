use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use fast_kube_linter::builtinchecks;
use fast_kube_linter::context::loader::create_contexts;
use fast_kube_linter::context::yaml_parser::parse_yaml;
use fast_kube_linter::context::LintContext;
use fast_kube_linter::registry::CheckRegistry;
use fast_kube_linter::run;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// Create a sample deployment YAML with varying complexity
fn create_deployment_yaml(name: &str, containers: usize) -> String {
    let mut container_specs = String::new();
    for i in 0..containers {
        container_specs.push_str(&format!(
            r#"
      - name: container-{}
        image: nginx:1.19
        resources:
          requests:
            memory: "64Mi"
            cpu: "250m"
          limits:
            memory: "128Mi"
            cpu: "500m"
        securityContext:
          readOnlyRootFilesystem: true
          runAsNonRoot: true
        livenessProbe:
          httpGet:
            path: /healthz
            port: 8080
        readinessProbe:
          httpGet:
            path: /ready
            port: 8080
"#,
            i
        ));
    }

    format!(
        r#"apiVersion: apps/v1
kind: Deployment
metadata:
  name: {name}
  namespace: default
spec:
  replicas: 3
  selector:
    matchLabels:
      app: {name}
  template:
    metadata:
      labels:
        app: {name}
    spec:
      serviceAccountName: {name}-sa
      priorityClassName: high-priority
      nodeSelector:
        environment: production
      containers:{container_specs}
"#,
        name = name,
        container_specs = container_specs
    )
}

/// Create a benchmark corpus of varying sizes
fn create_benchmark_corpus(dir: &TempDir, file_count: usize, containers_per_deployment: usize) {
    for i in 0..file_count {
        let yaml = create_deployment_yaml(&format!("deployment-{}", i), containers_per_deployment);
        fs::write(
            dir.path().join(format!("deployment-{}.yaml", i)),
            yaml,
        )
        .unwrap();
    }
}

/// Benchmark YAML parsing
fn bench_yaml_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("yaml_parsing");

    for containers in [1, 3, 5].iter() {
        let yaml = create_deployment_yaml("test-deployment", *containers);
        let yaml_size = yaml.len();

        group.throughput(Throughput::Bytes(yaml_size as u64));
        group.bench_with_input(
            BenchmarkId::new("parse_yaml", containers),
            containers,
            |b, _| {
                b.iter(|| {
                    let result = parse_yaml(black_box(&yaml));
                    assert!(result.is_ok());
                });
            },
        );
    }

    group.finish();
}

/// Benchmark check execution on a single object
fn bench_check_execution(c: &mut Criterion) {
    let mut group = c.benchmark_group("check_execution");

    // Create a single deployment
    let yaml = create_deployment_yaml("test-deployment", 3);
    let result = create_contexts(&["-".to_string()], None).unwrap();

    // We need to pass stdin content somehow - let's create a temp file instead
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test.yaml");
    fs::write(&file_path, yaml).unwrap();

    let load_result = create_contexts(&[file_path.display().to_string()], None).unwrap();
    let contexts: Vec<&dyn LintContext> = load_result.contexts.iter().map(|c| c as &dyn LintContext).collect();

    // Setup registry with all checks
    let mut registry = CheckRegistry::new();
    let checks = builtinchecks::get_builtin_checks().unwrap();
    registry.register_all(checks).unwrap();

    group.bench_function("all_checks_single_object", |b| {
        b.iter(|| {
            let result = run::run(black_box(&contexts), black_box(&registry), None);
            black_box(result);
        });
    });

    group.finish();
}

/// Benchmark full lint pipeline with varying corpus sizes
fn bench_full_pipeline(c: &mut Criterion) {
    let mut group = c.benchmark_group("full_lint_pipeline");
    group.sample_size(10); // Reduce sample size for larger benchmarks

    for file_count in [10, 50, 100].iter() {
        let temp_dir = TempDir::new().unwrap();
        create_benchmark_corpus(&temp_dir, *file_count, 2);

        group.throughput(Throughput::Elements(*file_count as u64));
        group.bench_with_input(
            BenchmarkId::new("files", file_count),
            file_count,
            |b, _| {
                b.iter(|| {
                    // Load files
                    let load_result =
                        create_contexts(&[temp_dir.path().display().to_string()], None).unwrap();
                    let contexts: Vec<&dyn LintContext> = load_result
                        .contexts
                        .iter()
                        .map(|c| c as &dyn LintContext)
                        .collect();

                    // Setup registry
                    let mut registry = CheckRegistry::new();
                    let checks = builtinchecks::get_builtin_checks().unwrap();
                    registry.register_all(checks).unwrap();

                    // Run lint
                    let result = run::run(black_box(&contexts), black_box(&registry), None);
                    black_box(result);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark file loading
fn bench_file_loading(c: &mut Criterion) {
    let mut group = c.benchmark_group("file_loading");

    for file_count in [10, 50, 100].iter() {
        let temp_dir = TempDir::new().unwrap();
        create_benchmark_corpus(&temp_dir, *file_count, 2);

        group.throughput(Throughput::Elements(*file_count as u64));
        group.bench_with_input(
            BenchmarkId::new("load_files", file_count),
            file_count,
            |b, _| {
                b.iter(|| {
                    let load_result = create_contexts(
                        black_box(&[temp_dir.path().display().to_string()]),
                        None,
                    )
                    .unwrap();
                    black_box(load_result);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark check registry initialization
fn bench_registry_init(c: &mut Criterion) {
    c.bench_function("registry_initialization", |b| {
        b.iter(|| {
            let mut registry = CheckRegistry::new();
            let checks = builtinchecks::get_builtin_checks().unwrap();
            registry.register_all(black_box(checks)).unwrap();
            black_box(registry);
        });
    });
}

criterion_group!(
    benches,
    bench_yaml_parsing,
    bench_check_execution,
    bench_full_pipeline,
    bench_file_loading,
    bench_registry_init
);
criterion_main!(benches);
