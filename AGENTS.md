# Agent Context: fast-kube-linter

This document provides context for AI agents (like Claude Code) working on this project.

## Project Overview

**fast-kube-linter** is a high-performance Kubernetes YAML linter written in Rust. It's a port of the Go-based kube-linter with significant performance improvements through Rust's zero-cost abstractions and efficient parallelization.

### Key Statistics

- **Language**: Rust (Edition 2021)
- **Binary Size**: 5.0 MB (4.0 MB stripped)
- **Performance**: ~3x faster than kube-linter
- **Tests**: 166 library tests, all passing
- **Built-in Checks**: 27 checks covering security, reliability, and best practices
- **Templates**: 60+ registered check templates

## Project Structure

```
fast-kube-linter/
├── src/
│   ├── main.rs                 # CLI entry point
│   ├── lib.rs                  # Library root
│   ├── builtinchecks.rs        # Built-in check definitions
│   ├── check.rs                # Check and template types
│   ├── diagnostic.rs           # Diagnostic types
│   ├── ignore.rs               # Ignore annotation handling
│   ├── k8s_types.rs            # Kubernetes object types
│   ├── registry.rs             # Check registry
│   ├── run.rs                  # Lint execution engine (parallel)
│   ├── cli/                    # CLI modules
│   │   ├── mod.rs
│   │   ├── lint.rs             # Lint command
│   │   ├── checks.rs           # Checks list command
│   │   ├── templates.rs        # Templates list command
│   │   └── output/             # Output formatters
│   │       ├── mod.rs
│   │       ├── plain.rs        # Plain text formatter
│   │       ├── json.rs         # JSON formatter
│   │       └── sarif.rs        # SARIF formatter
│   ├── config/                 # Configuration system
│   │   ├── mod.rs
│   │   ├── check.rs            # Check configuration types
│   │   └── resolver.rs         # Config resolution logic
│   ├── context/                # Linting context
│   │   ├── mod.rs
│   │   ├── loader.rs           # File loading and discovery
│   │   ├── yaml_parser.rs      # YAML parsing
│   │   ├── helm.rs             # Helm chart rendering
│   │   └── kustomize.rs        # Kustomize rendering
│   └── templates/              # Check templates (60+ files)
│       ├── mod.rs              # Template registration
│       ├── util.rs             # Shared utilities
│       ├── extract.rs          # Object extraction helpers
│       ├── latest_tag.rs       # Example: latest tag check
│       └── ...                 # Many more templates
├── benches/
│   └── lint_benchmarks.rs      # Performance benchmarks
├── docs/
│   ├── adr/                    # Architecture Decision Records
│   │   └── ADR-001-hybrid-object-model.md
│   └── PERFORMANCE.md          # Performance documentation
└── scripts/
    ├── measure_performance.sh  # Binary size metrics
    └── compare_with_go.sh      # Hyperfine comparison
```

## Key Architectural Decisions

### ADR-001: Hybrid Object Model

**Decision**: Use a hybrid typed/untyped object representation.

**Rationale**:
- Typed access for common fields (containers, security context, metadata)
- Raw JSON fallback for template-specific fields
- Avoids redundant parsing and maintains flexibility

**Implementation**:
```rust
pub struct KubeObject {
    pub gvk: GroupVersionKind,
    pub metadata: ObjectMeta,
    pub raw: serde_json::Value,        // Raw JSON for fallback
    pub typed: Option<TypedSpec>,       // Typed for common access
}
```

See: `src/k8s_types.rs` and `docs/adr/ADR-001-hybrid-object-model.md`

### Parallel Execution

**Strategy**: Object-level parallelism with context isolation.

**Implementation**:
- Contexts iterate sequentially (preserves cross-object check semantics)
- Objects within each context parallelize with rayon's `par_iter()`
- Work-stealing scheduler for optimal CPU utilization
- Atomic counters for thread-safe statistics

See: `src/run.rs`

### Template System

**Design**: Inventory-based registration with parameterization.

**Pattern**:
```rust
use inventory;

pub fn my_check_template() -> Template {
    Template {
        name: "my-check",
        instantiate: |params| { /* ... */ },
        parse_params: |raw| { /* ... */ },
    }
}

inventory::submit! {
    crate::register_template!(my_check_template)
}
```

See: `src/templates/` and `src/check.rs`

## Development Workflow

### Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run linter
./target/release/fast-kube-linter lint <path>
```

### Testing

```bash
# All tests
cargo test

# Library tests only
cargo test --lib

# Specific module
cargo test templates::latest_tag

# With output
cargo test -- --nocapture
```

### Benchmarking

```bash
# Run all benchmarks
cargo bench

# Specific benchmark
cargo bench -- yaml_parsing

