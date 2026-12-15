#!/usr/bin/env bash
# Builds the Rust app (crates/split-app) as a static library for the Xcode
# target being built. Xcode calls this from the "Build Rust" phase; you can
# also run it by hand: PLATFORM_NAME=iphonesimulator CONFIGURATION=Debug scripts/build-rust.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"

case "${PLATFORM_NAME:-iphonesimulator}" in
  iphonesimulator) TARGET=aarch64-apple-ios-sim ;;
  iphoneos) TARGET=aarch64-apple-ios ;;
  *) echo "build-rust: unsupported platform ${PLATFORM_NAME}" >&2; exit 1 ;;
esac
PROFILE_FLAG=()
[ "${CONFIGURATION:-Debug}" = "Release" ] && PROFILE_FLAG=(--release)

# Xcode exports hundreds of SDK/arch/compiler variables meant for its own
# target. Cargo and cc-rs (host build scripts, C code compiled for iOS) must
# see a plain shell environment instead, exactly as in a terminal.
read -r -a CARGO_CMD <<< "${GVS_CARGO:-cargo}"
cd "$ROOT"
exec env -i HOME="$HOME" USER="${USER:-}" PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin" TMPDIR="${TMPDIR:-/tmp}" \
  ${RUSTUP_HOME:+RUSTUP_HOME="$RUSTUP_HOME"} ${CARGO_HOME:+CARGO_HOME="$CARGO_HOME"} \
  ${CARGO_TARGET_DIR:+CARGO_TARGET_DIR="$CARGO_TARGET_DIR"} \
  IPHONEOS_DEPLOYMENT_TARGET="${GVS_IOS_MIN:-17.0}" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" \
  nice -n 10 "${CARGO_CMD[@]}" build -p split-app --lib --target "$TARGET" "${PROFILE_FLAG[@]+"${PROFILE_FLAG[@]}"}"
