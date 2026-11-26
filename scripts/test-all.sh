#!/usr/bin/env bash
# Everything that runs on a Linux machine (CI or a cloud agent):
# Rust tests, FFI smoke tests (Python + Kotlin/JVM), desktop build.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 -I scripts/check-contrast.py >/dev/null || python3 -I scripts/check-contrast.py
python3 -I scripts/gen-tokens.py --check
python3 -I scripts/check-edges.py
python3 -I scripts/check-reference.py
python3 -I scripts/check-fonts.py >/dev/null || python3 -I scripts/check-fonts.py
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test
scripts/gen-bindings.sh --languages python && python3 -I tests/ffi_smoke.py
scripts/test-kotlin-jvm.sh
cargo test -p app_desktop   # also builds the desktop app
echo "All Linux checks passed."
