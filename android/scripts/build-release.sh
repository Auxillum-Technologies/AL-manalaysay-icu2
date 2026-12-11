#!/usr/bin/env bash
# Builds the ICU Drip release: the Rust library for arm64-v8a (phones) and x86_64
# (emulator), then the Android App Bundle (.aab) for Google Play and an installable .apk.
#
# Signing: set ICUDRIP_KEYSTORE, ICUDRIP_KEYSTORE_PASSWORD, ICUDRIP_KEY_ALIAS and
# ICUDRIP_KEY_PASSWORD (see android/README.md). Without them the outputs are unsigned.
set -euo pipefail

ROOT="$(realpath "$(dirname "$0")/..")"
# shellcheck source=env.sh
source "$ROOT/scripts/env.sh"

JNI_DIR="$ROOT/platform/app/src/main/jniLibs"
rm -rf "$JNI_DIR"
# cargo-ndk reads the workspace from the current folder.
(cd "$ROOT" && cargo ndk -t arm64-v8a -t x86_64 -P 26 -o "$JNI_DIR" build --release --lib -p icudrip-app)

"$ROOT/platform/gradlew" -p "$ROOT/platform" --no-daemon --console=plain bundleRelease assembleRelease

OUT="$ROOT/platform/app/build/outputs"
AAB="$OUT/bundle/release/app-release.aab"
APK="$(ls "$OUT"/apk/release/*.apk | head -1)"
echo
echo "App Bundle: $AAB ($(stat -c %s "$AAB") bytes)"
echo "APK:        $APK ($(stat -c %s "$APK") bytes)"
if [ -n "${ICUDRIP_KEYSTORE:-}" ]; then
    "$ANDROID_HOME/build-tools/$BUILD_TOOLS_VERSION/apksigner" verify --print-certs "$APK" | head -3
else
    echo "Not signed: ICUDRIP_KEYSTORE is not set."
fi
