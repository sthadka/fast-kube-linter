//! Context types for linting
//!
//! This module defines the core types for organizing Kubernetes objects
//! during linting:
//! - Object: A parsed Kubernetes object with metadata
//! - InvalidObject: An object that failed to parse
//! - LintContext: Trait for accessing objects during linting

pub mod helm;
pub mod kustomize;
pub mod loader;
pub mod yaml_parser;

use crate::k8s_types::KubeObject;

/// Metadata about where an object came from
#[derive(Debug, Clone)]
pub struct ObjectMetadata {
    /// File path where the object was found
    pub file_path: String,

    /// Raw bytes of the object (for error reporting)
    pub raw: Vec<u8>,
}

impl ObjectMetadata {
    /// Create new object metadata
    pub fn new(file_path: impl Into<String>, raw: Vec<u8>) -> Self {
        Self {
            file_path: file_path.into(),
            raw,
        }
    }
}

/// A successfully parsed Kubernetes object
#[derive(Debug, Clone)]
pub struct Object {
    /// Metadata about where this object came from
    pub metadata: ObjectMetadata,

    /// The parsed Kubernetes object
    pub k8s_object: KubeObject,
}

impl Object {
    /// Create a new object
    pub fn new(metadata: ObjectMetadata, k8s_object: KubeObject) -> Self {
        Self {
            metadata,
            k8s_object,
        }
    }
}

/// An object that failed to parse
#[derive(Debug, Clone)]
pub struct InvalidObject {
    /// Metadata about where this object came from
    pub metadata: ObjectMetadata,

    /// The error that occurred during parsing
    pub load_err: String,
}

impl InvalidObject {
    /// Create a new invalid object
    pub fn new(metadata: ObjectMetadata, load_err: impl Into<String>) -> Self {
        Self {
            metadata,
            load_err: load_err.into(),
        }
    }
}

/// Trait for accessing objects during linting
///
/// This trait allows checks to access both valid and invalid objects
/// in the current linting context. Contexts typically group objects
/// by directory or source.
///
/// Sync + Send are required for parallel execution of checks.
pub trait LintContext: Sync + Send {
    /// Get all successfully parsed objects
    fn objects(&self) -> &[Object];

    /// Get all objects that failed to parse
    fn invalid_objects(&self) -> &[InvalidObject];
}

/// Basic implementation of LintContext
#[derive(Debug, Default)]
pub struct LintContextImpl {
    objects: Vec<Object>,
    invalid_objects: Vec<InvalidObject>,
}

impl LintContextImpl {
    /// Create a new empty context
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            invalid_objects: Vec::new(),
        }
    }

    /// Add an object to the context
    pub fn add_object(&mut self, object: Object) {
        self.objects.push(object);
    }

    /// Add an invalid object to the context
    pub fn add_invalid_object(&mut self, invalid: InvalidObject) {
        self.invalid_objects.push(invalid);
    }
}

impl LintContext for LintContextImpl {
    fn objects(&self) -> &[Object] {
        &self.objects
    }

    fn invalid_objects(&self) -> &[InvalidObject] {
        &self.invalid_objects
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::k8s_types::{GroupVersionKind, ObjectMeta};

    #[test]
    fn test_lint_context() {
        let mut ctx = LintContextImpl::new();

        // Add a valid object
        let gvk = GroupVersionKind::new("", "v1", "Pod");
        let meta = ObjectMeta::new("test-pod");
        let raw = serde_json::json!({"apiVersion": "v1", "kind": "Pod"});
        let k8s_obj = KubeObject::new(gvk, meta, raw);

        let obj_meta = ObjectMetadata::new("test.yaml", vec![]);
        ctx.add_object(Object::new(obj_meta.clone(), k8s_obj));

        assert_eq!(ctx.objects().len(), 1);
        assert_eq!(ctx.invalid_objects().len(), 0);

        // Add an invalid object
        ctx.add_invalid_object(InvalidObject::new(obj_meta, "Parse error"));

        assert_eq!(ctx.objects().len(), 1);
        assert_eq!(ctx.invalid_objects().len(), 1);
    }
}
