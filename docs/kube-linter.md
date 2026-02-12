# KubeLinter: Architecture and Design Analysis

## What Is KubeLinter?

KubeLinter is a static analysis tool for Kubernetes YAML files and Helm charts, built by StackRox (now Red Hat). It checks Kubernetes configurations against security and production-readiness best practices, returning actionable diagnostics with remediation guidance.

**Key capabilities:**
- Lint raw Kubernetes YAML files, Helm charts (directories and `.tgz` archives), and Kustomize directories
- Read from stdin for pipeline integration
- 63 built-in checks across security, reliability, and best-practice categories
- 55 reusable check templates (including a CEL expression template for arbitrary checks)
- Configurable via `.kube-linter.yaml` with include/exclude lists and custom check definitions
- Output in plain text (colored), JSON, and SARIF formats
- Per-object annotation-based check suppression (`ignore-check.kube-linter.io/<check-name>`)
- GitHub Actions / CI integration via SARIF output

## How It Works: End-to-End Flow

```
CLI args (paths)
    |
    v
1. Load Configuration
    |  - Read .kube-linter.yaml (or --config path)
    |  - Parse ChecksConfig: include/exclude/addAllBuiltIn/ignorePaths
    |
    v
2. Build Check Registry
    |  - Load built-in checks from embedded YAML (go:embed)
    |  - Load custom checks from config
    |  - For each check: resolve template -> validate params -> instantiate check function
    |  - Resolve enabled check set (defaults + include - exclude)
    |
    v
3. Create Lint Contexts
    |  - Walk filesystem paths
    |  - For each path, detect type:
    |      * Helm chart directory -> render with Helm engine -> parse rendered YAML
    |      * .tgz file -> load Helm archive -> render -> parse
    |      * Kustomize directory -> render with kustomize engine -> parse
    |      * .yaml/.yml file -> parse directly
    |      * stdin ("-") -> read and parse
    |  - Group objects by directory into LintContext instances
    |  - Each object is decoded into a typed k8s runtime.Object via the universal deserializer
    |  - Invalid objects stored separately for reporting
    |
    v
4. Run Checks
    |  - For each LintContext:
    |      For each Object:
    |          For each enabled check:
    |              - Match object GVK against check's Matcher
    |              - Check for ignore annotations
    |              - Execute check function -> collect Diagnostics
    |
    v
5. Format and Output
    - Render results via selected formatter (plain/json/sarif)
    - Exit with non-zero code if any diagnostics found
```

## Architecture

### Directory Structure

```
cmd/kube-linter/          # Main entry point (19 lines)
pkg/
  command/                # CLI command definitions (cobra)
    root/                 #   Root command: lint, checks, templates, version
    lint/                 #   Core lint command + SARIF formatter
    checks/               #   `checks list` subcommand
    templates/            #   `templates list` subcommand
    version/              #   Version subcommand
    common/               #   Shared formatter infrastructure
  config/                 # Configuration types and loading (viper)
  configresolver/         # Resolves enabled checks from config + defaults
  checkregistry/          # Registry mapping check names -> instantiated checks
  instantiatedcheck/      # Fuses check spec (YAML) with template (Go) at runtime
  templates/              # 55 check template implementations
    all/                  #   Side-effect import hub for all templates
    util/                 #   Shared utilities (per-container iteration, matchers)
    <name>/               #   Individual template packages
      template.go         #     Template registration + check logic
      internal/params/    #     Parameter types + validation
  builtinchecks/          # Loads 63 embedded YAML check definitions
    yamls/                #   YAML files (go:embed)
  check/                  # Core types: Template, Func, ParameterDesc
  lintcontext/            # YAML/Helm/Kustomize loading and object management
  run/                    # Core linting loop
  extract/                # Extractors for pod specs, selectors, HPA, etc.
  objectkinds/            # Object kind registry and GVK matchers
  diagnostic/             # Diagnostic message types
  ignore/                 # Annotation-based check suppression
  matcher/                # Regex string matching with negation support
  k8sutil/                # Object interface (runtime.Object + metav1.Object)
  pathutil/               # Path resolution utilities
  crds/                   # Custom resource type definitions (KEDA)
internal/
  defaultchecks/          # FrozenStringSet of 31 default-enabled check names
  stringutils/            # String utilities
  errorhelpers/           # Error list aggregation
  flagutil/               # Enum flag type for cobra
  version/                # Build version injection
  set/                    # Generic string set types
  consts/                 # Program name, URLs
  pointers/               # Pointer helpers
```

### Core Types

#### `check.Template`
The fundamental unit of reusable check logic. Each template:
- Has a unique `Key` (e.g., `"latest-tag"`, `"privileged"`, `"cel-expression"`)
- Declares which object kinds it supports (e.g., `DeploymentLike`, `Any`)
- Defines parameters with types, descriptions, and validation
- Provides `ParseAndValidateParams` and `Instantiate` functions
- Is registered at init time via `templates.Register()`

