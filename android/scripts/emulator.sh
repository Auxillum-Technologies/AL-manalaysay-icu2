#!/usr/bin/env bash
# Emulators for the release checks. All files stay in android/.tools.
#
#   emulator.sh create              make the AVDs icudrip35 (API 35) and icudrip26 (API 26)
#   emulator.sh start  <avd> <port> start headless, write .tools/run/<avd>.pid, wait for boot
#   emulator.sh stop   <avd> <port> stop by adb, then by the PID from the PID file
#
# Ports: use an even port from 5554 to 5682. adb then uses device "emulator-<port>".
set -euo pipefail

ROOT="$(realpath "$(dirname "$0")/..")"
# shellcheck source=env.sh
source "$ROOT/scripts/env.sh"
RUN="$TOOLS_DIR/run"
mkdir -p "$RUN"

case "${1:-}" in
create)
    echo no | avdmanager create avd --force -n icudrip35 -d pixel_6 \
        -k "system-images;android-35;google_apis_playstore;x86_64"
    echo no | avdmanager create avd --force -n icudrip26 -d pixel \
        -k "system-images;android-26;google_apis;x86_64"
    ;;
start)
    avd="$2"; port="$3"
    adb start-server >/dev/null
    nohup emulator -avd "$avd" -port "$port" -no-window -no-audio -no-boot-anim -no-snapshot \
        -gpu swiftshader_indirect >"$RUN/$avd.log" 2>&1 &
    echo $! >"$RUN/$avd.pid"
    echo "started $avd as PID $(cat "$RUN/$avd.pid") on emulator-$port"
    adb -s "emulator-$port" wait-for-device
    until [ "$(adb -s "emulator-$port" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = "1" ]; do
        sleep 2
    done
    echo "booted: API $(adb -s "emulator-$port" shell getprop ro.build.version.sdk | tr -d '\r')"
    ;;
stop)
    avd="$2"; port="$3"
    adb -s "emulator-$port" emu kill >/dev/null 2>&1 || true
    if [ -f "$RUN/$avd.pid" ]; then
        pid="$(cat "$RUN/$avd.pid")"
        for _ in $(seq 1 30); do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
        if kill -0 "$pid" 2>/dev/null; then kill "$pid"; fi
        rm -f "$RUN/$avd.pid"
        echo "stopped $avd (PID $pid)"
    fi
    ;;
*)
    echo "usage: $0 create | start <avd> <port> | stop <avd> <port>" >&2
    exit 2
    ;;
esac
