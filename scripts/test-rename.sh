#!/usr/bin/env bash
# Proves that project.json renames the app cleanly: copies the repo, applies another identity
# (name with diacritics, new ids, new Kotlin package), then checks and tests the copy.
# Slow (cargo + Gradle); run it after changing scripts/gen-project.py or adding an identity slot.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

git ls-files -z --cached --others --exclude-standard \
  | grep -zv '^\.claude/worktrees/' \
  | xargs -0 cp --parents -t "$TMP"
# Own target dir: building the copy into ./target would overwrite this repo's binaries.
mkdir -p "$ROOT/target/rename-check"
ln -s "$ROOT/target/rename-check" "$TMP/target"
cd "$TMP"
git init -q && git add -A   # gen-project.py lists files through git
OLD=$(python3 -I -c 'import json; print(json.load(open("project.json"))["package"])')

python3 -I - <<'EOF'
import json
p = json.load(open("project.json"))
p.update(name="Ghi chú", appId="com.example.notes", package="com.example.notes")
json.dump(p, open("project.json", "w"), ensure_ascii=False, indent=2)
EOF
python3 -I scripts/gen-project.py
python3 -I scripts/gen-project.py --check

if git grep -nF -e "$OLD" -e "${OLD//.//}" -- ':!project.json'; then
  echo "FAIL: the old package is still referenced (above)"; exit 1
fi
test -d apps/android/app/src/main/kotlin/com/example/notes/app
test -d apps/android/core/src/main/kotlin/com/example/notes/core
grep -q 'NAME: &str = "Ghi chú"' apps/desktop/src/project.rs
grep -q 'CFBundleDisplayName: "Ghi chú"' apps/ios/project.yml
grep -q '<string name="app_name">Ghi chú</string>' apps/android/app/src/main/res/values/strings.xml
grep -q 'applicationId = "com.example.notes"' apps/android/app/build.gradle.kts

cargo test -q -p app_core -p app_ffi
scripts/test-kotlin-jvm.sh   # compiles the renamed Kotlin packages against fresh bindings
# With the Android SDK (scripts/setup-android-sdk.sh): the real build, where namespace = package.
export ANDROID_HOME="${ANDROID_HOME:-/opt/android-sdk}"
if [ -d "$ANDROID_HOME/platforms/android-36" ]; then
  (cd apps/android && ./gradlew --console=plain -q :app:testDebugUnitTest)
  echo "android build + unit tests OK under the new package"
else
  echo "android: skipped (no SDK at $ANDROID_HOME)"
fi
echo "rename OK"