```go
type Template struct {
    HumanName            string
    Key                  string
    Description          string
    SupportedObjectKinds config.ObjectKindsDesc
    Parameters           []ParameterDesc
    ParseAndValidateParams func(params map[string]interface{}) (interface{}, error)
    Instantiate          func(parsedParams interface{}) (Func, error)
}
```

#### `check.Func`
The runtime check function signature:
```go
type Func func(lintCtx lintcontext.LintContext, object lintcontext.Object) []diagnostic.Diagnostic
```

Receives a lint context (all objects in the same directory/chart) and the specific object being checked. Returns zero or more diagnostics.

#### `config.Check`
The serializable check specification (YAML):
```go
type Check struct {
    Name        string
    Description string
    Remediation string
    Scope       *ObjectKindsDesc       // optional GVK override
    Template    string                 // references a template key
    Params      map[string]interface{} // template-specific parameters
}
```

#### `lintcontext.Object`
A parsed Kubernetes object with metadata:
```go
type Object struct {
    Metadata  ObjectMetadata   // FilePath + Raw YAML bytes
    K8sObject k8sutil.Object   // runtime.Object + metav1.Object
}
```

#### `objectkinds.Matcher`
GVK-level filtering for checks:
```go
type Matcher interface {
    Matches(gvk schema.GroupVersionKind) bool
}
```

Object kinds are registered at init time. `DeploymentLike` is a composite kind that matches Deployment, DaemonSet, StatefulSet, ReplicaSet, Pod, ReplicationController, Job, and CronJob. The `Any` kind matches all objects.

### Template System

Templates follow a consistent pattern:

1. **Parameter definition**: A `Params` struct in `internal/params/params.go`
2. **Registration**: An `init()` function in `template.go` that calls `templates.Register()`
3. **Instantiation**: Parameters are parsed via `mapstructure`, then the `Instantiate` function returns a `check.Func`

Most container-level checks use `util.PerContainerCheck()` which handles the boilerplate of extracting pod specs and iterating over containers:

```go
func PerContainerCheck(matchFunc func(container *v1.Container) []diagnostic.Diagnostic) check.Func
```

The extract package provides typed extraction from the generic `runtime.Object`:
- `extract.PodTemplateSpec()` / `extract.PodSpec()` - reflection-based extraction from any workload type
- `extract.Selector()` / `extract.Replicas()` - for matching and scaling checks
- `extract.HPAMinReplicas()` / `extract.HPAScaleTargetRefName()` - multi-version HPA handling

### Built-in Checks

63 checks defined as YAML files in `pkg/builtinchecks/yamls/`, embedded at compile time via `//go:embed`. Each YAML file references a template key and optionally provides parameters:

```yaml
name: "latest-tag"
description: "Indicates when a deployment-like object is running a container with an invalid container image"
remediation: "Use a container image with a specific tag other than latest."
scope:
  objectKinds:
    - DeploymentLike
template: "latest-tag"
params:
  BlockList: [".*:(latest)$", "^[^:]*$", "(.*/[^:]+)$"]
```

31 checks are enabled by default (defined in `internal/defaultchecks/`).

### Check Categories

| Category | Example Checks |
|---|---|
| **Container Security** | privileged-container, run-as-non-root, no-read-only-root-fs, privilege-escalation-container, drop-net-raw-capability, unsafe-proc-mount |
| **Resource Management** | unset-cpu-requirements, unset-memory-requirements, minimum-replicas |
| **Networking** | host-network, host-ipc, host-pid, ssh-port, privileged-ports, invalid-target-ports |
| **Probes** | no-liveness-probe, no-readiness-probe, liveness-port, readiness-port, startup-port |
| **RBAC** | cluster-admin-role-binding, access-to-secrets, wildcard-in-rules |
| **Dangling Resources** | dangling-service, dangling-hpa, dangling-ingress, dangling-networkpolicy |
| **Image Policy** | latest-tag, image-pull-policy |
| **Configuration** | env-var-secret, duplicate-env-var, deprecated-service-account-field |
| **Disruption** | pdb-max-unavailable, pdb-min-available, pdb-unhealthy-pod-eviction-policy |
| **Extensible** | cel-expression (arbitrary CEL checks), kubeconform (schema validation), sorted-keys |

### Output Formats

1. **Plain** (default): Colored terminal output with file path, object name, message, check name, and remediation
2. **JSON**: Structured JSON with full result data
3. **SARIF**: Static Analysis Results Interchange Format for GitHub Code Scanning integration

### Configuration System

