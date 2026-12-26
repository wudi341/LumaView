#!/usr/bin/env bash
# Invoke under an isolated Xvfb and D-Bus session.
set -euo pipefail
cd "$(dirname "$0")/.."
binary="${1:-target/release/lumaview}"
export XDG_RUNTIME_DIR
XDG_RUNTIME_DIR=$(mktemp -d)
export XDG_CACHE_HOME="$XDG_RUNTIME_DIR/cache"
shopt -s nullglob
drivers=(/usr/share/vulkan/icd.d/lvp_icd*.json)
if [[ ${#drivers[@]} -gt 0 ]]; then
    export VK_DRIVER_FILES="${drivers[0]}"
fi
openbox --sm-disable >"$XDG_RUNTIME_DIR/openbox.log" 2>&1 &
wm=$!
trap 'kill "$wm" 2>/dev/null || true' EXIT
for _ in {1..60}; do
    if xprop -root _NET_SUPPORTING_WM_CHECK | grep -q 'window id'; then break; fi
    sleep 0.1
done
kill -0 "$wm"
/usr/bin/python3 scripts/probe.py --binary "$binary"
fixtures="$XDG_RUNTIME_DIR/fixtures"
target/release/examples/measure "$fixtures"
/usr/bin/python3 scripts/bench_x11.py --binary "$binary" --fixtures "$fixtures" --runs 1 --idle 1 --dwell 0.08
/usr/bin/python3 scripts/verify_x11.py --binary "$binary" --fixtures "$fixtures"
