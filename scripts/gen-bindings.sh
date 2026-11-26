#!/usr/bin/env bash
# Generates Swift + Kotlin bindings from the compiled app_ffi library (uniffi "library mode").
# Works on Linux and macOS. Output:
#   apps/ios/Generated/             AppCoreFFI.swift, AppCoreFFIFFI.h, AppCoreFFIFFI.modulemap
#   apps/android/core/src/main/kotlin/dev/starter/core/app_ffi.kt
# Usage: scripts/gen-bindings.sh [--languages swift,kotlin]
set -euo pipefail
cd "$(dirname "$0")/.."

LANGS="swift,kotlin"
[[ "${1:-}" == "--languages" ]] && LANGS="$2"

cargo build -p app_ffi --lib
case "$(uname -s)" in
  Darwin) LIB=target/debug/libapp_ffi.dylib ;;
  *)      LIB=target/debug/libapp_ffi.so ;;
esac

bindgen() { cargo run -q -p uniffi-bindgen -- generate --library "$LIB" --no-format "$@"; }

if [[ "$LANGS" == *swift* ]]; then
  rm -rf apps/ios/Generated && mkdir -p apps/ios/Generated
  bindgen --language swift --out-dir apps/ios/Generated
  echo "Swift bindings -> apps/ios/Generated"
fi
if [[ "$LANGS" == *kotlin* ]]; then
  OUT=apps/android/core/src/main/kotlin
  rm -rf "$OUT/dev/starter/core/app_ffi.kt"
  bindgen --language kotlin --out-dir "$OUT"
  echo "Kotlin bindings -> $OUT/dev/starter/core"
fi
if [[ "$LANGS" == *python* ]]; then
  mkdir -p target/bindings/python
  bindgen --language python --out-dir target/bindings/python
  cp "$LIB" target/bindings/python/
  echo "Python bindings -> target/bindings/python"
fi