# Quick test mode
cargo bench -- --test
```

## Common Tasks

### Adding a New Check

1. **Create template file**: `src/templates/my_check.rs`
2. **Implement template**:
   ```rust
   use inventory;

   pub fn my_check_template() -> Template {
       Template {
           name: "my-check",
           instantiate: |params| {
               Box::new(move |ctx, obj| {
                   // Check logic here
                   vec![] // Return diagnostics
               })
           },
           parse_params: |raw| Ok(()),
       }
   }

   inventory::submit! {
       crate::register_template!(my_check_template)
   }
   ```
3. **Register in mod.rs**: Add `pub mod my_check;`
4. **Add to builtinchecks.rs**: Include in `get_builtin_checks()`
5. **Test**: Add tests to the template file

### Adding a New Output Format

1. **Create formatter**: `src/cli/output/my_format.rs`
2. **Implement `OutputFormatter` trait**
3. **Register in `cli/output/mod.rs`**: Add to `get_formatter()`
4. **Add CLI enum**: Update `OutputFormat` enum

### Debugging Tips

- Use `--verbose` flag for detailed output
- Check `object.k8s_object.raw` for full JSON when typed field is missing
- Use `eprintln!()` for debug output (won't affect test assertions)
- Run single test: `cargo test test_name -- --nocapture`

## Dependencies

### Core Dependencies

- **clap**: CLI argument parsing
- **serde/serde_json/serde_yaml**: Serialization
- **yaml-rust2**: Multi-document YAML parsing
- **anyhow**: Error handling
- **rayon**: Parallelization
- **inventory**: Compile-time registration

### Dev Dependencies

- **criterion**: Benchmarking
- **tempfile**: Temporary files in tests

## Code Patterns

### Template Pattern (Most Common)

```rust
// For container-based checks
templates::util::per_container_check(obj, |container| {
    if condition {
        Some(Diagnostic::new("message"))
    } else {
        None
    }
})

// For pod-based checks
if let Some(pod_spec) = templates::extract::pod_spec(obj) {
    if pod_spec.host_network {
        return vec![Diagnostic::new("Should not use host network")];
    }
}
```

### Cross-Object Checks

```rust
pub fn instantiate(_params: serde_json::Value) -> Result<CheckFn> {
    Ok(Box::new(move |ctx: &dyn LintContext, _obj: &Object| {
        // Access all objects in context
        for obj in ctx.objects() {
            // Check relationships between objects
        }
        vec![] // Return diagnostics
    }))
}
```

### JSON Pointer Access

For fields not in TypedSpec:
```rust
if let Some(value) = object.k8s_object.raw.pointer("/spec/some/nested/field") {
    // Use value
}
```

## Testing Patterns

### Unit Test Pattern

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_my_check() {
        let template = my_check_template();
        let check_fn = (template.instantiate)(serde_json::json!({})).unwrap();

        // Create test object
        let obj = create_test_object();
        let ctx = LintContextImpl::new();

        // Run check
        let diagnostics = check_fn(&ctx, &obj);

        // Assert
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("expected text"));
    }
}
```

## Performance Considerations

### Hot Paths (Profiling Results)

1. **YAML parsing** (25-30% of time)
   - Already optimized with yaml-rust2
   - Streaming multi-document parsing

2. **Check execution** (40-50% of time)
   - Parallelized with rayon
   - Zero-cost abstractions

3. **File I/O** (15-20% of time)
   - Optimized with efficient file walking
   - Glob-based exclusion

### Optimization Guidelines

- Use `&str` instead of `String` where possible
- Avoid cloning in hot paths
- Use static dispatch (no `dyn Trait` in hot paths)
- Leverage rayon for parallelism
- Profile before optimizing: `cargo flamegraph`

## Compatibility Notes

### kube-linter Compatibility

- **Check names**: Identical to kube-linter
- **Template names**: Identical to kube-linter
- **Configuration format**: Compatible YAML
- **Output formats**: JSON and SARIF compatible
- **Ignore annotations**: Same annotation format

### Migration from kube-linter

Users can migrate by:
1. Replacing binary: `kube-linter` → `fast-kube-linter`
2. Keeping configuration: `.kube-linter.yaml` works as-is
3. Same CLI commands: `lint`, `checks list`, etc.

## Known Limitations

1. **sorted-keys template**: Placeholder only (requires raw YAML line numbers)
2. **Helm**: Requires `helm` binary in PATH
3. **Kustomize**: Requires `kustomize` or `kubectl` in PATH
4. **Custom checks**: Only template-based (no plugin system yet)

## Future Work (Roadmap)

From README.md roadmap:
- Additional built-in checks (targeting 50+)
- Native Helm rendering (no helm binary)
- Watch mode for continuous linting
- LSP server for IDE integration
- Plugin system for custom modules
- Incremental linting

## Troubleshooting

### Common Issues

**Issue**: "no method named 'is_none' found for enum 'serde_json::Value'"
- **Solution**: Use `is_null()` instead of `is_none()` for JSON values

**Issue**: Trait `LintContext` not in scope
- **Solution**: Add `use crate::context::LintContext;` in test modules

**Issue**: Type mismatch with file paths
- **Solution**: `file_path.to_string()` for String, `file_path.display()` for Display

**Issue**: Parallel iteration fails
- **Solution**: Ensure types implement `Sync + Send`

## Version Information

- **Current Version**: 0.1.0
- **Rust Edition**: 2021
- **MSRV**: 1.70 (not officially tested, but likely works)

## Development Guidelines

### Code Style

- Follow Rust conventions (rustfmt)
- Keep functions focused and small
- Comprehensive documentation for public APIs
- Tests alongside implementation

### Commit Messages

Use Conventional Commits format:
```
feat: add new check for pod security
fix: correct YAML parsing for multi-doc files
docs: update architecture decision records
test: add tests for Helm rendering
```

### Before Committing

1. Run tests: `cargo test`
2. Run linter: `cargo clippy`
3. Format code: `cargo fmt`
4. Update documentation if needed

## Contact & Support

For AI agents working on this codebase:
- Check `docs/adr/` for architectural decisions
- Review `PERFORMANCE.md` for optimization context
- Consult test files for usage examples
- Follow existing code patterns for consistency

Last Updated: 2026-02-16
