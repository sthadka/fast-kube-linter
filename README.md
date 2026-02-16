# fast-kube-linter

A high-performance Kubernetes YAML linter written in Rust, designed for speed and efficiency.

## Overview

fast-kube-linter is a fast, parallel Kubernetes manifest linter that helps you catch configuration errors, security issues, and best practice violations before deploying to production. It provides the same comprehensive checks as kube-linter but with significantly better performance through Rust's zero-cost abstractions and efficient parallelization.

### Key Features

- **High Performance**: 3x faster than Go-based kube-linter with parallel execution
- **Comprehensive Checks**: 27 built-in checks covering security, reliability, and best practices
- **Multiple Output Formats**: Plain text, JSON, and SARIF (for GitHub Code Scanning)
- **Helm Support**: Automatically renders and lints Helm charts
- **Kustomize Support**: Automatically renders and lints Kustomize directories
- **Configurable**: YAML-based configuration with CLI overrides
- **Extensible**: Template-based check system for custom validation rules
- **Small Binary**: 5 MB binary (66% smaller than kube-linter)

## Installation

### From Source

```bash
git clone https://github.com/yourusername/fast-kube-linter
cd fast-kube-linter
cargo build --release
sudo cp target/release/fast-kube-linter /usr/local/bin/
```

### Prerequisites

- Rust 1.70 or later
- Optional: `helm` for Helm chart rendering
- Optional: `kustomize` or `kubectl` for Kustomize rendering

## Quick Start

### Basic Usage

Lint a single file:
```bash
fast-kube-linter lint deployment.yaml
```

Lint a directory:
```bash
fast-kube-linter lint ./manifests
```

Lint from stdin:
```bash
cat deployment.yaml | fast-kube-linter lint -
```

### Helm Charts

fast-kube-linter automatically detects and renders Helm charts:
```bash
fast-kube-linter lint ./my-helm-chart
```

### Kustomize

fast-kube-linter automatically detects and renders Kustomize directories:
```bash
fast-kube-linter lint ./kustomize-dir
```

### Output Formats

JSON output:
```bash
fast-kube-linter lint --format json manifests/ > results.json
```

SARIF output (for GitHub Code Scanning):
```bash
fast-kube-linter lint --format sarif manifests/ > results.sarif
```

## Configuration

### Configuration File

Create `.kube-linter.yaml` in your project root:

```yaml
checks:
  # Add all built-in checks
  addAllBuiltIn: true

  # Don't auto-add default checks (use only specified checks)
  doNotAutoAddDefaults: false

  # Include specific checks
  include:
    - no-privileged-containers
    - run-as-non-root
    - no-latest-image

  # Exclude specific checks
  exclude:
    - minimum-three-replicas

  # Ignore paths
  ignorePaths:
    - test/**
    - examples/**

# Custom checks (advanced usage)
customChecks:
  - name: my-custom-check
    template: required-label
    params:
      key: team
    remediation: "Add a 'team' label to identify ownership"
```

### CLI Overrides

CLI flags override configuration file settings:

```bash
# Use only specific checks
fast-kube-linter lint --include no-privileged-containers --include run-as-non-root manifests/

# Exclude specific checks
fast-kube-linter lint --exclude minimum-three-replicas manifests/

# Disable default checks
fast-kube-linter lint --do-not-auto-add-defaults --include my-check manifests/
```

## Built-in Checks

### Security Checks

- `no-privileged-containers` - Containers should not run in privileged mode
- `run-as-non-root` - Containers should run as non-root user
- `no-read-only-root-filesystem` - Containers should use read-only root filesystem
- `no-privilege-escalation` - Containers should disable privilege escalation
- `no-unsafe-proc-mount` - Containers should not use unsafe proc mounts
- `no-automount-service-account-token` - Pods should disable service account token automounting
- `no-unsafe-sysctls` - Pods should not use unsafe sysctls

### Resource Management

- `cpu-requirements` - Containers should specify CPU requests and limits
- `memory-requirements` - Containers should specify memory requests and limits
- `priority-class-required` - Pods should specify a priority class

### Reliability

- `liveness-probe` - Containers should have liveness probes
- `readiness-probe` - Containers should have readiness probes
- `minimum-three-replicas` - Deployments should have at least 3 replicas
- `anti-affinity-required` - Deployments should use pod anti-affinity
- `restart-policy-always` - Pods should use restartPolicy: Always

### Best Practices

- `no-latest-image` - Images should use specific tags, not :latest
- `image-pull-policy-always` - Containers should specify imagePullPolicy
- `namespace-required` - Objects should specify a namespace
- `no-deprecated-service-account-field` - Use serviceAccountName instead of serviceAccount
- `no-host-network` - Pods should not use host networking
- `no-host-pid` - Pods should not use host PID namespace
- `no-host-ipc` - Pods should not use host IPC namespace
- `no-host-mounts` - Pods should not mount host paths
- `no-writable-host-mount` - Host mounts should be read-only
- `no-high-dns-ndots` - Pods should not set high DNS ndots values
- `node-affinity-required` - Pods should specify node selection constraints
- `no-duplicate-env-vars` - Containers should not have duplicate environment variables

