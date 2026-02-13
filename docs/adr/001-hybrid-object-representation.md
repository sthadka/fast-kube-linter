# ADR-001: Hybrid Object Representation

## Status

Accepted

## Date

2026-02-12

## Context

The Go version of KubeLinter deserializes Kubernetes YAML into typed Go structs (`*appsv1.Deployment`, `*corev1.Pod`, etc.) via a universal deserializer with every k8s type registered in a scheme. It stores them behind the `runtime.Object` interface and uses type switches and reflection to access fields. The extract package (`pkg/extract/`) relies heavily on `reflect` to generically access `.Spec.Template`, `.Spec.Selector`, etc. across multiple object types.

For the Rust port, we evaluated three approaches for representing parsed Kubernetes objects at runtime:

### Option A: Pure Unstructured (`serde_json::Value`)

Parse all YAML into `serde_json::Value`. Access fields via JSON pointer paths (`value.pointer("/spec/template/spec")`), deserializing into lightweight structs on demand.

**Pros:**
- No `k8s-openapi` dependency — fast compilation, small binary
- Handles CRDs and unknown object types naturally
- Simple parsing: one code path for all objects

**Cons:**
- No compile-time guarantees on field access — typos in pointer paths are silent `None` returns
- No IDE autocomplete when navigating object structure
- Runtime deserialization errors deferred to check execution time
- Every check that needs typed data pays the `serde_json::from_value` cost

### Option B: Fully Typed (`k8s-openapi` enum)

Define a `KubeObject` enum with ~20 variants, one per k8s resource type, each wrapping the corresponding `k8s-openapi` struct. Dispatch on `(apiVersion, kind)` during parsing, then use explicit match arms in every extract function.

**Pros:**
- Full compile-time type safety — the compiler catches typos and structural errors
- IDE autocomplete for all k8s fields
- No runtime deserialization failures in checks (objects are already typed)
- Match exhaustiveness ensures new types don't silently fall through

**Cons:**
- `k8s-openapi` adds 30-60s to compilation and 2-5 MB to binary size
- ~20 enum variants, each needing explicit match arms in ~10 extract functions (~100+ match arms)
- CRDs and unknown types require an `Unknown(Value)` fallback anyway
- k8s API version pinning — objects from non-matching API versions need special handling
- OpenShift, KEDA, Prometheus types still need manual struct definitions

### Option C: Hybrid (Check-Oriented Types + Unstructured Backing)

Store every object as `serde_json::Value` plus extracted common metadata (`ObjectMeta`). During parsing, attempt to extract check-relevant typed data into a consolidated `TypedSpec` enum with ~8 variants grouped by what checks need (not by k8s resource type). Checks access typed data when available, fall back to raw `Value` when needed.

## Decision

We chose **Option C: Hybrid approach**.

### Object Representation

```rust
/// Primary object representation for all parsed Kubernetes resources.
pub struct KubeObject {
    /// GroupVersionKind extracted from apiVersion + kind fields.
    pub gvk: GroupVersionKind,
    /// Common metadata extracted during parsing (always available).
    pub metadata: ObjectMeta,
    /// Full unstructured data — the complete parsed YAML as JSON.
    /// Used as fallback and for checks that need arbitrary field access.
    pub raw: serde_json::Value,
    /// Typed spec data for known object categories.
    /// Extracted eagerly during parsing for the ~8 categories checks care about.
    /// None for unrecognized types (CRDs, etc.).
    pub typed: Option<TypedSpec>,
}
```

### Typed Spec Categories

Instead of one enum variant per k8s type (~20+), we consolidate into categories defined by what checks actually need:

