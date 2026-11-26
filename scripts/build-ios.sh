#!/usr/bin/env bash
# Builds the Rust core as apps/ios/Frameworks/AppCoreFFIFFI.xcframework and regenerates
# the Swift bindings. macOS + Xcode only.
#
#   scripts/build-ios.sh            # release (mobile-release profile, LTO, small)
#   scripts/build-ios.sh --debug    # fast debug build (simulator + device)
#
# One-time setup:
#   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
#   brew install xcodegen
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -s)" == "Darwin" ]] || { echo "build-ios.sh needs macOS + Xcode"; exit 1; }

PROFILE=mobile-release; DIR=mobile-release
if [[ "${1:-}" == "--debug" ]]; then PROFILE=dev; DIR=debug; fi
export IPHONEOS_DEPLOYMENT_TARGET=17.0

TARGETS=(aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios)
for t in "${TARGETS[@]}"; do
  # `cargo rustc --crate-type staticlib`: building only the staticlib keeps LTO enabled
  # (Cargo silently disables LTO when `lib` is built in the same invocation).
  cargo rustc -p app_ffi --lib --crate-type staticlib --profile "$PROFILE" --target "$t"
done

scripts/gen-bindings.sh --languages swift

WORK=target/ios; rm -rf "$WORK" && mkdir -p "$WORK/headers" "$WORK/sim"
cp apps/ios/Generated/AppCoreFFIFFI.h "$WORK/headers/"
cp apps/ios/Generated/AppCoreFFIFFI.modulemap "$WORK/headers/module.modulemap"

lipo -create \
  "target/aarch64-apple-ios-sim/$DIR/libapp_ffi.a" \
  "target/x86_64-apple-ios/$DIR/libapp_ffi.a" \
  -output "$WORK/sim/libapp_ffi.a"

# Cargo's `strip` does not apply to static libraries; strip debug symbols ourselves.
if [[ "$PROFILE" != "dev" ]]; then
  strip -S -x "target/aarch64-apple-ios/$DIR/libapp_ffi.a" "$WORK/sim/libapp_ffi.a" 2>/dev/null || true
fi

OUT=apps/ios/Frameworks/AppCoreFFIFFI.xcframework
rm -rf "$OUT" && mkdir -p apps/ios/Frameworks
xcodebuild -create-xcframework \
  -library "target/aarch64-apple-ios/$DIR/libapp_ffi.a" -headers "$WORK/headers" \
  -library "$WORK/sim/libapp_ffi.a" -headers "$WORK/headers" \
  -output "$OUT"

echo "Built $OUT"
echo "Next: cd apps/ios && xcodegen generate && open TodoApp.xcodeproj"
