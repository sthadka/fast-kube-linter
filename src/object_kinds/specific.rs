//! Specific matcher implementations
//!
//! This module contains concrete implementations of object kind matchers
//! for common Kubernetes resource types.

use super::{Matcher, ObjectKindRegistration};
use crate::k8s_types::GroupVersionKind;

// ============================================================================
// Any matcher - matches all object types
// ============================================================================

/// Matcher that matches any object type
pub struct AnyMatcher;

impl Matcher for AnyMatcher {
    fn matches(&self, _gvk: &GroupVersionKind) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "Any"
    }

    fn description(&self) -> &'static str {
        "Matches any Kubernetes object"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "Any",
        matcher: || Box::new(AnyMatcher),
    }
}

// ============================================================================
// DeploymentLike matcher - matches workload types with pod templates
// ============================================================================

/// Matcher for deployment-like workloads
///
/// Matches:
/// - Deployment (apps/*)
/// - DaemonSet (apps/*)
/// - StatefulSet (apps/*)
/// - ReplicaSet (apps/*)
/// - Pod (v1)
/// - ReplicationController (v1)
/// - Job (batch/*)
/// - CronJob (batch/*)
pub struct DeploymentLikeMatcher;

impl Matcher for DeploymentLikeMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        match (gvk.group.as_str(), gvk.kind.as_str()) {
            // apps/* group
            ("apps", "Deployment") => true,
            ("apps", "DaemonSet") => true,
            ("apps", "StatefulSet") => true,
            ("apps", "ReplicaSet") => true,

            // Core v1
            ("", "Pod") => true,
            ("", "ReplicationController") => true,

            // batch/* group
            ("batch", "Job") => true,
            ("batch", "CronJob") => true,

            _ => false,
        }
    }

    fn name(&self) -> &'static str {
        "DeploymentLike"
    }

    fn description(&self) -> &'static str {
        "Matches workloads with pod templates: Deployment, DaemonSet, StatefulSet, ReplicaSet, Pod, ReplicationController, Job, CronJob"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "DeploymentLike",
        matcher: || Box::new(DeploymentLikeMatcher),
    }
}

// ============================================================================
// Individual type matchers
// ============================================================================

/// Matcher for Pod objects
pub struct PodMatcher;

impl Matcher for PodMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        gvk.group.is_empty() && gvk.kind == "Pod"
    }

    fn name(&self) -> &'static str {
        "Pod"
    }

    fn description(&self) -> &'static str {
        "Matches Pod objects (v1)"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "Pod",
        matcher: || Box::new(PodMatcher),
    }
}

/// Matcher for Deployment objects
pub struct DeploymentMatcher;

impl Matcher for DeploymentMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        gvk.group == "apps" && gvk.kind == "Deployment"
    }

    fn name(&self) -> &'static str {
        "Deployment"
    }

    fn description(&self) -> &'static str {
        "Matches Deployment objects (apps/*)"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "Deployment",
        matcher: || Box::new(DeploymentMatcher),
    }
}

/// Matcher for DaemonSet objects
pub struct DaemonSetMatcher;

impl Matcher for DaemonSetMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        gvk.group == "apps" && gvk.kind == "DaemonSet"
    }

    fn name(&self) -> &'static str {
        "DaemonSet"
    }

    fn description(&self) -> &'static str {
        "Matches DaemonSet objects (apps/*)"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "DaemonSet",
        matcher: || Box::new(DaemonSetMatcher),
    }
}

/// Matcher for StatefulSet objects
pub struct StatefulSetMatcher;

impl Matcher for StatefulSetMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        gvk.group == "apps" && gvk.kind == "StatefulSet"
    }

    fn name(&self) -> &'static str {
        "StatefulSet"
    }

    fn description(&self) -> &'static str {
        "Matches StatefulSet objects (apps/*)"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "StatefulSet",
        matcher: || Box::new(StatefulSetMatcher),
    }
}

/// Matcher for ReplicaSet objects
pub struct ReplicaSetMatcher;

impl Matcher for ReplicaSetMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        gvk.group == "apps" && gvk.kind == "ReplicaSet"
    }

    fn name(&self) -> &'static str {
        "ReplicaSet"
    }

    fn description(&self) -> &'static str {
        "Matches ReplicaSet objects (apps/*)"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "ReplicaSet",
        matcher: || Box::new(ReplicaSetMatcher),
    }
}

/// Matcher for Service objects
pub struct ServiceMatcher;

impl Matcher for ServiceMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        gvk.group.is_empty() && gvk.kind == "Service"
    }

    fn name(&self) -> &'static str {
        "Service"
    }

    fn description(&self) -> &'static str {
        "Matches Service objects (v1)"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "Service",
        matcher: || Box::new(ServiceMatcher),
    }
}

/// Matcher for Job objects
pub struct JobMatcher;

impl Matcher for JobMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        gvk.group == "batch" && gvk.kind == "Job"
    }

    fn name(&self) -> &'static str {
        "Job"
    }

    fn description(&self) -> &'static str {
        "Matches Job objects (batch/*)"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "Job",
        matcher: || Box::new(JobMatcher),
    }
}

