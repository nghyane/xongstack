#!/usr/bin/env bash
# Installs the Android SDK pieces the Gradle build needs, outside the repo (default
# /opt/android-sdk): cmdline-tools, platform android-36, build-tools. No NDK, no emulator:
# unit tests and screenshot tests (Robolectric) run on the JVM.
# Idempotent and non-interactive (accepts the SDK licences). Needs: JDK 17+, curl, unzip.
#   scripts/setup-android-sdk.sh
#   export ANDROID_HOME=/opt/android-sdk
set -euo pipefail

ANDROID_HOME="${ANDROID_HOME:-/opt/android-sdk}"
# cmdline-tools 19.0: a plain Java sdkmanager. In 23.0 (the latest) `sdkmanager` is a wrapper
# over the native `android` CLI, which sends usage metrics by default (20.0-22.0 not checked).
# Versions and checksums: https://dl.google.com/android/repository/repository2-3.xml
CMDLINE_TOOLS_ZIP=commandlinetools-linux-13114758_latest.zip
CMDLINE_TOOLS_SHA1=5fdcc763663eefb86a5b8879697aa6088b041e70
CMDLINE_TOOLS_REVISION=19.0
# compileSdk = 36; build-tools 35.0.0 = the default of AGP 8.13 (apps/android/gradle/libs.versions.toml);
# platform-tools, or AGP downloads it during the first build.
PACKAGES=("platforms;android-36" "build-tools;35.0.0" "platform-tools")

TOOLS="$ANDROID_HOME/cmdline-tools/latest"
SDKMANAGER="$TOOLS/bin/sdkmanager"
if ! grep -qx "Pkg.Revision=$CMDLINE_TOOLS_REVISION" "$TOOLS/source.properties" 2>/dev/null; then
  echo "Installing cmdline-tools into $ANDROID_HOME"
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  curl -fsSL -o "$tmp/tools.zip" "https://dl.google.com/android/repository/$CMDLINE_TOOLS_ZIP"
  echo "$CMDLINE_TOOLS_SHA1  $tmp/tools.zip" | sha1sum -c --quiet -
  unzip -q "$tmp/tools.zip" -d "$tmp"
  mkdir -p "$ANDROID_HOME/cmdline-tools"
  rm -rf "$TOOLS"
  mv "$tmp/cmdline-tools" "$TOOLS"
fi

# `yes` dies of SIGPIPE once sdkmanager stops reading; that is not a failure.
{ yes || true; } | "$SDKMANAGER" --sdk_root="$ANDROID_HOME" --licenses > /dev/null
"$SDKMANAGER" --sdk_root="$ANDROID_HOME" --install "${PACKAGES[@]}"

echo "Android SDK ready: export ANDROID_HOME=$ANDROID_HOME"
