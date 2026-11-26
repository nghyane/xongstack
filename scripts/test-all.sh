#!/usr/bin/env bash
# The automated checks that run on Linux (CI or a cloud agent). They catch logic and
# interaction regressions; how the UI looks is judged by looking: python3 -I tools/snap.py.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace          # core (+ saving), ffi, ui, desktop model + key handling
scripts/test-kotlin-jvm.sh      # the Kotlin wrapper against the real Rust library
echo "All Linux checks passed."
