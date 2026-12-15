#!/usr/bin/env bash
# Builds the Rust app (crates/split-app) as a static library for the Xcode
# target being built. Xcode calls this from the "Build Rust" phase; you can
# also run it by hand: PLATFORM_NAME=iphonesimulator CONFIGURATION=Debug scripts/build-rust.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"

case "${PLATFORM_NAME:-iphonesimulator}" in
  iphonesimulator) TARGET=aarch64-apple-ios-sim ;;
  iphoneos) TARGET=aarch64-apple-ios ;;
  *) echo "build-rust: unsupported platform ${PLATFORM_NAME}" >&2; exit 1 ;;
esac
PROFILE_FLAG=()
[ "${CONFIGURATION:-Debug}" = "Release" ] && PROFILE_FLAG=(--release)

# Xcode exports SDK/arch variables meant for the iOS target; Cargo's host
# build scripts must not see them.
for v in SDKROOT LIBRARY_PATH CPATH ARCHS ARCH ONLY_ACTIVE_ARCH LD_RUNPATH_SEARCH_PATHS \
         PLATFORM_DIR PLATFORM_DEVELOPER_SDK_DIR TARGETED_DEVICE_FAMILY; do unset "$v" || true; done
export IPHONEOS_DEPLOYMENT_TARGET="${GVS_IOS_MIN:-17.0}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"

# GVS_CARGO lets a machine route through a wrapper (e.g. "cargo gc").
read -r -a CARGO_CMD <<< "${GVS_CARGO:-cargo}"
cd "$ROOT"
nice -n 10 "${CARGO_CMD[@]}" build -p split-app --lib --target "$TARGET" "${PROFILE_FLAG[@]+"${PROFILE_FLAG[@]}"}"
