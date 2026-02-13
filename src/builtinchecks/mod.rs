//! Built-in check definitions
//!
//! This module contains the built-in checks that ship with fast-kube-linter.
//! Checks are defined in YAML format and embedded at compile time.

use crate::config::Check;
use anyhow::Result;

/// YAML definition for the privileged container check
const PRIVILEGED_CHECK_YAML: &str = r#"
name: no-privileged-containers
description: Prohibits privileged containers
remediation: Set securityContext.privileged to false
scope:
  objectKinds:
    - DeploymentLike
template: privileged
"#;

/// YAML definition for the read-only root filesystem check
const READ_ONLY_ROOT_FS_CHECK_YAML: &str = r#"
name: no-read-only-root-filesystem
description: Requires readOnlyRootFilesystem to be set to true
remediation: Set securityContext.readOnlyRootFilesystem to true
scope:
  objectKinds:
    - DeploymentLike
template: read-only-root-filesystem
"#;

/// YAML definition for the latest tag check
const LATEST_TAG_CHECK_YAML: &str = r#"
name: no-latest-image
description: Prohibits images with :latest tag or no tag specified
remediation: Use explicit image tags (e.g., nginx:1.19 instead of nginx:latest or nginx)
scope:
  objectKinds:
    - DeploymentLike
template: latest-tag
params:
  blockList:
    - ":latest$"
    - "^[^:]+$"
"#;

/// YAML definition for the privilege escalation check
const PRIVILEGE_ESCALATION_CHECK_YAML: &str = r#"
name: no-privilege-escalation
description: Requires allowPrivilegeEscalation to be set to false
remediation: Set securityContext.allowPrivilegeEscalation to false
scope:
  objectKinds:
    - DeploymentLike
template: privilege-escalation
"#;

/// YAML definition for the run as non-root check
const RUN_AS_NON_ROOT_CHECK_YAML: &str = r#"
name: run-as-non-root
description: Requires containers to run as non-root user
remediation: Set securityContext.runAsNonRoot to true
scope:
  objectKinds:
    - DeploymentLike
template: run-as-non-root
"#;

/// YAML definition for the unsafe proc mount check
const UNSAFE_PROC_MOUNT_CHECK_YAML: &str = r#"
name: no-unsafe-proc-mount
description: Prohibits unsafe procMount types
remediation: Do not set securityContext.procMount to Unmasked
scope:
  objectKinds:
    - DeploymentLike
template: unsafe-proc-mount
"#;

/// YAML definition for the liveness probe check
const LIVENESS_PROBE_CHECK_YAML: &str = r#"
name: liveness-probe
description: Requires containers to have liveness probes
remediation: Add a livenessProbe to the container
scope:
  objectKinds:
    - DeploymentLike
template: liveness-probe
"#;

/// YAML definition for the readiness probe check
const READINESS_PROBE_CHECK_YAML: &str = r#"
name: readiness-probe
description: Requires containers to have readiness probes
remediation: Add a readinessProbe to the container
scope:
  objectKinds:
    - DeploymentLike
template: readiness-probe
"#;

/// YAML definition for the CPU requirements check
const CPU_REQUIREMENTS_CHECK_YAML: &str = r#"
name: cpu-requirements
description: Requires containers to have CPU requests and limits
remediation: Set resources.requests.cpu and resources.limits.cpu
scope:
  objectKinds:
    - DeploymentLike
template: cpu-requirements
"#;

/// YAML definition for the memory requirements check
const MEMORY_REQUIREMENTS_CHECK_YAML: &str = r#"
name: memory-requirements
description: Requires containers to have memory requests and limits
remediation: Set resources.requests.memory and resources.limits.memory
scope:
  objectKinds:
    - DeploymentLike
template: memory-requirements
"#;

/// YAML definition for the image pull policy check
const IMAGE_PULL_POLICY_CHECK_YAML: &str = r#"
name: image-pull-policy-always
description: Requires appropriate imagePullPolicy
remediation: Set imagePullPolicy to Always or IfNotPresent
scope:
  objectKinds:
    - DeploymentLike
template: image-pull-policy
"#;

