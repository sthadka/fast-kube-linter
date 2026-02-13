# Rust Port Implementation Plan: fast-kube-linter

## Goals

Port KubeLinter from Go to Rust with the following objectives:
1. **Feature parity** with the Go version for all core functionality
2. **Significantly faster** through parallelism, zero-copy parsing, and Rust's performance characteristics
3. **Smaller binary** and lower memory footprint (no Go runtime, no massive k8s client dependency tree)
4. **Maintainable** architecture that makes adding new checks straightforward

## Non-Goals (Defer to Later)

- Helm chart rendering (complex dependency; handle in a later phase)
- Kustomize rendering (similar complexity)
- CEL expression evaluation (requires a CEL runtime for Rust)
- OpenShift CRD types (DeploymentConfig, SCC)
- KEDA ScaledObject types
- Prometheus ServiceMonitor types
- kubeconform schema validation template

## Architecture Overview

```
fast-kube-linter/
  Cargo.toml
  src/
    main.rs                    # CLI entry point
    lib.rs                     # Library root (for use as a library crate)
    cli/
      mod.rs                   # CLI module
      lint.rs                  # lint subcommand
      checks.rs                # checks list subcommand
      templates.rs             # templates list subcommand
      version.rs               # version subcommand
      output/
        mod.rs                 # Output formatter trait + registry
        plain.rs               # Colored plain text output
        json.rs                # JSON output
        sarif.rs               # SARIF output
    config/
      mod.rs                   # Config types + loading
      check.rs                 # Check type definition
      resolver.rs              # Enabled check resolution
    registry/
      mod.rs                   # CheckRegistry trait + implementation
      template_registry.rs     # Global template registry
    check/
      mod.rs                   # Core check types: Template, CheckFn, ParameterDesc
    context/
      mod.rs                   # LintContext, Object, InvalidObject types
      loader.rs                # File discovery and loading
      yaml_parser.rs           # YAML document splitting and k8s object parsing
      helm.rs                  # (Phase 2) Helm chart rendering
      kustomize.rs             # (Phase 2) Kustomize rendering
    extract/
      mod.rs                   # Typed extraction via hybrid TypedSpec matching
      pod_spec.rs              # PodSpec / PodTemplateSpec from DeploymentLike/JobLike
      containers.rs            # Container iteration helpers
      selector.rs              # Label selector from DeploymentLike/Service/NetworkPolicy
      replicas.rs              # Replica count from DeploymentLike
      hpa.rs                   # HPA fields from HpaSpec
      job.rs                   # JobSpec from JobLikeSpec
      statefulset.rs           # StatefulSet-specific fields
      update_strategy.rs       # Update strategy from DeploymentLikeSpec
      raw.rs                   # Fallback: arbitrary field access via serde_json pointer
    object_kinds/
      mod.rs                   # ObjectKind registry + Matcher trait
      deployment_like.rs       # DeploymentLike composite kind
      job_like.rs              # Job + CronJob
      specific.rs              # Individual kind matchers
    templates/
      mod.rs                   # Template registration macro + registry
      util.rs                  # Shared utilities (per_container_check, matchers)
      latest_tag.rs
      privileged.rs
      read_only_root_fs.rs
      run_as_non_root.rs
      privilege_escalation.rs
      container_capabilities.rs
      cpu_requirements.rs
      memory_requirements.rs
      liveness_probe.rs
      readiness_probe.rs
      liveness_port.rs
      readiness_port.rs
      startup_port.rs
      host_ipc.rs
      host_network.rs
      host_pid.rs
      host_mounts.rs
      ports.rs
      privileged_ports.rs
      replicas.rs
      anti_affinity.rs
      node_affinity.rs
      required_label.rs
      required_annotation.rs
      forbidden_annotation.rs
      env_var.rs
      env_var_value_from.rs
      duplicate_env_var.rs
      read_secret.rs
      deprecated_service_account.rs
      service_account.rs
      dangling_service.rs
      dangling_hpa.rs
      dangling_ingress.rs
      dangling_network_policy.rs
      dangling_network_policy_peer.rs
      dangling_service_monitor.rs
      mismatching_selector.rs
      namespace.rs
      non_existent_service_account.rs
      non_isolated_pod.rs
      cluster_admin_role_binding.rs
      access_to_resources.rs
      wildcard_in_rules.rs
      service_type.rs
      target_port.rs
      restart_policy.rs
      update_config.rs
      image_pull_policy.rs
      pdb_max_unavailable.rs
      pdb_min_available.rs
      pdb_unhealthy_pod_eviction_policy.rs
      hpa_replicas.rs
      unsafe_proc_mount.rs
      sysctl.rs
      disallowed_gvk.rs
      dns_config_options.rs
      priority_class_name.rs
      sorted_keys.rs
      volume_claim_templates.rs
      writable_host_mount.rs
      job_ttl_seconds.rs
    diagnostic/
      mod.rs                   # Diagnostic, WithContext types
    ignore/
      mod.rs                   # Annotation-based suppression
    matcher/
      mod.rs                   # Regex string matching with negation
    k8s_types/
      mod.rs                   # KubeObject, TypedSpec enum, GVK, ObjectMeta
      typed_specs.rs           # Check-oriented typed structs (DeploymentLikeSpec, etc.)
      containers.rs            # Container, SecurityContext, Probe, Resources, etc.
      workload.rs              # PodSpec, PodTemplateSpec, Volume, Affinity, etc.
      networking.rs            # ServiceSpec, IngressSpec, NetworkPolicySpec
      rbac.rs                  # RbacRoleSpec, RbacBindingSpec
      policy.rs                # PdbSpec, HpaSpec
      parsing.rs               # GVK dispatch: raw Value -> TypedSpec extraction
    builtinchecks/
      mod.rs                   # Embedded YAML check definitions
      yamls/                   # Copy of YAML files from Go version
        *.yaml
```

