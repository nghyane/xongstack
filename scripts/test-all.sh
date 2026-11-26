#!/usr/bin/env bash
# Everything that runs on a Linux machine (CI or a cloud agent).
# Visual review is separate: python3 -I tools/snap.py (needs Xvfb).
set -euo pipefail
cd "$(dirname "$0")/.."
python3 -I scripts/check-design.py
python3 -I scripts/gen-project.py --check   # name + ids applied everywhere
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace          # core, ffi, ui, desktop model + scenarios
scripts/gen-bindings.sh --languages python && python3 -I tests/ffi_smoke.py
scripts/test-kotlin-jvm.sh
echo "All Linux checks passed."
