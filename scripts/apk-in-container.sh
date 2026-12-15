#!/usr/bin/env bash
# Runs INSIDE the notfl3/cargo-apk image (used by build-apk.sh and CI).
# Builds for the ARM phone ABIs (+ x86_64 with EMBERFALL_APK_EMULATOR=1), then re-signs with APK Signature Scheme v1+v2+v3:
# cargo-quad-apk signs with jarsigner (v1 only), which Android 11+ rejects for
# apps targeting SDK 30+ ("App not installed / package appears to be invalid").
set -euo pipefail

TARGETS=armv7-linux-androideabi,aarch64-linux-android,i686-linux-android,x86_64-linux-android
# Toolchains are cached in a Docker volume by build-apk.sh; retry flaky downloads.
# A toolchain mounted from the host (see build-apk.sh) skips the download entirely.
for i in 1 2 3; do
  if rustc +stable --version >/dev/null 2>&1 && [ -d "$(rustc +stable --print sysroot)/lib/rustlib/aarch64-linux-android" ]; then break; fi
  rustup toolchain install stable --profile minimal --target "$TARGETS" && break
  [ $i = 3 ] && exit 1
  echo "rustup download failed, retrying..."; sleep 10
done

# 16 KB page alignment for the native library (required on Android 15+ 16 KB-page devices).
PAGE="-C link-arg=-z -C link-arg=max-page-size=16384"   # linker is ld.lld directly
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="$PAGE"
export CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="$PAGE"

# cargo-quad-apk bundles an older cargo that reads lockfile v3 only.
cp Cargo.lock /tmp/Cargo.lock.orig
cp Cargo.toml /tmp/Cargo.toml.orig
sed -i "s/^version = 4$/version = 3/" Cargo.lock
# Emulator build: add x86_64 to the phone (ARM) targets for this build only.
if [ "${EMBERFALL_APK_EMULATOR:-0}" = 1 ]; then
  sed -i 's/^build_targets = \[\(.*\)\]$/build_targets = [\1, "x86_64-linux-android"]/' Cargo.toml
fi
# Test APK: its own app id and name (installs next to the Real one, separate saves), and
# the test-build feature (every facility open, Chapter Select).
OUT=dist/emberfall.apk
if [ "${EMBERFALL_APK_TEST:-0}" = 1 ]; then
  sed -i 's/^package_name = "com.tactics.emberfall"$/package_name = "com.tactics.test.emberfall"/' Cargo.toml
  sed -i 's/^label = "Emberfall Tactics"$/label = "Emberfall Test"/' Cargo.toml
  sed -i 's/^test-build = \[\]$/test-build = []\ndefault = ["test-build"]/' Cargo.toml
  grep -q 'default = \["test-build"\]' Cargo.toml && grep -q 'com.tactics.test.emberfall' Cargo.toml || { echo "Test APK: Cargo.toml edit failed" >&2; cp /tmp/Cargo.toml.orig Cargo.toml; cp /tmp/Cargo.lock.orig Cargo.lock; exit 1; }
  OUT=dist/emberfall-test.apk
fi
status=0
cargo +stable quad-apk build --release || status=$?
cp /tmp/Cargo.lock.orig Cargo.lock
cp /tmp/Cargo.toml.orig Cargo.toml
[ $status -eq 0 ] || exit $status

APK=$(ls target/android-artifacts/release/apk/*.apk | head -1)
KS=/root/.android/debug.keystore   # created by quad-apk if not mounted from the host
SIGNER=$(ls -d "$ANDROID_HOME"/build-tools/* | tail -1)/apksigner
mkdir -p dist
"$SIGNER" sign --ks "$KS" --ks-pass pass:android --key-pass pass:android \
  --ks-key-alias androiddebugkey \
  --v1-signing-enabled true --v2-signing-enabled true --v3-signing-enabled true \
  --out "$OUT" "$APK"
"$SIGNER" verify -v "$OUT" | grep -E "Verified using v[123]"