/// YAML definition for the host IPC check
const HOST_IPC_CHECK_YAML: &str = r#"
name: no-host-ipc
description: Prohibits pods from using host IPC
remediation: Set hostIPC to false or remove the hostIPC field
scope:
  objectKinds:
    - DeploymentLike
template: host-ipc
"#;

/// YAML definition for the host network check
const HOST_NETWORK_CHECK_YAML: &str = r#"
name: no-host-network
description: Prohibits pods from using host network
remediation: Set hostNetwork to false or remove the hostNetwork field
scope:
  objectKinds:
    - DeploymentLike
template: host-network
"#;

/// YAML definition for the host PID check
const HOST_PID_CHECK_YAML: &str = r#"
name: no-host-pid
description: Prohibits pods from using host PID
remediation: Set hostPID to false or remove the hostPID field
scope:
  objectKinds:
    - DeploymentLike
template: host-pid
"#;

/// YAML definition for the host mounts check
const HOST_MOUNTS_CHECK_YAML: &str = r#"
name: no-host-mounts
description: Prohibits pods from mounting host paths
remediation: Remove hostPath volumes
scope:
  objectKinds:
    - DeploymentLike
template: host-mounts
"#;

/// YAML definition for the writable host mount check
const WRITABLE_HOST_MOUNT_CHECK_YAML: &str = r#"
name: no-writable-host-mount
description: Prohibits writable host path mounts
remediation: Set readOnly to true for all hostPath mounts
scope:
  objectKinds:
    - DeploymentLike
template: writable-host-mount
"#;

/// YAML definition for the service account token check
const SERVICE_ACCOUNT_CHECK_YAML: &str = r#"
name: no-automount-service-account-token
description: Requires automountServiceAccountToken to be set to false
remediation: Set automountServiceAccountToken to false in pod spec
scope:
  objectKinds:
    - DeploymentLike
template: service-account
"#;

/// YAML definition for the deprecated service account field check
const DEPRECATED_SERVICE_ACCOUNT_CHECK_YAML: &str = r#"
name: no-deprecated-service-account-field
description: Prohibits use of deprecated serviceAccount field
remediation: Use serviceAccountName instead of serviceAccount
scope:
  objectKinds:
    - DeploymentLike
template: deprecated-service-account
"#;

/// YAML definition for the minimum replicas check
const MINIMUM_REPLICAS_CHECK_YAML: &str = r#"
name: minimum-three-replicas
description: Requires at least 3 replicas for high availability
remediation: Set replicas to 3 or more
scope:
  objectKinds:
    - DeploymentLike
template: minimum-replicas
params:
  minReplicas: 3
"#;

/// YAML definition for the namespace check
const NAMESPACE_CHECK_YAML: &str = r#"
name: namespace-required
description: Requires objects to specify a namespace
remediation: Add metadata.namespace to the object
scope:
  objectKinds:
    - Any
template: namespace-required
"#;

/// YAML definition for the anti-affinity check
const ANTI_AFFINITY_CHECK_YAML: &str = r#"
name: anti-affinity-required
description: Requires pod anti-affinity rules for high availability
remediation: Add podAntiAffinity to the pod template spec
scope:
  objectKinds:
    - DeploymentLike
template: anti-affinity
"#;

/// YAML definition for the DNS config check
const DNS_CONFIG_CHECK_YAML: &str = r#"
name: no-high-dns-ndots
description: Warns about high ndots DNS configuration
remediation: Set ndots to 5 or lower in dnsConfig
scope:
  objectKinds:
    - DeploymentLike
template: dns-config-options
"#;

/// YAML definition for the sysctl check
const SYSCTL_CHECK_YAML: &str = r#"
name: no-unsafe-sysctls
description: Prohibits unsafe sysctl settings
remediation: Remove sysctls from securityContext
scope:
  objectKinds:
    - DeploymentLike
template: sysctl
"#;

/// YAML definition for the restart policy check
const RESTART_POLICY_CHECK_YAML: &str = r#"
name: restart-policy-always
description: Requires restartPolicy to be Always for deployments
remediation: Set restartPolicy to Always
scope:
  objectKinds:
    - DeploymentLike
template: restart-policy
"#;

