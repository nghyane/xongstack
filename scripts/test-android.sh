#!/usr/bin/env bash
# Android checks that run on Linux without an emulator or the Rust library: every unit test
# of :app (Presenter tests with Molecule/Turbine; screenshot tests render without writing),
# then the screenshots (tools/snap-android.sh -> target/snapshots-android/).
# Needs the SDK: scripts/setup-android-sdk.sh. Not part of scripts/test-all.sh (yet).
set -euo pipefail
cd "$(dirname "$0")/.."
export ANDROID_HOME="${ANDROID_HOME:-/opt/android-sdk}"
if [ ! -d "$ANDROID_HOME/platforms/android-36" ]; then
  echo "No Android SDK at $ANDROID_HOME: run scripts/setup-android-sdk.sh" >&2
  exit 1
fi

(cd apps/android && ./gradlew --console=plain -q :app:testDebugUnitTest --rerun)
python3 -I - apps/android/app/build/test-results/testDebugUnitTest <<'EOF'
import pathlib, sys
import xml.etree.ElementTree as ET
for f in sorted(pathlib.Path(sys.argv[1]).glob("TEST-*.xml")):
    s = ET.parse(f).getroot().attrib
    bad = int(s["failures"]) + int(s["errors"])
    print(f"{s['name']}: {int(s['tests']) - bad - int(s['skipped'])}/{s['tests']} passed")
EOF

tools/snap-android.sh
echo "Android checks passed. Open the PNGs above (1dp = 2px)."