```rust
pub enum TypedSpec {
    /// Deployment, DaemonSet, StatefulSet, ReplicaSet, ReplicationController, Pod
    /// Shares: pod_template_spec, selector, replicas, update_strategy
    DeploymentLike(DeploymentLikeSpec),

    /// Job, CronJob
    /// Shares: pod_template_spec, job_spec, selector
    JobLike(JobLikeSpec),

    /// Service
    /// Has: selector, ports, type, clusterIP
    Service(ServiceSpec),

    /// HorizontalPodAutoscaler (all versions)
    /// Has: min_replicas, max_replicas, scale_target_ref
    Hpa(HpaSpec),

    /// PodDisruptionBudget
    /// Has: min_available, max_unavailable, selector, unhealthy_pod_eviction_policy
    Pdb(PdbSpec),

    /// Role, ClusterRole
    /// Has: rules (resources, verbs, apiGroups)
    RbacRole(RbacRoleSpec),

    /// RoleBinding, ClusterRoleBinding
    /// Has: role_ref, subjects
    RbacBinding(RbacBindingSpec),

    /// Ingress
    /// Has: rules with backend service references
    Ingress(IngressSpec),

    /// NetworkPolicy
    /// Has: pod_selector, ingress/egress rules, policy_types
    NetworkPolicy(NetworkPolicySpec),
}
```

### Check-Oriented Structs

Each variant contains only the fields that checks actually access, using our own lightweight types (not `k8s-openapi`):

```rust
pub struct DeploymentLikeSpec {
    pub pod_template: PodTemplateSpec,
    pub selector: Option<LabelSelector>,
    pub replicas: Option<i32>,
    pub update_strategy: Option<UpdateStrategy>,
}

pub struct PodTemplateSpec {
    pub metadata: Option<TemplateMetadata>,
    pub spec: PodSpec,
}

pub struct PodSpec {
    pub containers: Vec<Container>,
    pub init_containers: Vec<Container>,
    pub volumes: Vec<Volume>,
    pub service_account_name: Option<String>,
    pub service_account: Option<String>,  // deprecated field
    pub security_context: Option<PodSecurityContext>,
    pub host_network: Option<bool>,
    pub host_ipc: Option<bool>,
    pub host_pid: Option<bool>,
    pub dns_config: Option<DnsConfig>,
    pub restart_policy: Option<String>,
    pub priority_class_name: Option<String>,
    pub affinity: Option<Affinity>,
    pub node_selector: Option<HashMap<String, String>>,
}

pub struct Container {
    pub name: String,
    pub image: Option<String>,
    pub image_pull_policy: Option<String>,
    pub security_context: Option<SecurityContext>,
    pub resources: Option<Resources>,
    pub ports: Vec<ContainerPort>,
    pub env: Vec<EnvVar>,
    pub volume_mounts: Vec<VolumeMount>,
    pub liveness_probe: Option<Probe>,
    pub readiness_probe: Option<Probe>,
    pub startup_probe: Option<Probe>,
}
```

### Parsing Strategy

During YAML parsing:

1. Parse every document into `serde_json::Value`
2. Extract `apiVersion` + `kind` to build `GroupVersionKind`
3. Extract `metadata` (name, namespace, labels, annotations) into `ObjectMeta`
4. Match on GVK to determine the `TypedSpec` category:
   - Use GVK-specific JSON pointer paths to locate the relevant sub-document
   - Deserialize into the appropriate check-oriented struct via `serde_json::from_value`
   - If deserialization fails or GVK is unrecognized, set `typed = None`
5. Keep the full `serde_json::Value` as `raw` for fallback access

```rust
fn extract_typed_spec(gvk: &GroupVersionKind, raw: &serde_json::Value) -> Option<TypedSpec> {
    match (gvk.group.as_str(), gvk.kind.as_str()) {
        ("apps", "Deployment" | "DaemonSet" | "StatefulSet" | "ReplicaSet") => {
            extract_deployment_like(raw).map(TypedSpec::DeploymentLike)
        }
        ("", "Pod") => {
            extract_pod_as_deployment_like(raw).map(TypedSpec::DeploymentLike)
        }
        ("", "ReplicationController") => {
            extract_deployment_like(raw).map(TypedSpec::DeploymentLike)
        }
        ("batch", "Job") => extract_job(raw).map(TypedSpec::JobLike),
        ("batch", "CronJob") => extract_cronjob(raw).map(TypedSpec::JobLike),
        ("", "Service") => extract_service(raw).map(TypedSpec::Service),
        ("autoscaling", _) if gvk.kind == "HorizontalPodAutoscaler" => {
            extract_hpa(raw).map(TypedSpec::Hpa)
        }
        ("policy", "PodDisruptionBudget") => extract_pdb(raw).map(TypedSpec::Pdb),
        ("rbac.authorization.k8s.io", "Role" | "ClusterRole") => {
            extract_rbac_role(raw).map(TypedSpec::RbacRole)
        }
        ("rbac.authorization.k8s.io", "RoleBinding" | "ClusterRoleBinding") => {
            extract_rbac_binding(raw).map(TypedSpec::RbacBinding)
        }
        ("networking.k8s.io", "Ingress") => {
            extract_ingress(raw).map(TypedSpec::Ingress)
        }
        ("networking.k8s.io", "NetworkPolicy") => {
            extract_network_policy(raw).map(TypedSpec::NetworkPolicy)
        }
        _ => None,  // CRDs, unknown types — checks use raw fallback
    }
}
```