/// YAML definition for the priority class check
const PRIORITY_CLASS_CHECK_YAML: &str = r#"
name: priority-class-required
description: Requires pods to specify a priorityClassName
remediation: Set priorityClassName in pod spec
scope:
  objectKinds:
    - DeploymentLike
template: priority-class
"#;

/// YAML definition for the node affinity check
const NODE_AFFINITY_CHECK_YAML: &str = r#"
name: node-affinity-required
description: Requires pods to specify node selection constraints
remediation: Set nodeSelector or nodeAffinity in pod spec
scope:
  objectKinds:
    - DeploymentLike
template: node-affinity
"#;

/// YAML definition for the duplicate env var check
const DUPLICATE_ENV_VAR_CHECK_YAML: &str = r#"
name: no-duplicate-env-vars
description: Prohibits duplicate environment variable names
remediation: Remove duplicate environment variable definitions
scope:
  objectKinds:
    - DeploymentLike
template: duplicate-env-var
"#;

/// Get all built-in checks
///
/// Returns a vector of Check definitions parsed from embedded YAML.
pub fn get_builtin_checks() -> Result<Vec<Check>> {
    let mut checks = Vec::new();

    // Original checks
    checks.push(serde_yaml::from_str(PRIVILEGED_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(READ_ONLY_ROOT_FS_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(LATEST_TAG_CHECK_YAML)?);

    // Container security checks
    checks.push(serde_yaml::from_str(PRIVILEGE_ESCALATION_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(RUN_AS_NON_ROOT_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(UNSAFE_PROC_MOUNT_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(LIVENESS_PROBE_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(READINESS_PROBE_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(CPU_REQUIREMENTS_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(MEMORY_REQUIREMENTS_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(IMAGE_PULL_POLICY_CHECK_YAML)?);

    // Pod-level security checks
    checks.push(serde_yaml::from_str(HOST_IPC_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(HOST_NETWORK_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(HOST_PID_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(HOST_MOUNTS_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(WRITABLE_HOST_MOUNT_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(SERVICE_ACCOUNT_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(DEPRECATED_SERVICE_ACCOUNT_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(MINIMUM_REPLICAS_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(NAMESPACE_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(ANTI_AFFINITY_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(DNS_CONFIG_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(SYSCTL_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(RESTART_POLICY_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(PRIORITY_CLASS_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(NODE_AFFINITY_CHECK_YAML)?);

    // Pattern/regex checks
    checks.push(serde_yaml::from_str(DUPLICATE_ENV_VAR_CHECK_YAML)?);

    Ok(checks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_builtin_checks() {
        let checks = get_builtin_checks().unwrap();
        assert_eq!(checks.len(), 27);

        // Check names (spot check a few)
        assert_eq!(checks[0].name, "no-privileged-containers");
        assert_eq!(checks[1].name, "no-read-only-root-filesystem");
        assert_eq!(checks[2].name, "no-latest-image");
        assert_eq!(checks[3].name, "no-privilege-escalation");

        // Check templates (spot check a few)
        assert_eq!(checks[0].template, "privileged");
        assert_eq!(checks[1].template, "read-only-root-filesystem");
        assert_eq!(checks[2].template, "latest-tag");
        assert_eq!(checks[3].template, "privilege-escalation");

        // All checks should have scopes
        for check in &checks {
            assert!(check.scope.is_some(), "Check {} missing scope", check.name);
        }

        // Checks with params
        assert!(checks[2].params.is_some()); // latest-tag
        assert!(checks[18].params.is_some()); // minimum-three-replicas
    }

    #[test]
    fn test_privileged_check_deserialization() {
        let check: Check = serde_yaml::from_str(PRIVILEGED_CHECK_YAML).unwrap();
        assert_eq!(check.name, "no-privileged-containers");
        assert_eq!(check.description, "Prohibits privileged containers");
        assert_eq!(check.template, "privileged");
        assert!(check.params.is_none());
    }

    #[test]
    fn test_latest_tag_check_has_params() {
        let check: Check = serde_yaml::from_str(LATEST_TAG_CHECK_YAML).unwrap();
        assert_eq!(check.name, "no-latest-image");
        assert!(check.params.is_some());

        let params = check.params.unwrap();
        assert!(params.get("blockList").is_some());
    }
}
