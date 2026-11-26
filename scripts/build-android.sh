#!/usr/bin/env bash
# Builds libapp_ffi.so for each Android ABI into apps/android/core/src/main/jniLibs and
# regenerates the Kotlin bindings.
#
#   scripts/build-android.sh            # release (mobile-release profile)
#   scripts/build-android.sh --debug    # fast debug build, arm64 + x86_64 only
#
# One-time setup:
#   cargo install cargo-ndk
#   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
#   export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/<version>
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME (e.g. \$ANDROID_HOME/ndk/28.2.13676358)}"

PROFILE=mobile-release
ABIS=(-t arm64-v8a -t armeabi-v7a -t x86_64)
if [[ "${1:-}" == "--debug" ]]; then PROFILE=dev; ABIS=(-t arm64-v8a -t x86_64); fi

JNI=apps/android/core/src/main/jniLibs
rm -rf "$JNI"
# NOTE: `--release` would ignore our custom profile; pass --profile explicitly.
cargo ndk "${ABIS[@]}" --platform 26 -o "$JNI" \
  rustc -p app_ffi --lib --crate-type cdylib --profile "$PROFILE"

scripts/gen-bindings.sh --languages kotlin
echo "Built $JNI"
echo "Next: cd apps/android && ./gradlew :app:installDebug"