### Check Access Pattern

Checks access data through the typed spec when available:

```rust
// In templates/util.rs
pub fn per_container_check<F>(check_fn: F) -> CheckFn
where
    F: Fn(&Container) -> Vec<Diagnostic> + Send + Sync + 'static,
{
    Box::new(move |_ctx, object| {
        let containers = match &object.k8s_object.typed {
            Some(TypedSpec::DeploymentLike(d)) => &d.pod_template.spec.containers,
            Some(TypedSpec::JobLike(j)) => &j.pod_template.spec.containers,
            _ => return vec![],  // not a workload type
        };
        containers.iter().flat_map(|c| check_fn(c)).collect()
    })
}

// Checks that need raw access (e.g., sorted-keys, cel-expression) use object.k8s_object.raw
```

## Consequences

### Positive

- **Type safety where it matters**: Container security context, probes, resources, RBAC rules — all the fields checks actually inspect — are typed. Typos and structural errors are caught at compile time.
- **No `k8s-openapi` dependency**: Avoids 30-60s compile time penalty and 2-5 MB binary size increase. Our check-oriented structs are ~500 lines of `#[derive(Deserialize)]` structs vs. the full k8s type system.
- **Natural CRD support**: Unknown object types parse fine — they just have `typed = None`. Checks that only need metadata or raw access (like `required-label`, `namespace`, `disallowed-gvk`) work on all objects.
- **Consolidation reduces match arms**: ~8 enum variants instead of ~20+. `DeploymentLike` covers 6 k8s types in one variant. Each extract function has ~8 match arms instead of ~20.
- **Fallback path**: The `raw: serde_json::Value` field means any check can access any field, even ones not in the typed structs. This provides an escape hatch for edge cases without expanding the type system.
- **Decoupled from k8s API versions**: Our structs define the fields checks need, not what a specific k8s API version provides. A `Deployment` from `apps/v1` and a hypothetical `apps/v2` both map to `DeploymentLikeSpec` if they have the same shape.

### Negative

- **Double storage**: Every object is stored as both `serde_json::Value` and (optionally) a typed struct. Memory cost is roughly 1.5-2x vs. typed-only. Acceptable for a linter (objects are small, corpus sizes are typically <10K objects).
- **Typed struct maintenance**: When a new check needs a field not in the typed structs, the struct must be extended. This is a manual process but straightforward (add field, add `#[serde(default)]`).
- **Parsing cost**: Two deserialization passes — once to `Value`, once from `Value` to typed struct. In practice this is fast since we're deserializing from in-memory `Value` (no I/O, no re-parsing), and the typed structs are small.
- **Partial type coverage**: Checks on uncommon fields not in the typed structs must fall back to `raw` pointer access, losing compile-time safety for those paths.

### Neutral

- **Not a breaking choice**: If we later decide we need full `k8s-openapi` types for some reason, we can add them as an additional layer on top. The hybrid approach doesn't preclude that.

## References

- Go kube-linter extract package: `pkg/extract/pod_spec.go`, `pkg/extract/hpa_spec.go`, `pkg/extract/update_strategy.go`
- Go kube-linter uses reflection-based extraction as a fallback for types sharing `.Spec.Template` and `.Spec.Selector` patterns
- `k8s-openapi` crate: compile-time cost analysis from empirical testing
- `serde_json::Value::pointer()` for JSON Pointer path access (RFC 6901)
