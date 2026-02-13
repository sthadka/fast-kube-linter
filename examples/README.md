# Examples

This directory contains examples demonstrating fast-kube-linter capabilities.

## Current Examples

### basic_check.rs - Policy Violation Detection

Demonstrates a complete end-to-end policy check flow:

```bash
cargo run --example basic_check
```

**What it shows:**
- Parsing multi-document Kubernetes YAML
- Creating check functions for common security policies
- Detecting policy violations
- Reporting diagnostics

**Checks implemented:**
1. **Privileged Containers**: Detects containers running with `privileged: true`
2. **Read-Only Root Filesystem**: Ensures containers have `readOnlyRootFilesystem: true`
3. **No Latest Tag**: Detects use of `:latest` image tags

**Expected output:** Detects 3 policy violations in a "bad" pod.

---

### passing_check.rs - Secure Configuration

Shows a deployment that passes all security checks:

```bash
cargo run --example passing_check
```

**What it shows:**
- Secure Kubernetes deployment configuration
- All policy checks passing
- Best practices for container security

**Expected output:** All checks pass with ✅ status.

---

## What's Working at This Stage

✅ **Core Infrastructure:**
- YAML parsing (multi-document, GVK extraction, metadata)
- Hybrid object representation (typed specs + raw JSON fallback)
- Type-safe container security context access
- Check function execution
- Diagnostic reporting

✅ **Functional Policy Checks:**
- Privileged container detection
- Read-only root filesystem validation
- Image tag validation (no :latest)

❌ **Not Yet Implemented:**
- Full CLI with subcommands
- File discovery and directory walking
- Built-in check configuration (YAML)
- Check registry and configuration system
- Multiple output formats (JSON, SARIF)
- Helm/Kustomize support

---

## Running the Examples

All examples can be run with:

```bash
cargo run --example <name>
```

Or build all examples:

```bash
cargo build --examples
./target/debug/examples/basic_check
./target/debug/examples/passing_check
```

---

## Next Steps

The infrastructure is ready for:
1. Implementing the remaining check templates
2. Adding the full CLI interface
3. Building the check registry and configuration system
4. Adding file discovery for linting entire directories
