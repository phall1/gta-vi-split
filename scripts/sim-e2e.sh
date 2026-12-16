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
  mkdir -p "$OUT/$t"; rm -f "${OUT:?}/${t:?}"/*  # last run's attachments
  xcrun xcresulttool export attachments --path "$OUT/$t.xcresult" --output-path "$OUT/$t" >/dev/null 2>&1 || true
done
# The five Shortcuts actions, run in the app against a fresh log (Debug build).
APP="$(find "$ROOT/build/DerivedData/Build/Products" -maxdepth 2 -name GTAVISplit.app -path '*Debug-iphonesimulator*' | head -1)"
xcrun simctl uninstall "$UDID" "$BUNDLE" 2>/dev/null || true
xcrun simctl install "$UDID" "$APP"
xcrun simctl launch --console-pty --terminate-running-process "$UDID" "$BUNDLE" -GVSIntentSmoke 2>&1 | tr -d '\r' | grep '^INTENT' | tee "$OUT/intents.txt" | cut -c1-160
OKS="$(grep -c '^INTENT [a-z_]* OK' "$OUT/intents.txt" || true)"
echo "SHORTCUTS ACTIONS OK: $OKS/6"
xcrun simctl shutdown "$UDID"
[ "$OKS" = 6 ] || exit 1
