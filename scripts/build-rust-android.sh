#!/usr/bin/env bash
# Builds the game as libemberfall.so for Android with the local NDK (no Docker), via the
# android/native wrapper crate. Called by the Gradle project (android/app/build.gradle.kts).
#
#   scripts/build-rust-android.sh <real|playtest> <out-dir>
#   EMBERFALL_ABIS=arm64-v8a,armeabi-v7a,x86_64   (default: arm64-v8a,armeabi-v7a)
#
# Writes <out-dir>/<abi>/libemberfall.so. "playtest" turns on the test-build feature.
set -euo pipefail
FLAVOR=${1:?flavor: real or playtest}
OUT=${2:?output directory}
ABIS=${EMBERFALL_ABIS:-arm64-v8a,armeabi-v7a}
API=21
REPO=$(cd "$(dirname "$0")/.." && pwd)
export PATH="$HOME/.cargo/bin:$PATH"

SDK=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Library/Android/sdk}}
NDK=${ANDROID_NDK_HOME:-$(ls -d "$SDK"/ndk/* 2>/dev/null | sort -V | tail -1)}
[ -d "$NDK" ] || { echo "Android NDK not found (looked in $SDK/ndk). Install it with the SDK manager." >&2; exit 1; }
BIN=$(ls -d "$NDK"/toolchains/llvm/prebuilt/*/bin | head -1)

FEATURES=""
[ "$FLAVOR" = playtest ] && FEATURES="--features test-build"
case "$FLAVOR" in real|playtest) ;; *) echo "unknown flavor: $FLAVOR" >&2; exit 1;; esac

# 16 KB page alignment for the 64-bit libraries (required on Android 15+ 16 KB-page devices).
PAGE="-C link-arg=-Wl,-z,max-page-size=16384"

rm -rf "$OUT"
for ABI in ${ABIS//,/ }; do
  case "$ABI" in
    arm64-v8a)   T=aarch64-linux-android;   CC=aarch64-linux-android$API-clang;    FLAGS="$PAGE" ;;
    armeabi-v7a) T=armv7-linux-androideabi; CC=armv7a-linux-androideabi$API-clang; FLAGS="" ;;
    x86_64)      T=x86_64-linux-android;    CC=x86_64-linux-android$API-clang;     FLAGS="$PAGE" ;;
    x86)         T=i686-linux-android;      CC=i686-linux-android$API-clang;       FLAGS="" ;;
    *) echo "unknown ABI: $ABI" >&2; exit 1 ;;
  esac
  if ! rustup target list --installed | grep -qx "$T"; then
    echo "Rust target $T is missing. Install it once with: rustup target add $T" >&2; exit 1
  fi
  V=$(echo "$T" | tr 'a-z-' 'A-Z_')
  export "CARGO_TARGET_${V}_LINKER=$BIN/$CC"
  export "CARGO_TARGET_${V}_RUSTFLAGS=$FLAGS"
  export "CC_${T//-/_}=$BIN/$CC" "AR_${T//-/_}=$BIN/llvm-ar"
  echo "== Rust: $FLAVOR $ABI ($T)"
  (cd "$REPO/android/native" && cargo build --release --target "$T" $FEATURES \
      --target-dir "$REPO/target/gradle-android/$FLAVOR")
  mkdir -p "$OUT/$ABI"
  cp "$REPO/target/gradle-android/$FLAVOR/$T/release/libemberfall.so" "$OUT/$ABI/libemberfall.so"
done