/// Matcher for CronJob objects
pub struct CronJobMatcher;

impl Matcher for CronJobMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        gvk.group == "batch" && gvk.kind == "CronJob"
    }

    fn name(&self) -> &'static str {
        "CronJob"
    }

    fn description(&self) -> &'static str {
        "Matches CronJob objects (batch/*)"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "CronJob",
        matcher: || Box::new(CronJobMatcher),
    }
}

/// Matcher for Namespace objects
pub struct NamespaceMatcher;

impl Matcher for NamespaceMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        gvk.group.is_empty() && gvk.kind == "Namespace"
    }

    fn name(&self) -> &'static str {
        "Namespace"
    }

    fn description(&self) -> &'static str {
        "Matches Namespace objects (v1)"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "Namespace",
        matcher: || Box::new(NamespaceMatcher),
    }
}

/// Matcher for ServiceAccount objects
pub struct ServiceAccountMatcher;

impl Matcher for ServiceAccountMatcher {
    fn matches(&self, gvk: &GroupVersionKind) -> bool {
        gvk.group.is_empty() && gvk.kind == "ServiceAccount"
    }

    fn name(&self) -> &'static str {
        "ServiceAccount"
    }

    fn description(&self) -> &'static str {
        "Matches ServiceAccount objects (v1)"
    }
}

inventory::submit! {
    ObjectKindRegistration {
        name: "ServiceAccount",
        matcher: || Box::new(ServiceAccountMatcher),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_any_matcher() {
        let matcher = AnyMatcher;

        // Should match anything
        assert!(matcher.matches(&GroupVersionKind::new("", "v1", "Pod")));
        assert!(matcher.matches(&GroupVersionKind::new("apps", "v1", "Deployment")));
        assert!(matcher.matches(&GroupVersionKind::new("custom.io", "v1", "Custom")));
    }

    #[test]
    fn test_deployment_like_matcher() {
        let matcher = DeploymentLikeMatcher;

        // Should match workload types
        assert!(matcher.matches(&GroupVersionKind::new("apps", "v1", "Deployment")));
        assert!(matcher.matches(&GroupVersionKind::new("apps", "v1", "DaemonSet")));
        assert!(matcher.matches(&GroupVersionKind::new("apps", "v1", "StatefulSet")));
        assert!(matcher.matches(&GroupVersionKind::new("apps", "v1", "ReplicaSet")));
        assert!(matcher.matches(&GroupVersionKind::new("", "v1", "Pod")));
        assert!(matcher.matches(&GroupVersionKind::new("", "v1", "ReplicationController")));
        assert!(matcher.matches(&GroupVersionKind::new("batch", "v1", "Job")));
        assert!(matcher.matches(&GroupVersionKind::new("batch", "v1", "CronJob")));

        // Should not match other types
        assert!(!matcher.matches(&GroupVersionKind::new("", "v1", "Service")));
        assert!(!matcher.matches(&GroupVersionKind::new("", "v1", "ConfigMap")));
    }

    #[test]
    fn test_pod_matcher() {
        let matcher = PodMatcher;

        assert!(matcher.matches(&GroupVersionKind::new("", "v1", "Pod")));
        assert!(!matcher.matches(&GroupVersionKind::new("apps", "v1", "Deployment")));
        assert!(!matcher.matches(&GroupVersionKind::new("", "v1", "Service")));
    }

    #[test]
    fn test_deployment_matcher() {
        let matcher = DeploymentMatcher;

        assert!(matcher.matches(&GroupVersionKind::new("apps", "v1", "Deployment")));
        assert!(!matcher.matches(&GroupVersionKind::new("apps", "v1", "StatefulSet")));
        assert!(!matcher.matches(&GroupVersionKind::new("", "v1", "Pod")));
    }

    #[test]
    fn test_service_matcher() {
        let matcher = ServiceMatcher;

        assert!(matcher.matches(&GroupVersionKind::new("", "v1", "Service")));
        assert!(!matcher.matches(&GroupVersionKind::new("", "v1", "Pod")));
        assert!(!matcher.matches(&GroupVersionKind::new("apps", "v1", "Deployment")));
    }

    #[test]
    fn test_job_matcher() {
        let matcher = JobMatcher;

        assert!(matcher.matches(&GroupVersionKind::new("batch", "v1", "Job")));
        assert!(!matcher.matches(&GroupVersionKind::new("batch", "v1", "CronJob")));
        assert!(!matcher.matches(&GroupVersionKind::new("", "v1", "Pod")));
    }

    #[test]
    fn test_cronjob_matcher() {
        let matcher = CronJobMatcher;

        assert!(matcher.matches(&GroupVersionKind::new("batch", "v1", "CronJob")));
        assert!(matcher.matches(&GroupVersionKind::new("batch", "v1beta1", "CronJob")));
        assert!(!matcher.matches(&GroupVersionKind::new("batch", "v1", "Job")));
    }
}