## Phase 1: Foundation (Core Types + CLI Skeleton)

### 1.1 Project Setup

**Crate dependencies (Cargo.toml):**

```toml
[package]
name = "fast-kube-linter"
version = "0.1.0"
edition = "2024"

[dependencies]
# CLI
clap = { version = "4", features = ["derive", "env"] }

# Serialization (core of the hybrid object representation — see ADR-001)
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_yaml = "0.9"

# YAML multi-document parsing
yaml-rust2 = "0.10"

# Regex
regex = "1"

# Error handling
anyhow = "1"
thiserror = "2"

# Output
colored = "3"

# Glob matching
globset = "0.4"

# Parallelism
rayon = "1"

# SARIF
serde_sarif = "0.6"

# Config file
figment = { version = "0.10", features = ["yaml"] }

# Path handling
walkdir = "2"

# Inventory-based registration
inventory = "0.3"
```

Note: `k8s-openapi` and `kube` are intentionally omitted. Per [ADR-001](adr/001-hybrid-object-representation.md), we define our own lightweight check-oriented types instead of pulling in the full k8s type system. This avoids 30-60s compile time penalty and 2-5 MB binary size increase.

### 1.2 Core Types

Implement the fundamental types that everything else builds on. See [ADR-001](adr/001-hybrid-object-representation.md) for the full rationale behind the hybrid object representation.

**`k8s_types/mod.rs`** - Hybrid object representation (unstructured backing + check-oriented typed specs):

```rust
/// GroupVersionKind identifies a Kubernetes resource type.
pub struct GroupVersionKind {
    pub group: String,
    pub version: String,
    pub kind: String,
}

/// Common metadata extracted from every object during parsing.
pub struct ObjectMeta {
    pub name: String,
    pub namespace: Option<String>,
    pub labels: HashMap<String, String>,
    pub annotations: HashMap<String, String>,
}

/// Primary object representation. Combines always-available metadata and
/// unstructured data with optionally-extracted typed specs.
pub struct KubeObject {
    pub gvk: GroupVersionKind,
    pub metadata: ObjectMeta,
    /// Full unstructured data — fallback for checks needing arbitrary field access.
    pub raw: serde_json::Value,
    /// Typed spec data for known object categories. None for CRDs/unknown types.
    pub typed: Option<TypedSpec>,
}

/// Check-oriented typed specs, grouped by what checks actually need.
/// ~8 variants covering ~20 k8s resource types.
pub enum TypedSpec {
    DeploymentLike(DeploymentLikeSpec),  // Deployment, DaemonSet, StatefulSet, ReplicaSet, Pod, RC
    JobLike(JobLikeSpec),               // Job, CronJob
    Service(ServiceSpec),
    Hpa(HpaSpec),                       // all autoscaling versions
    Pdb(PdbSpec),
    RbacRole(RbacRoleSpec),             // Role, ClusterRole
    RbacBinding(RbacBindingSpec),       // RoleBinding, ClusterRoleBinding
    Ingress(IngressSpec),
    NetworkPolicy(NetworkPolicySpec),
}
```

Each `TypedSpec` variant contains lightweight structs with only the fields checks access (see ADR-001 for full struct definitions). These are our own types — not `k8s-openapi` — keeping compile times fast and the binary small.

**`diagnostic/mod.rs`**:
```rust
pub struct Diagnostic {
    pub message: String,
}

pub struct DiagnosticWithContext {
    pub diagnostic: Diagnostic,
    pub check: String,
    pub remediation: String,
    pub object: Object,
}
```

