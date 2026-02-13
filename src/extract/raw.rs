//! Raw field extraction using JSON pointer
//!
//! This module provides utilities for accessing arbitrary fields in Kubernetes objects
//! using JSON pointer syntax, falling back to the raw JSON representation.

use crate::context::Object;
use serde_json::Value;

/// Extract a field from an object using JSON pointer syntax
///
/// JSON pointer format: `/path/to/field` or `path/to/field`
///
/// # Examples
///
/// ```no_run
/// use fast_kube_linter::extract::raw::raw_field;
///
/// fn check_annotations(object: &fast_kube_linter::context::Object) {
///     if let Some(annotations) = raw_field(object, "/metadata/annotations") {
///         println!("Annotations: {:?}", annotations);
///     }
/// }
/// ```
///
/// # Returns
///
/// `Some(&Value)` if the field exists, `None` otherwise.
pub fn raw_field<'a>(object: &'a Object, pointer: &str) -> Option<&'a Value> {
    // Ensure pointer starts with /
    let pointer = if pointer.starts_with('/') {
        pointer
    } else {
        &format!("/{}", pointer)
    };

    object.k8s_object.raw.pointer(pointer)
}

/// Extract a field as a string
///
/// # Returns
///
/// `Some(&str)` if the field exists and is a string, `None` otherwise.
pub fn raw_field_str<'a>(object: &'a Object, pointer: &str) -> Option<&'a str> {
    raw_field(object, pointer)?.as_str()
}

/// Extract a field as an integer
///
/// # Returns
///
/// `Some(i64)` if the field exists and is an integer, `None` otherwise.
pub fn raw_field_i64(object: &Object, pointer: &str) -> Option<i64> {
    raw_field(object, pointer)?.as_i64()
}

/// Extract a field as a boolean
///
/// # Returns
///
/// `Some(bool)` if the field exists and is a boolean, `None` otherwise.
pub fn raw_field_bool(object: &Object, pointer: &str) -> Option<bool> {
    raw_field(object, pointer)?.as_bool()
}

/// Extract a field as an object (map)
///
/// # Returns
///
/// `Some(&Map)` if the field exists and is an object, `None` otherwise.
pub fn raw_field_object<'a>(
    object: &'a Object,
    pointer: &str,
) -> Option<&'a serde_json::Map<String, Value>> {
    raw_field(object, pointer)?.as_object()
}

/// Extract a field as an array
///
/// # Returns
///
/// `Some(&Vec<Value>)` if the field exists and is an array, `None` otherwise.
pub fn raw_field_array<'a>(object: &'a Object, pointer: &str) -> Option<&'a Vec<Value>> {
    raw_field(object, pointer)?.as_array()
}

/// Check if a field exists
pub fn has_field(object: &Object, pointer: &str) -> bool {
    raw_field(object, pointer).is_some()
}

