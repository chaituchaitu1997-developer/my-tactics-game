#!/usr/bin/env bash
# Builds the Android app with Gradle on this Mac (no Docker): the Rust game via the local
# NDK, then android/ (miniquad's Java activity, manifest, icons, signing).
#
#   ./scripts/build-gradle.sh             # Real APK  -> dist/gradle/emberfall.apk
#   ./scripts/build-gradle.sh --test      # Test APK  -> dist/gradle/emberfall-test.apk
#   ./scripts/build-gradle.sh --aab       # also the App Bundle for Google Play (.aab)
#   ./scripts/build-gradle.sh --emulator  # also x86_64, for the Android emulator
#   ./scripts/build-gradle.sh --install   # install the APK on a USB-connected phone (adb)
#
# Signing: android/keystore.properties (the Play upload key) if present, else the debug key.
set -euo pipefail
cd "$(dirname "$0")/.."
FLAVOR=real; NAME=emberfall; AAB=0; INSTALL=0
for a in "$@"; do
  case "$a" in
    --test) FLAVOR=playtest; NAME=emberfall-test ;;
    --aab) AAB=1 ;;
    --install) INSTALL=1 ;;
    --emulator) export EMBERFALL_ABIS=arm64-v8a,armeabi-v7a,x86_64 ;;
    *) echo "unknown option: $a" >&2; exit 1 ;;
  esac
done

export ANDROID_HOME=${ANDROID_HOME:-$HOME/Library/Android/sdk}
if [ -z "${JAVA_HOME:-}" ]; then
  for j in /opt/homebrew/opt/openjdk@17 /usr/local/opt/openjdk@17; do
    [ -x "$j/bin/java" ] && export JAVA_HOME="$j" && break
  done
fi
[ -n "${JAVA_HOME:-}" ] || { echo "JDK 17 not found: brew install openjdk@17" >&2; exit 1; }
echo "sdk.dir=$ANDROID_HOME" > android/local.properties

CAP=$(echo "${FLAVOR:0:1}" | tr a-z A-Z)${FLAVOR:1}
TASKS="assemble${CAP}Release"
[ $AAB = 1 ] && TASKS="$TASKS bundle${CAP}Release"
(cd android && ./gradlew --no-daemon $TASKS)

mkdir -p dist/gradle
cp "android/app/build/outputs/apk/$FLAVOR/release/app-$FLAVOR-release.apk" "dist/gradle/$NAME.apk"
echo "APK: dist/gradle/$NAME.apk"
if [ $AAB = 1 ]; then
  cp "android/app/build/outputs/bundle/${FLAVOR}Release/app-$FLAVOR-release.aab" "dist/gradle/$NAME.aab"
  echo "AAB: dist/gradle/$NAME.aab"
fi
if [ $INSTALL = 1 ]; then
  "$ANDROID_HOME/platform-tools/adb" install -r "dist/gradle/$NAME.apk"
fi
