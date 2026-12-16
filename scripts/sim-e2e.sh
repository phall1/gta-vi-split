#!/usr/bin/env bash
# HealthKit end-to-end on the iOS simulator (XCUITest): each scenario runs
# against a fresh install so the system Health sheet appears.
#   scripts/sim-e2e.sh [simulator-name] [os]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SIM="${1:-iPhone 17 Pro}"; OS="${2:-26.2}"
BUNDLE=com.nophux.gtavisplit
UDID="$(xcrun simctl list devices available -j | python3 -c "import json,sys;print(next(d['udid'] for r,ds in json.load(sys.stdin)['devices'].items() if r.endswith('${OS//./-}') for d in ds if d['name']=='$SIM'))")"
xcrun simctl boot "$UDID" 2>/dev/null || true
xcrun simctl bootstatus "$UDID" -b >/dev/null
OUT="$ROOT/build/e2e"; mkdir -p "$OUT"
for t in testColdLaunchToALoggedSetIsOneTap testFinishingASessionWritesAWorkoutAndReadsItBack testDenyingHealthKeepsTheGymWorking; do
  xcrun simctl uninstall "$UDID" "$BUNDLE" 2>/dev/null || true
  rm -rf "$OUT/$t.xcresult"
  nice -n 10 xcodebuild -project "$ROOT/ios/GTAVISplit.xcodeproj" -scheme GTAVISplit \
    -destination "id=$UDID" -derivedDataPath "$ROOT/build/DerivedData" -jobs 2 \
    -test-timeouts-enabled YES -maximum-test-execution-time-allowance 180 \
    -resultBundlePath "$OUT/$t.xcresult" test \
    -only-testing:"GTAVISplitUITests/HealthKitFlowUITests/$t" 2>&1 | grep -E "error:|Test Case|TAPS FROM|\*\* TEST" || true
  mkdir -p "$OUT/$t"
  xcrun xcresulttool export attachments --path "$OUT/$t.xcresult" --output-path "$OUT/$t" >/dev/null 2>&1 || true
done
