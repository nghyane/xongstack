#!/usr/bin/env bash
# Compiles the Android Kotlin wrapper against JVM-flavoured bindings and runs a smoke test
# with the host Rust library. Needs: JDK 21, Gradle.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -p app_ffi --lib
case "$(uname -s)" in Darwin) LIB=target/debug/libapp_ffi.dylib ;; *) LIB=target/debug/libapp_ffi.so ;; esac
OUT=tests/kotlin-jvm/build/generated/uniffi
rm -rf "$OUT" && mkdir -p "$OUT"
cargo run -q -p uniffi-bindgen -- generate --library "$LIB" --language kotlin --no-format \
  --config tests/kotlin-jvm/uniffi-jvm.toml --out-dir "$OUT"
cd tests/kotlin-jvm && gradle -q run --no-daemon
