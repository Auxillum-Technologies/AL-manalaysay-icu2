#!/usr/bin/env bash
# Installs every build and test tool into android/.tools (git-ignored).
# Nothing is installed outside that folder. Re-running skips finished steps.
#
# Usage: android/scripts/install-tools.sh [--emulator]
#   --emulator also installs the emulator and the API 35 and API 26 system images.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=env.sh
source "$HERE/env.sh"

WITH_EMULATOR=0
[ "${1:-}" = "--emulator" ] && WITH_EMULATOR=1

mkdir -p "$TOOLS_DIR/dl"

# Rust, with the Android and WebAssembly targets.
if [ ! -x "$CARGO_HOME/bin/rustup" ]; then
  curl -sSfL -o "$TOOLS_DIR/dl/rustup-init" \
    https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
  chmod +x "$TOOLS_DIR/dl/rustup-init"
  "$TOOLS_DIR/dl/rustup-init" -y --no-modify-path --profile minimal --default-toolchain stable
fi
rustup target add aarch64-linux-android x86_64-linux-android wasm32-unknown-unknown
command -v cargo-ndk >/dev/null || cargo install --locked cargo-ndk --version "$CARGO_NDK_VERSION"

# JDK for Gradle.
if [ ! -x "$JAVA_HOME/bin/java" ]; then
  curl -sSfL -o "$TOOLS_DIR/dl/jdk.tar.gz" \
    "https://api.adoptium.net/v3/binary/latest/$JDK_MAJOR/ga/linux/x64/jdk/hotspot/normal/eclipse"
  mkdir -p "$JAVA_HOME"
  tar -xzf "$TOOLS_DIR/dl/jdk.tar.gz" -C "$JAVA_HOME" --strip-components=1
fi

# Android command-line tools and SDK packages.
if [ ! -x "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" ]; then
  curl -sSfL -o "$TOOLS_DIR/dl/cmdline-tools.zip" \
    "https://dl.google.com/android/repository/commandlinetools-linux-${CMDLINE_TOOLS_BUILD}_latest.zip"
  rm -rf "$TOOLS_DIR/dl/cmdline-tools"
  unzip -q "$TOOLS_DIR/dl/cmdline-tools.zip" -d "$TOOLS_DIR/dl"
  mkdir -p "$ANDROID_HOME/cmdline-tools"
  mv "$TOOLS_DIR/dl/cmdline-tools" "$ANDROID_HOME/cmdline-tools/latest"
fi
# "yes" ends with SIGPIPE when sdkmanager stops reading, so pipefail is off for these lines.
set +o pipefail
yes 2>/dev/null | sdkmanager --licenses >/dev/null
yes 2>/dev/null | sdkmanager --install "platform-tools" "platforms;android-$COMPILE_SDK" \
  "build-tools;$BUILD_TOOLS_VERSION" "ndk;$NDK_VERSION"
if [ "$WITH_EMULATOR" = 1 ]; then
  yes 2>/dev/null | sdkmanager --install "emulator" \
    "system-images;android-35;google_apis_playstore;x86_64" \
    "system-images;android-26;google_apis;x86_64"
fi
set -o pipefail

echo "Tools ready in $TOOLS_DIR"
