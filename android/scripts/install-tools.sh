#!/usr/bin/env bash
# Installs every build and test tool into android/.tools (git-ignored).
# Nothing is installed outside that folder. Re-running skips finished steps.
#
# Usage: android/scripts/install-tools.sh [--emulator] [--host]
#   --emulator also installs the emulator and the API 35 and API 26 system images.
#   --host     also unpacks the fontconfig and freetype headers for the desktop build of the app
#              (Debian or Ubuntu host; uses apt-get download, so no root is necessary).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=env.sh
source "$HERE/env.sh"

WITH_EMULATOR=0
WITH_HOST=0
for arg in "$@"; do
  case "$arg" in
    --emulator) WITH_EMULATOR=1 ;;
    --host) WITH_HOST=1 ;;
    *) echo "unknown option: $arg" >&2; exit 2 ;;
  esac
done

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

# Headers for the desktop build (scripts/host-cargo.sh). The libraries come from the host;
# only the development files are unpacked here, and their .so links point to the host files.
if [ "$WITH_HOST" = 1 ] && [ ! -e "$HOST_DEPS/usr/lib/x86_64-linux-gnu/pkgconfig/fontconfig.pc" ]; then
  mkdir -p "$TOOLS_DIR/hostdeps/deb" "$HOST_DEPS"
  ( cd "$TOOLS_DIR/hostdeps/deb" && apt-get download libfontconfig-dev libfreetype-dev libpng-dev zlib1g-dev )
  for deb in "$TOOLS_DIR"/hostdeps/deb/*.deb; do dpkg-deb -x "$deb" "$HOST_DEPS"; done
  lib="$HOST_DEPS/usr/lib/x86_64-linux-gnu"
  ln -sf /usr/lib/x86_64-linux-gnu/libfontconfig.so.1 "$lib/libfontconfig.so"
  ln -sf /usr/lib/x86_64-linux-gnu/libfreetype.so.6 "$lib/libfreetype.so"
  ln -sf /usr/lib/x86_64-linux-gnu/libpng16.so.16 "$lib/libpng16.so"
  ln -sf /usr/lib/x86_64-linux-gnu/libz.so.1 "$lib/libz.so"
fi

echo "Tools ready in $TOOLS_DIR"
