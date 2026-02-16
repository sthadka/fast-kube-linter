#!/bin/bash
# Compare fast-kube-linter (Rust) with kube-linter (Go) using hyperfine

set -e

echo "=== Performance Comparison: fast-kube-linter (Rust) vs kube-linter (Go) ==="
echo

# Check if hyperfine is installed
if ! command -v hyperfine &> /dev/null; then
    echo "Error: hyperfine is not installed"
    echo "Install with: brew install hyperfine (macOS) or cargo install hyperfine"
    exit 1
fi

# Check if kube-linter is installed
if ! command -v kube-linter &> /dev/null; then
    echo "Warning: kube-linter (Go version) not found"
    echo "Install with: brew install kube-linter (macOS) or go install golang.stackrox.io/kube-linter/cmd/kube-linter@latest"
    echo
    echo "Skipping comparison..."
    exit 0
fi

# Check if fast-kube-linter is built
if [ ! -f target/release/fast-kube-linter ]; then
    echo "Building fast-kube-linter..."
    cargo build --release
fi

# Create test corpus
CORPUS_DIR="/tmp/kube-linter-perf-test"
echo "Creating test corpus in $CORPUS_DIR..."
rm -rf "$CORPUS_DIR"
mkdir -p "$CORPUS_DIR"

# Generate varying file counts for comprehensive testing
for size in 10 50 100 500; do
    SIZE_DIR="$CORPUS_DIR/${size}-files"
    mkdir -p "$SIZE_DIR"

    for i in $(seq 1 $size); do
        cat > "$SIZE_DIR/deployment-$i.yaml" <<EOF
apiVersion: apps/v1
kind: Deployment
metadata:
  name: nginx-deployment-$i
  namespace: default
spec:
  replicas: 3
  selector:
    matchLabels:
      app: nginx-$i
  template:
    metadata:
      labels:
        app: nginx-$i
    spec:
      serviceAccountName: nginx-sa
      priorityClassName: high-priority
      nodeSelector:
        environment: production
      containers:
      - name: nginx
        image: nginx:1.19
        resources:
          requests:
            memory: "64Mi"
            cpu: "250m"
          limits:
            memory: "128Mi"
            cpu: "500m"
        securityContext:
          readOnlyRootFilesystem: true
          runAsNonRoot: true
        livenessProbe:
          httpGet:
            path: /healthz
            port: 8080
        readinessProbe:
          httpGet:
            path: /ready
            port: 8080
EOF
    done

    echo "  Created $size files in $SIZE_DIR"
done

echo
echo "Running benchmarks..."
echo

# Run comparisons for each corpus size
for size in 10 50 100 500; do
    SIZE_DIR="$CORPUS_DIR/${size}-files"
    echo "=== Benchmark: $size files ==="

    hyperfine --warmup 3 --runs 10 \
        --export-markdown "/tmp/bench-${size}.md" \
        --export-json "/tmp/bench-${size}.json" \
        "target/release/fast-kube-linter lint $SIZE_DIR" \
        "kube-linter lint $SIZE_DIR" || true

    echo
done

# Combine results
echo "=== Summary ==="
echo
for size in 10 50 100 500; do
    if [ -f "/tmp/bench-${size}.md" ]; then
        echo "Results for $size files:"
        cat "/tmp/bench-${size}.md"
        echo
    fi
done

# Cleanup
echo "Cleaning up test corpus..."
rm -rf "$CORPUS_DIR"
rm -f /tmp/bench-*.md /tmp/bench-*.json

echo
echo "Comparison complete!"
echo
echo "Key metrics compared:"
echo "  - Wall-clock time (mean, min, max)"
echo "  - Relative speedup"
echo "  - Statistical significance"
echo
echo "For memory profiling, use:"
echo "  /usr/bin/time -l target/release/fast-kube-linter lint <path>"
echo "  /usr/bin/time -l kube-linter lint <path>"
