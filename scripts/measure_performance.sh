#!/bin/bash
# Performance measurement script for fast-kube-linter

set -e

echo "=== fast-kube-linter Performance Measurements ==="
echo

# Binary size
echo "Binary Size:"
echo "------------"
if [ -f target/release/fast-kube-linter ]; then
    SIZE=$(ls -lh target/release/fast-kube-linter | awk '{print $5}')
    SIZE_BYTES=$(ls -l target/release/fast-kube-linter | awk '{print $5}')
    echo "Release binary: $SIZE ($SIZE_BYTES bytes)"

    # Stripped size
    cp target/release/fast-kube-linter target/release/fast-kube-linter.stripped
    strip target/release/fast-kube-linter.stripped
    SIZE_STRIPPED=$(ls -lh target/release/fast-kube-linter.stripped | awk '{print $5}')
    SIZE_STRIPPED_BYTES=$(ls -l target/release/fast-kube-linter.stripped | awk '{print $5}')
    echo "Stripped binary: $SIZE_STRIPPED ($SIZE_STRIPPED_BYTES bytes)"
    rm target/release/fast-kube-linter.stripped
else
    echo "Release binary not found. Run 'cargo build --release' first."
fi
echo

# Dependencies
echo "Dependencies:"
echo "-------------"
cargo tree --depth 1 | wc -l | xargs echo "Direct dependencies:"
cargo tree | wc -l | xargs echo "Total dependencies (including transitive):"
echo

# Compilation time
echo "Compilation Time (clean build):"
echo "--------------------------------"
cargo clean > /dev/null 2>&1
time cargo build --release 2>&1 | grep -E "(Compiling|Finished)"
echo

echo "Performance measurements complete!"
echo "For detailed benchmarks, run: cargo bench"
echo "For runtime performance comparison with Go, use hyperfine (if available)"
