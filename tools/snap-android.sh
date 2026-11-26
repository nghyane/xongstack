#!/usr/bin/env bash
# Android screenshots on the JVM (Robolectric native graphics + Roborazzi; no emulator, no
# Rust library): every scenario of TodoListScreenshotTest, light and dark, copied to
# target/snapshots-android/<name>-<light|dark>.png. Phone 411x891dp at xhdpi: 1dp = 2px.
#   tools/snap-android.sh             # all scenarios
#   tools/snap-android.sh rename      # one scenario, both themes
# Needs the SDK (scripts/setup-android-sdk.sh). Then OPEN the PNGs at real size.
set -euo pipefail
cd "$(dirname "$0")/.."
export ANDROID_HOME="${ANDROID_HOME:-/opt/android-sdk}"
if [ ! -d "$ANDROID_HOME/platforms/android-36" ]; then
  echo "No Android SDK at $ANDROID_HOME: run scripts/setup-android-sdk.sh" >&2
  exit 1
fi

test="*.TodoListScreenshotTest"
filters=(--tests "$test")
if [ $# -gt 0 ]; then
  filters=()
  for name in "$@"; do
    filters+=(--tests "$test.snapshot[$name-light]" --tests "$test.snapshot[$name-dark]")
  done
fi

out=apps/android/app/build/outputs/roborazzi
dest=target/snapshots-android
rm -rf "$out"
# --rerun: an up-to-date test task would not write the PNGs again.
(cd apps/android && ./gradlew --console=plain -q :app:testDebugUnitTest --rerun "${filters[@]}" -Proborazzi.test.record=true)

mkdir -p "$dest"
[ $# -gt 0 ] || rm -f "$dest"/*.png
cp "$out"/*.png "$dest"/
ls "$out" | sed "s|^|$dest/|"