**`context/mod.rs`**:
```rust
pub struct ObjectMetadata {
    pub file_path: String,
    pub raw: Vec<u8>,
}

pub struct Object {
    pub metadata: ObjectMetadata,
    pub k8s_object: KubeObject,
}

pub struct InvalidObject {
    pub metadata: ObjectMetadata,
    pub load_err: String,
}

pub trait LintContext {
    fn objects(&self) -> &[Object];
    fn invalid_objects(&self) -> &[InvalidObject];
}
```

**`check/mod.rs`**:
```rust
pub type CheckFn = Box<dyn Fn(&dyn LintContext, &Object) -> Vec<Diagnostic> + Send + Sync>;

pub struct ParameterDesc {
    pub name: String,
    pub param_type: ParamType,
    pub description: String,
    pub required: bool,
    pub examples: Vec<String>,
    // ...
}

pub struct Template {
    pub human_name: String,
    pub key: String,
    pub description: String,
    pub supported_object_kinds: Vec<String>,
    pub parameters: Vec<ParameterDesc>,
    pub parse_and_validate: fn(serde_json::Value) -> Result<Box<dyn Any>>,
    pub instantiate: fn(Box<dyn Any>) -> Result<CheckFn>,
}
```

**`config/check.rs`**:
```rust
#[derive(Deserialize, Serialize)]
pub struct Check {
    pub name: String,
    pub description: String,
    pub remediation: String,
    pub scope: Option<ObjectKindsDesc>,
    pub template: String,
    pub params: Option<serde_json::Value>,
}

#[derive(Deserialize, Serialize)]
pub struct ObjectKindsDesc {
    #[serde(rename = "objectKinds")]
    pub object_kinds: Vec<String>,
}
```

### 1.3 Object Kind Registry

**`object_kinds/mod.rs`**:
```rust
pub trait Matcher: Send + Sync {
    fn matches(&self, gvk: &GroupVersionKind) -> bool;
}

// Use inventory crate for static registration
inventory::collect!(ObjectKindRegistration);

pub struct ObjectKindRegistration {
    pub name: &'static str,
    pub matcher: fn() -> Box<dyn Matcher>,
}
```

Implement matchers for:
- `Any` - matches everything
- `DeploymentLike` - Deployment, DaemonSet, StatefulSet, ReplicaSet, Pod, ReplicationController, Job, CronJob
- `JobLike` - Job, CronJob
- Individual kinds: Deployment, Service, Ingress, NetworkPolicy, HPA, PDB, Role, ClusterRole, RoleBinding, ClusterRoleBinding, ServiceAccount, PVC, etc.

### 1.4 CLI Skeleton

Use clap derive to define the command structure:

```rust
#[derive(Parser)]
#[command(name = "fast-kube-linter")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    #[arg(long, default_value = "true")]
    with_color: bool,
}

#[derive(Subcommand)]
enum Commands {
    Lint(LintArgs),
    Checks(ChecksArgs),
    Templates(TemplatesArgs),
    Version,
}

#[derive(Args)]
struct LintArgs {
    paths: Vec<PathBuf>,
    #[arg(long)]
    config: Option<PathBuf>,
    #[arg(long, value_enum, default_value = "plain")]
    format: OutputFormat,
    #[arg(long)]
    fail_if_no_objects_found: bool,
    #[arg(short, long)]
    verbose: bool,
    // Config flag overrides
    #[arg(long)]
    include: Vec<String>,
    #[arg(long)]
    exclude: Vec<String>,
    #[arg(long)]
    add_all_built_in: bool,
    #[arg(long)]
    do_not_auto_add_defaults: bool,
    #[arg(long)]
    ignore_paths: Vec<String>,
}
```

## Phase 2: YAML Parsing and Object Loading

### 2.1 YAML Multi-Document Parser

**`context/yaml_parser.rs`**:
- Split multi-document YAML (separated by `---`) into individual documents
- Parse each document into `serde_json::Value` (via serde_yaml)
- Extract `apiVersion` + `kind` to construct `GroupVersionKind`
- Extract `metadata` into `ObjectMeta` (name, namespace, labels, annotations)
- Match on GVK to eagerly extract `TypedSpec` from the `Value` (see ADR-001):
  - `(apps/*, Deployment|DaemonSet|StatefulSet|ReplicaSet)` -> `DeploymentLikeSpec`
  - `(v1, Pod)` -> `DeploymentLikeSpec` (pod spec promoted to template)
  - `(batch/*, Job|CronJob)` -> `JobLikeSpec`
  - `(v1, Service)` -> `ServiceSpec`
  - `(autoscaling/*, HorizontalPodAutoscaler)` -> `HpaSpec`
  - `(policy/*, PodDisruptionBudget)` -> `PdbSpec`
  - `(rbac.authorization.k8s.io, Role|ClusterRole)` -> `RbacRoleSpec`
  - `(rbac.authorization.k8s.io, RoleBinding|ClusterRoleBinding)` -> `RbacBindingSpec`
  - `(networking.k8s.io, Ingress)` -> `IngressSpec`
  - `(networking.k8s.io, NetworkPolicy)` -> `NetworkPolicySpec`
  - Anything else -> `typed = None` (checks use `raw` fallback)