/// Get nested field value with fallback
///
/// Tries multiple pointers in order and returns the first one that exists.
///
/// # Example
///
/// ```no_run
/// use fast_kube_linter::extract::raw::raw_field_with_fallback;
///
/// fn get_name(object: &fast_kube_linter::context::Object) -> Option<&serde_json::Value> {
///     // Try pod name first, then deployment name
///     raw_field_with_fallback(object, &[
///         "/spec/template/metadata/name",
///         "/metadata/name",
///     ])
/// }
/// ```
pub fn raw_field_with_fallback<'a>(object: &'a Object, pointers: &[&str]) -> Option<&'a Value> {
    for pointer in pointers {
        if let Some(value) = raw_field(object, pointer) {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::ObjectMetadata;
    use crate::k8s_types::{GroupVersionKind, KubeObject, ObjectMeta};

    fn create_test_object() -> Object {
        let gvk = GroupVersionKind::new("apps", "v1", "Deployment");
        let meta = ObjectMeta::new("test-deployment")
            .with_namespace("default")
            .with_label("app", "nginx")
            .with_annotation("version", "1.0");

        let raw = serde_json::json!({
            "apiVersion": "apps/v1",
            "kind": "Deployment",
            "metadata": {
                "name": "test-deployment",
                "namespace": "default",
                "labels": {
                    "app": "nginx"
                },
                "annotations": {
                    "version": "1.0"
                }
            },
            "spec": {
                "replicas": 3,
                "selector": {
                    "matchLabels": {
                        "app": "nginx"
                    }
                },
                "template": {
                    "spec": {
                        "containers": [
                            {
                                "name": "nginx",
                                "image": "nginx:1.19",
                                "ports": [
                                    {
                                        "containerPort": 80
                                    }
                                ]
                            }
                        ]
                    }
                }
            }
        });

        let k8s_obj = KubeObject::new(gvk, meta, raw);
        let obj_meta = ObjectMetadata::new("test.yaml", vec![]);
        Object::new(obj_meta, k8s_obj)
    }

    #[test]
    fn test_raw_field() {
        let obj = create_test_object();

        // Test basic field access
        let name = raw_field(&obj, "/metadata/name");
        assert!(name.is_some());
        assert_eq!(name.unwrap().as_str(), Some("test-deployment"));

        // Test nested field access
        let replicas = raw_field(&obj, "/spec/replicas");
        assert!(replicas.is_some());
        assert_eq!(replicas.unwrap().as_i64(), Some(3));

        // Test non-existent field
        let missing = raw_field(&obj, "/spec/nonexistent");
        assert!(missing.is_none());
    }

    #[test]
    fn test_raw_field_str() {
        let obj = create_test_object();

        let name = raw_field_str(&obj, "/metadata/name");
        assert_eq!(name, Some("test-deployment"));

        let namespace = raw_field_str(&obj, "/metadata/namespace");
        assert_eq!(namespace, Some("default"));
    }

    #[test]
    fn test_raw_field_i64() {
        let obj = create_test_object();

        let replicas = raw_field_i64(&obj, "/spec/replicas");
        assert_eq!(replicas, Some(3));

        let port = raw_field_i64(&obj, "/spec/template/spec/containers/0/ports/0/containerPort");
        assert_eq!(port, Some(80));
    }

    #[test]
    fn test_raw_field_object() {
        let obj = create_test_object();

        let labels = raw_field_object(&obj, "/metadata/labels");
        assert!(labels.is_some());
        assert_eq!(labels.unwrap().get("app").unwrap().as_str(), Some("nginx"));
    }

    #[test]
    fn test_raw_field_array() {
        let obj = create_test_object();

        let containers = raw_field_array(&obj, "/spec/template/spec/containers");
        assert!(containers.is_some());
        assert_eq!(containers.unwrap().len(), 1);
    }

    #[test]
    fn test_has_field() {
        let obj = create_test_object();

        assert!(has_field(&obj, "/metadata/name"));
        assert!(has_field(&obj, "/spec/replicas"));
        assert!(!has_field(&obj, "/spec/nonexistent"));
    }

    #[test]
    fn test_raw_field_with_fallback() {
        let obj = create_test_object();

        // First pointer exists
        let name = raw_field_with_fallback(&obj, &["/metadata/name", "/spec/name"]);
        assert_eq!(name.unwrap().as_str(), Some("test-deployment"));

        // Second pointer exists
        let replicas = raw_field_with_fallback(&obj, &[
            "/spec/minReplicas",
            "/spec/replicas",
        ]);
        assert_eq!(replicas.unwrap().as_i64(), Some(3));

        // Neither exists
        let missing = raw_field_with_fallback(&obj, &[
            "/spec/nonexistent1",
            "/spec/nonexistent2",
        ]);
        assert!(missing.is_none());
    }

    #[test]
    fn test_pointer_without_leading_slash() {
        let obj = create_test_object();

        // Should work without leading slash
        let name = raw_field(&obj, "metadata/name");
        assert_eq!(name.unwrap().as_str(), Some("test-deployment"));
    }
}
