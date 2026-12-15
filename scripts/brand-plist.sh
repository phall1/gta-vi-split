#!/usr/bin/env bash
# Copies APP_NAME from crates/split-core/src/brand.rs into the built app's
# CFBundleDisplayName, so the name lives in exactly one file.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
NAME="$(sed -n 's/^pub const APP_NAME: &str = "\(.*\)";$/\1/p' "$ROOT/crates/split-core/src/brand.rs")"
[ -n "$NAME" ] || { echo "brand-plist: APP_NAME not found" >&2; exit 1; }
/usr/libexec/PlistBuddy -c "Set :CFBundleDisplayName $NAME" "${TARGET_BUILD_DIR}/${INFOPLIST_PATH}"