- Handle Kubernetes `List` objects by splitting into individual items
- Handle empty documents gracefully
- Enforce max file size (10MB default)
- Keep the full `serde_json::Value` as `raw` on every object for fallback access

### 2.2 File Discovery and Loading

**`context/loader.rs`**:
- `create_contexts(ignore_paths, paths) -> Vec<LintContextImpl>`
- Walk directories recursively
- Detect file types by extension (`.yaml`, `.yml`)
- Detect Helm chart directories (`Chart.yaml` present)
- Detect Kustomize directories (`kustomization.yaml` present)
- Group objects by directory
- Support reading from stdin (`-`)
- Apply ignore path patterns using `globset`

**Phase 1**: Only handle raw YAML files and stdin. Helm and Kustomize detection returns "not supported yet" warnings.

### 2.3 Parallel Loading

Unlike Go version which loads files sequentially, use `rayon` for parallel loading:
```rust
let contexts: Vec<LintContextImpl> = paths
    .par_iter()
    .map(|path| load_context(path, &ignore_paths))
    .collect();
```

## Phase 3: Template and Check System

### 3.1 Template Registry

**`templates/mod.rs`**:

Use the `inventory` crate for compile-time template registration (Rust equivalent of Go's init-time registration):

```rust
inventory::collect!(TemplateRegistration);

pub struct TemplateRegistration {
    pub template: fn() -> Template,
}

macro_rules! register_template {
    ($template_fn:expr) => {
        inventory::submit! {
            TemplateRegistration { template: $template_fn }
        }
    };
}
```

### 3.2 Check Registry

**`registry/mod.rs`**:
```rust
pub struct CheckRegistry {
    checks: HashMap<String, InstantiatedCheck>,
}

pub struct InstantiatedCheck {
    pub func: CheckFn,
    pub matcher: Box<dyn Matcher>,
    pub spec: Check,
}

impl CheckRegistry {
    pub fn register(&mut self, check: &Check) -> Result<()>;
    pub fn load(&self, name: &str) -> Option<&InstantiatedCheck>;
}
```

### 3.3 Built-in Checks

**`builtinchecks/mod.rs`**:

Embed YAML files at compile time using `include_str!`:
```rust
const YAML_FILES: &[(&str, &str)] = &[
    ("latest-tag", include_str!("yamls/latest-tag.yaml")),
    ("privileged", include_str!("yamls/privileged.yaml")),
    // ... all 63 checks
];
```

### 3.4 Config Resolution

**`config/resolver.rs`**:
- Load default checks (hardcoded list of 31 names)
- Apply `addAllBuiltIn`, `doNotAutoAddDefaults`
- Apply `include` / `exclude` lists
- Load and register custom checks
- Validate all enabled checks exist in registry

## Phase 4: Extract Module

### 4.1 Typed Extraction via Hybrid Specs

The Go version uses reflection heavily for extracting typed data from `runtime.Object` (e.g., `reflect.ValueOf(obj).FieldByName("Spec").FieldByName("Template")`). In our hybrid approach, most extraction is already done — the `TypedSpec` enum provides typed access with ~8 match arms instead of reflection or ~20 type-specific arms.

**`extract/mod.rs`**:
```rust
/// Access pod template spec from any workload type.
/// With the hybrid approach, this is a simple match on TypedSpec.
pub fn pod_template_spec(obj: &KubeObject) -> Option<&PodTemplateSpec> {
    match obj.typed.as_ref()? {
        TypedSpec::DeploymentLike(d) => Some(&d.pod_template),
        TypedSpec::JobLike(j) => Some(&j.pod_template),
        _ => None,
    }
}

pub fn pod_spec(obj: &KubeObject) -> Option<&PodSpec> {
    pod_template_spec(obj).map(|t| &t.spec)
}

pub fn containers(obj: &KubeObject) -> &[Container] {
    pod_spec(obj).map(|s| s.containers.as_slice()).unwrap_or(&[])
}

pub fn init_containers(obj: &KubeObject) -> &[Container] {
    pod_spec(obj).map(|s| s.init_containers.as_slice()).unwrap_or(&[])
}

pub fn selector(obj: &KubeObject) -> Option<&LabelSelector> {
    match obj.typed.as_ref()? {
        TypedSpec::DeploymentLike(d) => d.selector.as_ref(),
        TypedSpec::JobLike(j) => j.selector.as_ref(),
        TypedSpec::Service(s) => s.selector.as_ref(),
        TypedSpec::NetworkPolicy(np) => Some(&np.pod_selector),
        _ => None,
    }
}

pub fn replicas(obj: &KubeObject) -> Option<i32> {
    match obj.typed.as_ref()? {
        TypedSpec::DeploymentLike(d) => d.replicas,
        _ => None,
    }
}
```

For checks that need fields not covered by `TypedSpec`, fall back to `raw`:
```rust
/// Fallback: access arbitrary fields via JSON pointer on the raw Value.
pub fn raw_field<T: DeserializeOwned>(obj: &KubeObject, pointer: &str) -> Option<T> {
    obj.raw.pointer(pointer)
        .and_then(|v| serde_json::from_value(v.clone()).ok())
}
```

### 4.2 Check-Oriented Types

The typed structs live in `k8s_types/` and contain only fields that checks actually access. Example:

```rust
#[derive(Deserialize, Clone)]
pub struct Container {
    pub name: String,
    pub image: Option<String>,
    #[serde(rename = "imagePullPolicy")]
    pub image_pull_policy: Option<String>,
    #[serde(rename = "securityContext")]
    pub security_context: Option<SecurityContext>,
    pub resources: Option<Resources>,
    #[serde(default)]
    pub ports: Vec<ContainerPort>,
    #[serde(default)]
    pub env: Vec<EnvVar>,
    #[serde(default, rename = "volumeMounts")]
    pub volume_mounts: Vec<VolumeMount>,
    #[serde(rename = "livenessProbe")]
    pub liveness_probe: Option<Probe>,
    #[serde(rename = "readinessProbe")]
    pub readiness_probe: Option<Probe>,
    #[serde(rename = "startupProbe")]
    pub startup_probe: Option<Probe>,
}
```

These are not `k8s-openapi` types — they're our own lightweight serde structs. When a new check needs a field not yet in these structs, add it with `#[serde(default)]` and the existing YAML corpus continues to parse correctly.

### 4.3 Container Iteration Utility

**`templates/util.rs`**:
```rust
pub fn per_container_check<F>(check_fn: F) -> CheckFn
where
    F: Fn(&Container) -> Vec<Diagnostic> + Send + Sync + 'static,
{
    Box::new(move |_ctx, object| {
        let containers = extract::containers(&object.k8s_object);
        containers.iter().flat_map(|c| check_fn(c)).collect()
    })
}

pub fn per_non_init_container_check<F>(check_fn: F) -> CheckFn
where
    F: Fn(&Container) -> Vec<Diagnostic> + Send + Sync + 'static,
    // ...
```

## Phase 5: Template Implementations

Implement all 55 templates. Group by complexity:

### 5.1 Simple Container Checks (Low Complexity)

These check a single field on each container's security context or resource spec:

| Template | What it checks |
|---|---|
| `privileged` | `securityContext.privileged == true` |
| `read-only-root-fs` | `securityContext.readOnlyRootFilesystem != true` |
| `privilege-escalation` | `securityContext.allowPrivilegeEscalation` |
| `run-as-non-root` | `securityContext.runAsNonRoot` + pod-level fallback |
| `unsafe-proc-mount` | `securityContext.procMount != "Default"` |
| `liveness-probe` | missing `livenessProbe` |
| `readiness-probe` | missing `readinessProbe` |
| `cpu-requirements` | missing CPU requests/limits |
| `memory-requirements` | missing memory requests/limits |
| `image-pull-policy` | `imagePullPolicy` value check |

### 5.2 Regex/Pattern Checks (Medium Complexity)

| Template | What it checks |
|---|---|
| `latest-tag` | Container image against block/allow regex lists |
| `env-var` | Environment variable names/values against patterns |
| `env-var-value-from` | EnvVar sourced from specific sources |
| `read-secret` | Env vars reading from secrets |
| `duplicate-env-var` | Duplicate env var names in a container |
| `required-label` | Required label key/value patterns |
| `required-annotation` | Required annotation key/value patterns |
| `forbidden-annotation` | Forbidden annotation key/value patterns |
| `container-capabilities` | Linux capabilities add/drop lists |
| `disallowed-gvk` | Object GVK against disallowed list |

### 5.3 Pod-Level Checks (Medium Complexity)

| Template | What it checks |
|---|---|
| `host-ipc` | `spec.hostIPC == true` |
| `host-network` | `spec.hostNetwork == true` |
| `host-pid` | `spec.hostPID == true` |
| `host-mounts` | Sensitive volume mounts (e.g., docker.sock) |
| `writable-host-mount` | HostPath volumes without readOnly |
| `dns-config-options` | Missing DNS config options |
| `sysctl` | Unsafe sysctls |
| `service-account` | Default service account usage |
| `deprecated-service-account` | Deprecated `serviceAccount` field |
| `restart-policy` | Restart policy validation |
| `priority-class-name` | Missing or invalid priority class |
| `namespace` | Objects not in a namespace |
| `anti-affinity` | Missing anti-affinity rules |
| `node-affinity` | Missing node affinity rules |
| `replicas` | Replica count validation |

### 5.4 Cross-Object Checks (High Complexity)

These checks need to look at multiple objects within the same LintContext:

| Template | What it checks |
|---|---|
| `dangling-service` | Services with selectors matching no pods |
| `dangling-hpa` | HPAs targeting non-existent deployments |
| `dangling-ingress` | Ingresses referencing non-existent services |
| `dangling-networkpolicy` | NetworkPolicies matching no pods |
| `dangling-networkpolicypeer` | NetworkPolicy peers matching no pods |
| `dangling-servicemonitor` | ServiceMonitors matching no services |
| `mismatching-selector` | Selector not matching template labels |
| `non-existent-service-account` | Pods referencing non-existent SAs |
| `non-isolated-pod` | Pods not covered by any NetworkPolicy |

### 5.5 Other Complex Checks

| Template | What it checks |
|---|---|
| `target-port` | Service target port validation |
| `ports` | Port number validation (e.g., SSH port 22) |
| `privileged-ports` | Ports < 1024 |
| `liveness-port` / `readiness-port` / `startup-port` | Probe port matches container port |
| `update-config` | Rolling update strategy validation |
| `pdb-max-unavailable` / `pdb-min-available` | PDB configuration |
| `pdb-unhealthy-pod-eviction-policy` | PDB eviction policy |
| `hpa-replicas` | HPA min replicas validation |
| `cluster-admin-role-binding` | ClusterRoleBindings to cluster-admin |
| `access-to-resources` | RBAC rules granting access to specific resources |
| `wildcard-in-rules` | Wildcard usage in RBAC rules |
| `service-type` | Forbidden service types (e.g., NodePort) |
| `volume-claim-templates` | StatefulSet VCT storage class |
| `job-ttl-seconds` | Job TTL configuration |
| `sorted-keys` | YAML key ordering |

### 5.6 Deferred Templates

| Template | Reason |
|---|---|
| `cel-expression` | Requires a CEL runtime for Rust (evaluate later: `cel-rust` crate) |
| `kubeconform` | Requires JSON Schema validation engine |
| `scc-deny-priv` | OpenShift-specific CRD type |

## Phase 6: Run Engine

### 6.1 Core Linting Loop

**`src/run.rs`**:
```rust
pub fn run(
    lint_ctxs: &[impl LintContext],
    registry: &CheckRegistry,
    checks: &[String],
) -> Result<LintResult> {
    let instantiated: Vec<&InstantiatedCheck> = checks
        .iter()
        .map(|name| registry.load(name).ok_or_else(|| anyhow!("check {name} not found")))
        .collect::<Result<Vec<_>>>()?;

    let reports: Vec<DiagnosticWithContext> = lint_ctxs
        .par_iter()  // Parallel across contexts
        .flat_map(|ctx| {
            ctx.objects().par_iter().flat_map(|obj| {  // Parallel across objects
                instantiated.iter().flat_map(|check| {
                    if !check.matcher.matches(&obj.k8s_object.gvk) {
                        return vec![];
                    }
                    if ignore::object_for_check(&obj.k8s_object.metadata.annotations, &check.spec.name) {
                        return vec![];
                    }
                    (check.func)(ctx, obj)
                        .into_iter()
                        .map(|d| DiagnosticWithContext {
                            diagnostic: d,
                            check: check.spec.name.clone(),
                            remediation: check.spec.remediation.clone(),
                            object: obj.clone(),
                        })
                        .collect::<Vec<_>>()
                }).collect::<Vec<_>>()
            }).collect::<Vec<_>>()
        })
        .collect();

    Ok(LintResult {
        checks: instantiated.iter().map(|c| c.spec.clone()).collect(),
        reports,
        summary: Summary { /* ... */ },
    })
}
```

Key difference from Go: **parallel iteration** using rayon across both contexts and objects.

### 6.2 Ignore System

**`ignore/mod.rs`**:
```rust
const ANNOTATION_KEY_PREFIX: &str = "ignore-check.kube-linter.io/";
const ALL_ANNOTATION_KEY: &str = "kube-linter.io/ignore-all";

pub fn object_for_check(annotations: &HashMap<String, String>, check_name: &str) -> bool {
    annotations.contains_key(ALL_ANNOTATION_KEY)
        || annotations.contains_key(&format!("{ANNOTATION_KEY_PREFIX}{check_name}"))
}
```

## Phase 7: Output Formatters

### 7.1 Plain Text (Colored)

Match Go version's format:
```
<file_path>: (object: <namespace>/<name> <gvk>) <message> (check: <check_name>, remediation: <remediation>)
```

Use `colored` crate for terminal colors.

### 7.2 JSON

Serialize `LintResult` via serde_json.

### 7.3 SARIF

Use `serde_sarif` or build SARIF output manually with serde. Must match the Go version's SARIF structure for GitHub Code Scanning compatibility.

## Phase 8: Configuration System

### 8.1 Config File Loading

**`config/mod.rs`**:
```rust
#[derive(Deserialize, Default)]
pub struct Config {
    #[serde(rename = "customChecks", default)]
    pub custom_checks: Vec<Check>,
    #[serde(default)]
    pub checks: ChecksConfig,
}

#[derive(Deserialize, Default)]
pub struct ChecksConfig {
    #[serde(rename = "addAllBuiltIn", default)]
    pub add_all_built_in: bool,
    #[serde(rename = "doNotAutoAddDefaults", default)]
    pub do_not_auto_add_defaults: bool,
    #[serde(default)]
    pub exclude: Vec<String>,
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(rename = "ignorePaths", default)]
    pub ignore_paths: Vec<String>,
}
```

Search order: `--config` flag > `.kube-linter.yaml` > `.kube-linter.yml` > defaults.

### 8.2 CLI Flag Override

CLI flags (`--include`, `--exclude`, `--add-all-built-in`, etc.) merge with config file settings, matching Go version behavior.

## Phase 9: Helm and Kustomize Support

### 9.1 Helm Chart Rendering

Options:
1. **Shell out to `helm template`**: Simple, requires Helm installed. Good starting point.
2. **Use a Rust Helm library**: No mature Rust Helm library exists currently.
3. **Embed the Go Helm library via cgo/FFI**: Complex, defeats the purpose.

**Recommended approach**: Shell out to `helm template` for Phase 1. If Helm is not installed, print a warning and skip Helm charts. This matches how many Rust k8s tools handle Helm.

### 9.2 Kustomize Rendering

Similarly, shell out to `kustomize build` or `kubectl kustomize`.

## Phase 10: Testing

### 10.1 Unit Tests

Each template should have unit tests matching the Go version's test cases:
```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_latest_tag_blocked() {
        let obj = test_object_with_image("nginx:latest");
        let check = instantiate_latest_tag(default_params());
        let diagnostics = check(&mock_ctx(), &obj);
        assert_eq!(diagnostics.len(), 1);
    }
}
```

### 10.2 Integration Tests

- Port the Go e2e tests that lint actual YAML fixtures
- Compare output against the Go version for the same inputs
- Validate all 63 built-in checks can be loaded and instantiated

### 10.3 Compatibility Tests

- Run both Go and Rust versions against the same YAML corpus
- Diff the output to ensure feature parity
- Use the test YAML files from the Go repo's `tests/testdata/` and `e2etests/testdata/`

## Performance Optimization Strategy

### Where Rust Will Be Faster

1. **Parallel file loading**: Use rayon to read and parse YAML files concurrently
2. **Parallel check execution**: Run checks across objects in parallel
3. **Zero-copy YAML parsing**: serde_yaml can deserialize without unnecessary allocations
4. **No GC pauses**: Deterministic performance with no garbage collection
5. **Smaller binary**: No Go runtime (~10MB+), no `k8s-openapi` types; pure Rust binary will be much smaller
6. **Faster regex**: Rust's regex crate is extremely optimized (no backtracking, Thompson NFA)
7. **Eager typed extraction avoids per-check overhead**: The hybrid approach extracts typed specs once during parsing. Checks access pre-extracted typed fields directly (a match arm) instead of deserializing from raw YAML on every check invocation. The Go version's reflection-based extraction runs per-check; ours runs once per object.
8. **No reflection**: Go's extract package uses `reflect.ValueOf(obj).FieldByName("Spec")` at runtime. Our `TypedSpec` match arms are compiled to direct field access.

### Benchmarking

- Benchmark against the Go version using `hyperfine`
- Test with varying corpus sizes (10, 100, 1000, 10000 YAML files)
- Profile with `cargo flamegraph` to identify bottlenecks
- Key metrics: wall-clock time, peak memory, binary size

## Implementation Order

### Milestone 1: Minimal Viable Linter
1. Project setup + Cargo.toml
2. Core types: `KubeObject` with hybrid representation (GVK, ObjectMeta, raw Value, TypedSpec enum)
3. Check-oriented typed structs: `DeploymentLikeSpec`, `Container`, `SecurityContext` (enough for first 3 checks)
4. YAML parser: multi-document splitting, GVK dispatch, eager TypedSpec extraction
5. Object kind registry + matchers
6. Template registry
7. 3 simple templates (privileged, read-only-root-fs, latest-tag)
8. Built-in check loading (just those 3)
9. Run engine (sequential)
10. Plain text output
11. CLI `lint` command
12. **Deliverable**: `fast-kube-linter lint pod.yaml` works with 3 checks

### Milestone 2: Full Check Coverage
1. Remaining TypedSpec variants: `ServiceSpec`, `HpaSpec`, `PdbSpec`, `RbacRoleSpec`, `RbacBindingSpec`, `IngressSpec`, `NetworkPolicySpec`
2. Extract module: typed accessors via TypedSpec matching + raw fallback
3. Template utilities (per_container_check, matchers)
4. All simple container checks (~10 templates)
5. All pod-level checks (~15 templates)
6. All regex/pattern checks (~10 templates)
7. Default check list (31 checks)
8. Config file loading
9. Config resolver
10. **Deliverable**: All default checks working

### Milestone 3: Cross-Object Checks + Full Feature Parity
1. Cross-object checks (dangling-*, mismatching-selector, etc.)
2. RBAC checks (cluster-admin, access-to-resources, wildcard-in-rules)
3. PDB checks
4. HPA checks
5. Remaining templates
6. JSON output
7. SARIF output
8. `checks list` and `templates list` subcommands
9. CLI flag overrides
10. **Deliverable**: Feature parity with Go version for raw YAML files

### Milestone 4: Helm + Kustomize + Polish
1. Helm chart detection and rendering (via shell-out)
2. Kustomize detection and rendering (via shell-out)
3. Parallel run engine (rayon)
4. Performance benchmarking and optimization
5. Comprehensive test suite
6. CI/CD setup
7. **Deliverable**: Production-ready replacement for kube-linter

### Milestone 5: Advanced Features (Optional)
1. CEL expression template (via `cel-rust` crate if mature)
2. kubeconform schema validation
3. Native Helm rendering (if a Rust library emerges)
4. Watch mode for development
5. LSP server integration
6. Fix suggestions (auto-remediation)

## Key Design Decisions

### 1. Hybrid Object Representation

**Decision**: Use a hybrid approach — `serde_json::Value` as unstructured backing store, with eagerly-extracted check-oriented typed specs in a `TypedSpec` enum (~8 variants covering ~20 k8s resource types). See [ADR-001](adr/001-hybrid-object-representation.md) for full analysis.

**Rationale**: We evaluated three approaches: pure unstructured, fully typed (k8s-openapi enum), and hybrid. The hybrid approach provides:
- **Type safety where it matters**: Container security contexts, probes, resources, RBAC rules — all fields checks inspect — are compile-time checked
- **No `k8s-openapi` dependency**: Avoids 30-60s compile time and 2-5 MB binary overhead
- **Natural CRD support**: Unknown types parse fine with `typed = None`, using `raw` fallback
- **Consolidation**: `DeploymentLikeSpec` covers Deployment, DaemonSet, StatefulSet, ReplicaSet, Pod, ReplicationController in one variant — ~8 match arms instead of ~20+
- **Escape hatch**: The `raw: serde_json::Value` field lets any check access any field, even ones not in the typed structs

### 2. Template Registration

**Decision**: Use the `inventory` crate for static registration.

**Rationale**: This mirrors Go's `init()` pattern. Templates register themselves at compile time, no manual registration list needed. The `all.go` side-effect import pattern becomes unnecessary.

### 3. Parallelism Model

**Decision**: Use `rayon` for data-parallel execution across contexts and objects.

**Rationale**: The linting workload is embarrassingly parallel. Each object can be checked independently (cross-object checks work within a single LintContext). Rayon provides work-stealing parallelism with minimal code changes.

### 4. Error Handling

**Decision**: Use `anyhow` for application errors, `thiserror` for library errors.

**Rationale**: Standard Rust error handling practice. Check functions return `Vec<Diagnostic>` (not `Result`), matching the Go version's behavior where check failures produce diagnostics, not errors.

### 5. Configuration Compatibility

**Decision**: Maintain full compatibility with `.kube-linter.yaml` format.

**Rationale**: Drop-in replacement. Users should be able to switch binaries without changing config files. The YAML check definitions are also identical (just copy the `yamls/` directory).
