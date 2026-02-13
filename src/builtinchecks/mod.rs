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
name: no-read-only-root-fs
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
name: image-pull-policy
description: Requires appropriate imagePullPolicy
remediation: Set imagePullPolicy to Always or IfNotPresent
scope:
  objectKinds:
    - DeploymentLike
template: image-pull-policy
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

    // New container security checks
    checks.push(serde_yaml::from_str(PRIVILEGE_ESCALATION_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(RUN_AS_NON_ROOT_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(UNSAFE_PROC_MOUNT_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(LIVENESS_PROBE_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(READINESS_PROBE_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(CPU_REQUIREMENTS_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(MEMORY_REQUIREMENTS_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(IMAGE_PULL_POLICY_CHECK_YAML)?);

    Ok(checks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_builtin_checks() {
        let checks = get_builtin_checks().unwrap();
        assert_eq!(checks.len(), 11);

        // Check names (spot check a few)
        assert_eq!(checks[0].name, "no-privileged-containers");
        assert_eq!(checks[1].name, "no-read-only-root-fs");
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

        // Only latest-tag has params
        assert!(checks[2].params.is_some());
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
