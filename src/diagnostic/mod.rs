//! Diagnostic types for linting errors and warnings
//!
//! This module defines the types used to represent linting diagnostics
//! (errors, warnings, etc.) found during checking.

use crate::context::Object;

/// A diagnostic message from a check
///
/// This represents a single issue found by a check, such as:
/// - A security vulnerability
/// - A missing best practice
/// - A configuration error
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Human-readable message describing the issue
    pub message: String,
}

impl Diagnostic {
    /// Create a new diagnostic with the given message
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// A diagnostic with full context about the check and object
///
/// This extends Diagnostic with additional information needed for
/// reporting, including which check produced it, remediation advice,
/// and the object that triggered it.
#[derive(Debug, Clone)]
pub struct DiagnosticWithContext {
    /// The diagnostic message
    pub diagnostic: Diagnostic,

    /// Name of the check that produced this diagnostic
    pub check: String,

    /// Remediation advice for fixing the issue
    pub remediation: String,

    /// The Kubernetes object that triggered this diagnostic
    pub object: Object,
}

impl DiagnosticWithContext {
    /// Create a new diagnostic with context
    pub fn new(
        diagnostic: Diagnostic,
        check: impl Into<String>,
        remediation: impl Into<String>,
        object: Object,
    ) -> Self {
        Self {
            diagnostic,
            check: check.into(),
            remediation: remediation.into(),
            object,
        }
    }

    /// Get the diagnostic message
    pub fn message(&self) -> &str {
        &self.diagnostic.message
    }

    /// Get the check name
    pub fn check_name(&self) -> &str {
        &self.check
    }

    /// Get the remediation advice
    pub fn remediation_advice(&self) -> &str {
        &self.remediation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::ObjectMetadata;
    use crate::k8s_types::{GroupVersionKind, KubeObject, ObjectMeta};

    #[test]
    fn test_diagnostic_creation() {
        let diag = Diagnostic::new("Container is privileged");
        assert_eq!(diag.message, "Container is privileged");
    }

    #[test]
    fn test_diagnostic_with_context() {
        let diag = Diagnostic::new("Container is privileged");

        let gvk = GroupVersionKind::new("", "v1", "Pod");
        let meta = ObjectMeta::new("test-pod");
        let raw = serde_json::json!({"apiVersion": "v1", "kind": "Pod"});
        let k8s_obj = KubeObject::new(gvk, meta, raw);

        let obj_meta = ObjectMetadata::new("test.yaml", vec![]);
        let obj = Object::new(obj_meta, k8s_obj);

        let diag_ctx = DiagnosticWithContext::new(
            diag,
            "privileged-check",
            "Set securityContext.privileged to false",
            obj,
        );

        assert_eq!(diag_ctx.message(), "Container is privileged");
        assert_eq!(diag_ctx.check_name(), "privileged-check");
        assert_eq!(
            diag_ctx.remediation_advice(),
            "Set securityContext.privileged to false"
        );
    }
}
