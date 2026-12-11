# Source this file to use the tools that install-tools.sh puts in android/.tools.
# It changes only environment variables of the current shell.

ANDROID_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TOOLS_DIR="$ANDROID_ROOT/.tools"

# Pinned tool versions.
CMDLINE_TOOLS_BUILD=17093898
COMPILE_SDK=36
BUILD_TOOLS_VERSION=36.0.0
NDK_VERSION=30.0.16248370 # Slint 1.19.1 needs NDK r30 or newer for its prebuilt Skia.
JDK_MAJOR=21
CARGO_NDK_VERSION=4.1.2

export RUSTUP_HOME="$TOOLS_DIR/rustup"
export CARGO_HOME="$TOOLS_DIR/cargo"
export JAVA_HOME="$TOOLS_DIR/jdk"
export ANDROID_HOME="$TOOLS_DIR/android-sdk"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/$NDK_VERSION"
export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"
export ANDROID_AVD_HOME="$TOOLS_DIR/avd"
export ANDROID_USER_HOME="$TOOLS_DIR/android-user"
export GRADLE_USER_HOME="$TOOLS_DIR/gradle"
# A private adb server port, so this build does not touch another adb server.
export ANDROID_ADB_SERVER_PORT="${ANDROID_ADB_SERVER_PORT:-5137}"
export PATH="$CARGO_HOME/bin:$JAVA_HOME/bin:$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$ANDROID_HOME/build-tools/$BUILD_TOOLS_VERSION:$PATH"