Config files (`.kube-linter.yaml` / `.kube-linter.yml`) support:
- `checks.addAllBuiltIn`: Enable all built-in checks
- `checks.doNotAutoAddDefaults`: Disable default checks
- `checks.include` / `checks.exclude`: Fine-grained check selection
- `checks.ignorePaths`: Glob patterns for files to skip
- `customChecks`: Define new checks using existing templates with custom parameters

CLI flags can override config file settings via viper binding.

## Performance Characteristics

### Parsing Performance

KubeLinter's performance is dominated by YAML parsing and Kubernetes object deserialization:

1. **YAML Reading**: Uses `k8s.io/apimachinery/pkg/util/yaml.YAMLReader` for multi-document splitting, then `k8s.io/apimachinery/pkg/runtime/serializer` for typed deserialization
2. **Helm Rendering**: Uses the Helm Go library (`helm.sh/helm/v3`) to render templates before parsing
3. **Kustomize Rendering**: Uses `k8s-manifests-lib` for kustomize rendering

### Why It's Fast (and Where It's Not)

**What makes it reasonably fast:**
- Single-pass architecture: parse objects once, run all checks
- Typed deserialization via compiled Go codecs (the k8s universal deserializer)
- No network I/O - purely offline static analysis
- Built-in checks loaded from embedded YAML (no filesystem I/O at startup)
- Checks are simple function calls with no allocation-heavy abstractions
- `init()` registration means no dynamic template discovery

**Where performance is left on the table:**
- **Sequential processing**: Objects and checks are iterated sequentially in nested loops (no parallelism in `run.Run()`)
- **No parallel file loading**: `CreateContexts()` walks and loads files sequentially
- **Helm/Kustomize rendering**: These are inherently expensive operations
- **Reflection-based extraction**: `extract.PodTemplateSpec()` and related functions use Go reflection to handle multiple object types
- **Per-object JSON marshaling for CEL**: The CEL template converts every object to `map[string]any` via JSON round-trip
- **No caching**: Regex compilation in matchers happens per-check instantiation (though this is a one-time startup cost)
- **Universal deserializer overhead**: Every YAML document goes through the full k8s deserialization pipeline, even for simple checks that only need metadata

### Scaling Characteristics

- **Linear in objects x checks**: The core loop is O(objects * checks), with constant-time GVK matching to skip irrelevant checks
- **Memory**: All objects are held in memory simultaneously (bounded by the 10MB per-file limit)
- **Startup**: ~31 default checks instantiated, each requiring template lookup, param validation, and matcher construction

## Dependencies

### Core Dependencies
| Dependency | Purpose |
|---|---|
| `github.com/spf13/cobra` | CLI framework |
| `github.com/spf13/viper` | Configuration management |
| `k8s.io/apimachinery` | Kubernetes type system, YAML parsing, GVK matching |
| `k8s.io/api` | Kubernetes API types (Pod, Deployment, etc.) |
| `k8s.io/client-go` | Kubernetes scheme registration |
| `helm.sh/helm/v3` | Helm chart loading and rendering |
| `github.com/lburgazzoli/k8s-manifests-lib` | Kustomize rendering |
| `github.com/goccy/go-yaml` | YAML parsing (used in some paths) |
| `sigs.k8s.io/yaml` | Kubernetes-standard YAML marshaling |
| `github.com/google/cel-go` | CEL expression evaluation |
| `github.com/owenrumney/go-sarif/v2` | SARIF output format |
| `github.com/fatih/color` | Terminal color output |
| `github.com/bmatcuk/doublestar/v4` | Glob pattern matching |
| `github.com/mitchellh/mapstructure` | Parameter struct decoding |
| `github.com/openshift/api` | OpenShift CRD types (DeploymentConfig, SCC) |
| `github.com/prometheus-operator/prometheus-operator` | ServiceMonitor types |
| `github.com/yannh/kubeconform` | Schema validation |

The Go module has **a very large dependency tree** due to the Kubernetes client libraries and Helm. The `go.sum` file is ~50K lines.

## Code Statistics

- **~370 Go source files** total
- **55 check templates** (~4,500 lines of template code)
- **63 built-in check YAML definitions**
- **31 checks enabled by default**
- Core linting engine (`pkg/run/run.go`): **85 lines** - remarkably simple
- Main entry point: **19 lines**

## Design Principles

1. **Template + Configuration separation**: Check logic (Go templates) is separate from check configuration (YAML). Multiple checks can use the same template with different parameters.
2. **Init-time registration**: All templates and object kinds register themselves during `init()`, using side-effect imports via `pkg/templates/all/all.go`.
3. **Minimal runtime overhead**: No dynamic plugin loading, no reflection-heavy frameworks. Checks are plain function calls.
4. **Graceful degradation**: Invalid objects are collected separately and reported as warnings, not hard errors.
5. **Annotation-based suppression**: Objects can opt out of specific checks or all checks via annotations.
6. **Multi-format output**: Same results rendered as plain text, JSON, or SARIF.
