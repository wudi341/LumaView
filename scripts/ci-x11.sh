#!/usr/bin/env bash
# Invoke under an isolated Xvfb and D-Bus session.
set -euo pipefail
cd "$(dirname "$0")/.."
binary="${1:-target/release/lumaview}"
test_root=$(mktemp -d -t lumaview-x11.XXXXXXXX)
export XDG_RUNTIME_DIR="$test_root"
wm=''
cleanup() {
    if [[ -n "${wm:-}" ]]; then
        kill "$wm" 2>/dev/null || true
        wait "$wm" 2>/dev/null || true
    fi
    # This session generates 10,000 files and large JPEGs on every run.
    rm -rf -- "$test_root"
}
trap cleanup EXIT
export XDG_CACHE_HOME="$XDG_RUNTIME_DIR/cache"
export XDG_CONFIG_HOME="$XDG_RUNTIME_DIR/config"
export XDG_STATE_HOME="$XDG_RUNTIME_DIR/state"
shopt -s nullglob
drivers=(/usr/share/vulkan/icd.d/lvp_icd*.json)
if [[ ${#drivers[@]} -gt 0 ]]; then
    export VK_DRIVER_FILES="${drivers[0]}"
fi
openbox --sm-disable >"$XDG_RUNTIME_DIR/openbox.log" 2>&1 &
wm=$!
for _ in {1..60}; do
    if xprop -root _NET_SUPPORTING_WM_CHECK | grep -q 'window id'; then break; fi
    sleep 0.1
done
kill -0 "$wm"
/usr/bin/python3 scripts/probe.py --binary "$binary" --formats
if command -v strace >/dev/null; then
    trace="$XDG_RUNTIME_DIR/network.log"
    strace -f -qq -e trace=socket,connect -o "$trace" "$binary" --check-window tests/fixtures/tiles.avif
    if grep -Eq 'socket\(AF_INET|connect\(.*sa_family=AF_INET' "$trace"; then
        echo "Unexpected IP socket or connection during local image opening" >&2
        exit 1
    fi
    echo 'No IPv4 or IPv6 sockets or connections observed during AVIF rendering.'
fi
fixtures="$XDG_RUNTIME_DIR/fixtures"
target/release/examples/measure "$fixtures"
/usr/bin/python3 scripts/bench_x11.py --binary "$binary" --fixtures "$fixtures" --runs 1 --idle 1 --dwell 0.08
/usr/bin/python3 scripts/verify_x11.py --binary "$binary" --fixtures "$fixtures" "${@:2}"
/usr/bin/python3 scripts/verify_toolbar_x11.py --binary "$binary" --fixtures "$fixtures"
/usr/bin/python3 scripts/bench_directory_x11.py --binary "$binary" --cycles 4
if [[ ${2:-} == --check-dpi ]]; then
    target/release/examples/measure "$XDG_RUNTIME_DIR/bursts" --large 8
    GPUI_X11_SCALE_FACTOR=2 /usr/bin/python3 scripts/bench_bursts_x11.py \
        --binary "$binary" --fixtures "$XDG_RUNTIME_DIR/bursts" --keys 3 --groups 2 --gap 3
fi
