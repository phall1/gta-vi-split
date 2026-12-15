#!/usr/bin/env bash
# Records the paced promo flows (ios/UITests/PromoUITests.swift) straight off
# the booted simulator with `xcrun simctl io booted recordVideo`.
#   promo/record.sh  -> promo/raw/{wasted,passed}.mov
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
UDID="${GVS_SIM_UDID:-booted}"
mkdir -p "$ROOT/promo/raw"
for t in Wasted Passed; do
  xcrun simctl uninstall "$UDID" com.nophux.gtavisplit 2>/dev/null || true
  # Build + install first so the recording starts on the app, not on xcodebuild.
  nice -n 10 xcodebuild -project "$ROOT/ios/GTAVISplit.xcodeproj" -scheme GTAVISplit \
    -destination "id=$(xcrun simctl list devices booted -j | python3 -c 'import json,sys;print([d["udid"] for ds in json.load(sys.stdin)["devices"].values() for d in ds][0])')" \
    -derivedDataPath "$ROOT/build/DerivedData" -jobs 2 build-for-testing >/dev/null
  out="$ROOT/promo/raw/$(echo "$t" | tr '[:upper:]' '[:lower:]').mov"
  rm -f "$out"
  xcrun simctl io "$UDID" recordVideo --codec h264 --force "$out" &
  rec=$!
  sleep 2
  nice -n 10 xcodebuild -project "$ROOT/ios/GTAVISplit.xcodeproj" -scheme GTAVISplit \
    -destination "id=$(xcrun simctl list devices booted -j | python3 -c 'import json,sys;print([d["udid"] for ds in json.load(sys.stdin)["devices"].values() for d in ds][0])')" \
    -derivedDataPath "$ROOT/build/DerivedData" -jobs 2 test-without-building \
    -only-testing:"GTAVISplitUITests/PromoUITests/testPromo$t" 2>&1 | grep -E "Test Case|\*\* TEST" || true
  kill -INT "$rec"
  wait "$rec" || true
  echo "recorded $out"
done
