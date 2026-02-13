//! fast-kube-linter - A fast Kubernetes YAML linter written in Rust
//!
//! This library provides the core functionality for linting Kubernetes YAML files.
//! It implements a hybrid object representation approach (see docs/adr/001-hybrid-object-representation.md)
//! combining typed specs for common checks with raw JSON fallback for flexibility.

// Module declarations will be added as they are implemented in subsequent tasks

// Phase 1 modules (Milestone 1)
// pub mod cli;
// pub mod config;
// pub mod registry;
// pub mod check;
// pub mod context;
// pub mod extract;
// pub mod object_kinds;
// pub mod templates;
// pub mod diagnostic;
// pub mod ignore;
// pub mod matcher;
pub mod k8s_types;
// pub mod builtinchecks;
