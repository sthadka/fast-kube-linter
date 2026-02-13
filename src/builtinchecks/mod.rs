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

/// Get all built-in checks
///
/// Returns a vector of Check definitions parsed from embedded YAML.
pub fn get_builtin_checks() -> Result<Vec<Check>> {
    let mut checks = Vec::new();

    checks.push(serde_yaml::from_str(PRIVILEGED_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(READ_ONLY_ROOT_FS_CHECK_YAML)?);
    checks.push(serde_yaml::from_str(LATEST_TAG_CHECK_YAML)?);

    Ok(checks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_builtin_checks() {
        let checks = get_builtin_checks().unwrap();
        assert_eq!(checks.len(), 3);

        // Check names
        assert_eq!(checks[0].name, "no-privileged-containers");
        assert_eq!(checks[1].name, "no-read-only-root-fs");
        assert_eq!(checks[2].name, "no-latest-image");

        // Check templates
        assert_eq!(checks[0].template, "privileged");
        assert_eq!(checks[1].template, "read-only-root-filesystem");
        assert_eq!(checks[2].template, "latest-tag");

        // Check scopes
        assert!(checks[0].scope.is_some());
        assert!(checks[1].scope.is_some());
        assert!(checks[2].scope.is_some());

        // Check params - only latest-tag has params
        assert!(checks[0].params.is_none());
        assert!(checks[1].params.is_none());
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
