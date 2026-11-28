#!/usr/bin/env bash
# Builds a release APK using the official macroquad Android image (notfl3/cargo-apk),
# which bundles cargo-quad-apk, the Android SDK/NDK and a JDK.
#
#   ./scripts/build-apk.sh            # build only
#   ./scripts/build-apk.sh --install  # build, then install on a USB-connected phone via adb
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v docker >/dev/null; then
  echo "docker not found. Install Docker Desktop, or:" >&2
  echo "  brew install colima docker" >&2
  echo "  colima start --vm-type vz --vz-rosetta --mount \"$PWD:w\" --mount \"\$HOME:w\"" >&2
  exit 1
fi

docker run --rm --platform linux/amd64 \
  -v "$PWD":/root/src -w /root/src \
  -v emberfall-cargo-registry:/root/.cargo/registry \
  -v emberfall-cargo-registry:/usr/local/cargo/registry \
  -v emberfall-rustup-toolchains:/usr/local/rustup/toolchains \
  $( T="$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu"; [ -x "$T/bin/rustc" ] && echo "-v $T:/usr/local/rustup/toolchains/stable-x86_64-unknown-linux-gnu:ro" ) \
  $( [ -f "$HOME/.android/debug.keystore" ] && echo "-v $HOME/.android/debug.keystore:/root/.android/debug.keystore:ro" ) \
  notfl3/cargo-apk \
  bash scripts/apk-in-container.sh

echo "APK: dist/emberfall.apk"

if [[ "${1:-}" == "--install" ]]; then
  ADB=$(command -v adb || echo "$HOME/Library/Android/sdk/platform-tools/adb")
  "$ADB" install -r dist/emberfall.apk
fi
