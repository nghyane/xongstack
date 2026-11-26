#!/usr/bin/env bash
# Proves scripts/new-screen.py produces a screen that compiles, passes lint + tests and renders:
# generates one in a copy of the repo, then builds, tests and screenshots it.
# Slow the first time (own target dir); run it after changing new-screen.py or app.rs markers.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

git ls-files -z --cached --others --exclude-standard \
  | grep -zv '^\.claude/worktrees/' \
  | xargs -0 cp --parents -t "$TMP"
# Own target dir: building the copy into ./target would overwrite this repo's binaries.
OUT="$ROOT/target/new-screen-check"
mkdir -p "$OUT"
ln -s "$OUT" "$TMP/target"
cd "$TMP"
git init -q && git add -A

python3 -I scripts/new-screen.py settings "Cài đặt"
cargo fmt --all
cargo clippy -q -p app_desktop --all-targets -- -D warnings
cargo test -q -p app_desktop
cargo build -q -p app_desktop   # tests do not build the app binary
target/debug/app_desktop --list > list.txt
grep -q '^settings-empty ' list.txt
python3 -I tools/snap.py --no-build --out "$OUT/snapshots" settings settings-empty
echo "new-screen OK; screenshots in $OUT/snapshots"