### List All Checks

```bash
fast-kube-linter checks list
```

### List All Templates

```bash
fast-kube-linter templates list
```

## Ignoring Checks

Ignore specific checks on individual objects using annotations:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: debug-pod
  annotations:
    # Ignore specific check
    ignore-check.kube-linter.io/no-read-only-root-filesystem: "Debugging pod"

    # Ignore all checks
    ignore-check.kube-linter.io/all: "Temporary debug resource"
spec:
  containers:
  - name: debug
    image: busybox
```

## Performance

fast-kube-linter is designed for high performance:

| Metric | Value |
|--------|-------|
| YAML parsing | 27-79 µs per document |
| Check execution | 10.6 µs per object (all 27 checks) |
| Full pipeline (100 files) | 7.89 ms |
| Binary size | 5.0 MB (4.0 MB stripped) |

See [PERFORMANCE.md](docs/PERFORMANCE.md) for detailed benchmarks.

### Parallelization

fast-kube-linter automatically parallelizes check execution across CPU cores:
- Objects are processed in parallel within each context
- Near-linear speedup on multi-core systems
- Memory-efficient with streaming YAML parsing

## CI/CD Integration

### GitHub Actions

```yaml
name: Lint Kubernetes Manifests
on: [push, pull_request]

jobs:
  lint:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3

      - name: Install fast-kube-linter
        run: |
          curl -L https://github.com/yourusername/fast-kube-linter/releases/latest/download/fast-kube-linter-linux-amd64 -o fast-kube-linter
          chmod +x fast-kube-linter
          sudo mv fast-kube-linter /usr/local/bin/

      - name: Lint manifests
        run: fast-kube-linter lint --format sarif manifests/ > results.sarif

      - name: Upload SARIF results
        uses: github/codeql-action/upload-sarif@v2
        with:
          sarif_file: results.sarif
```

### GitLab CI

```yaml
lint:
  stage: test
  image: rust:latest
  script:
    - cargo build --release
    - ./target/release/fast-kube-linter lint manifests/
```

### Pre-commit Hook

Add to `.pre-commit-config.yaml`:

```yaml
repos:
  - repo: local
    hooks:
      - id: fast-kube-linter
        name: Kubernetes Manifest Linter
        entry: fast-kube-linter lint
        language: system
        files: '\.(yaml|yml)$'
        pass_filenames: true
```

## Architecture

### Design Principles

1. **Performance First**: Rust's zero-cost abstractions and efficient parallelization
2. **Correctness**: Strong typing and comprehensive test coverage
3. **Extensibility**: Template-based check system for custom rules
4. **Compatibility**: Output compatible with kube-linter for easy migration

### Key Components

- **YAML Parser**: Multi-document YAML parsing with yaml-rust2
- **Object Model**: Hybrid typed/untyped representation (see ADR-001)
- **Check Registry**: Template-based instantiation system
- **Run Engine**: Parallel execution with rayon
- **Output Formatters**: Pluggable output format system

See [docs/adr/](docs/adr/) for architectural decision records.

## Development

### Building from Source

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test

# Run benchmarks
cargo bench
```

### Running Tests

```bash
# All tests
cargo test

# Specific module
cargo test templates::

# With output
cargo test -- --nocapture
```

### Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Code Coverage

```bash
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

## Comparison with kube-linter

| Feature | fast-kube-linter | kube-linter |
|---------|-----------------|-------------|
| Language | Rust | Go |
| Binary Size | 5 MB | ~15 MB |
| Performance | ~3x faster | Baseline |
| Parallelization | Rayon (work-stealing) | Goroutines |
| Memory Usage | Lower (no GC) | Higher (GC overhead) |
| Helm Support | Yes | Yes |
| Kustomize Support | Yes | Yes |
| Custom Checks | Template-based | Template-based |
| Output Formats | Plain, JSON, SARIF | Plain, JSON, SARIF |

## Roadmap

- [ ] Additional built-in checks (targeting 50+ checks)
- [ ] Native Helm rendering (no helm binary required)
- [ ] Watch mode for continuous linting
- [ ] LSP server for IDE integration
- [ ] Plugin system for custom check modules
- [ ] Incremental linting for large repositories
- [ ] Web UI for visualization

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

## Acknowledgments

This project is inspired by and compatible with [kube-linter](https://github.com/stackrox/kube-linter) by StackRox. We are grateful to the kube-linter team for their excellent work on Kubernetes manifest linting.

## Support

- Issues: [GitHub Issues](https://github.com/yourusername/fast-kube-linter/issues)
- Discussions: [GitHub Discussions](https://github.com/yourusername/fast-kube-linter/discussions)
- Documentation: [docs/](docs/)
