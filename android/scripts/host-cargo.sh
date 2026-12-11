#!/usr/bin/env bash
# Runs cargo for the host (the desktop build of the app and the tests), with the
# fontconfig headers from install-tools.sh --host. Example:
#   android/scripts/host-cargo.sh test --workspace
set -euo pipefail

ROOT="$(realpath "$(dirname "$0")/..")"
# shellcheck source=env.sh
source "$ROOT/scripts/env.sh"
export PKG_CONFIG_PATH="$HOST_DEPS/usr/lib/x86_64-linux-gnu/pkgconfig"
export PKG_CONFIG_SYSROOT_DIR="$HOST_DEPS"
sub="$1"
shift
# The manifest path goes right after the subcommand, so arguments after "--" stay intact.
exec cargo "$sub" --manifest-path "$ROOT/Cargo.toml" "$@"
