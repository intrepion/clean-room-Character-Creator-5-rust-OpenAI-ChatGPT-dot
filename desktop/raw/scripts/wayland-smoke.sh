#!/usr/bin/env bash
# Isolated software Wayland compositor. Never connect to the caller's desktop.
set -euo pipefail
bin=$(realpath "${1:?Pass the built Formwright desktop executable}")
d=$(mktemp -d /tmp/formwright-native-smoke.XXXXXXXX)
echo "Smoke evidence: $d"
chmod 700 "$d"
cat > "$d/sway.conf" <<'CONF'
output HEADLESS-1 resolution 1280x900
default_border pixel 0
default_floating_border pixel 0
focus_follows_mouse no
CONF
export XDG_RUNTIME_DIR="$d"
unset WAYLAND_DISPLAY DISPLAY SWAYSOCK
export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 WLR_HEADLESS_OUTPUTS=1
sway -c "$d/sway.conf" >"$d/sway.log" 2>&1 &
sw=$!
app=
cleanup() {
    if [ -n "$app" ]; then kill "$app" 2>/dev/null || true; wait "$app" 2>/dev/null || true; fi
    kill "$sw" 2>/dev/null || true
    wait "$sw" 2>/dev/null || true
}
trap cleanup EXIT
for i in $(seq 1 60); do
    socket=$(find "$d" -maxdepth 1 -type s -name 'sway-ipc.*.sock' -print -quit)
    wl=$(find "$d" -maxdepth 1 -type s -name 'wayland-*' -print -quit)
    if [ -n "$socket" ] && [ -n "$wl" ]; then break; fi
    sleep .1
done
test -n "$socket" && test -n "$wl"
export SWAYSOCK="$socket" WAYLAND_DISPLAY="${wl##*/}"
export WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 EGL_PLATFORM=wayland
window() {
    swaymsg -t get_tree | python3 -c '
import json,sys
def walk(node):
    if node.get("pid")==int(sys.argv[1]) and node.get("focused") and (node.get("name") or "").startswith("Formwright"):
        yield node
    for child in node.get("nodes",[])+node.get("floating_nodes",[]):
        yield from walk(child)
nodes=list(walk(json.load(sys.stdin)))
if len(nodes)!=1: sys.exit(1)
print(nodes[0]["name"])
' "$app"
}
launch() {
    "$bin" "$d/test.formwright" "$1" >>"$d/app.log" 2>&1 &
    app=$!
    for i in $(seq 1 100); do
        if window >"$d/current-window.txt"; then break; fi
        kill -0 "$app"
        sleep .1
    done
    window
    sleep .5
}
key() {
    window >/dev/null
    timeout 4 wtype -s 500 -k Shift_L -s 300 -P "$1" -s 180 -p "$1" -s 180
    sleep .3
}
close() {
    key Escape
    for i in $(seq 1 50); do
        if ! kill -0 "$app" 2>/dev/null; then break; fi
        sleep .1
    done
    if kill -0 "$app" 2>/dev/null; then echo 'Window failed to close' >&2; exit 1; fi
    wait "$app"
    app=
}
launch "$d/test.glb"
grim "$d/front.png"
key Right
grim "$d/orbit.png"
key equal
key 1
window | tee "$d/edited-title.txt" | grep 'Height: 100'
grim "$d/edited.png"
key z
key z
window | grep 'Height: 0'
key y
key y
window | grep 'Height: 100'
key Escape
window | grep 'Unsaved changes'
# Resize precisely the isolated, verified app window.
window >/dev/null
swaymsg "[pid=$app]" floating enable
swaymsg "[pid=$app]" resize set width 700 height 600
sleep .4
grim "$d/smaller.png"
swaymsg "[pid=$app]" resize set width 1050 height 760
sleep .4
grim "$d/larger.png"
key F5
key F6
test -s "$d/test.formwright" && test -s "$d/test.glb"
window | grep 'GLB exported'
python3 - "$d/test.formwright" <<'PY'
import struct,sys
b=open(sys.argv[1],'rb').read()
assert len(b)==44 and b[:8]==b'FWRIGHT1'
assert struct.unpack_from('<h', b,8)==(100,) and b[32]==1
PY
close
launch "$d/reopened.glb"
window | grep 'Height: 100'
grim "$d/reopened.png"
key F6
cmp "$d/test.glb" "$d/reopened.glb"
close
python3 - "$d" <<'PY'
import sys
from pathlib import Path
from PIL import Image, ImageChops
from collections import Counter
d=Path(sys.argv[1])
frames={name:Image.open(d/(name+'.png')).convert('RGB') for name in ('front','orbit','edited','reopened','smaller','larger')}
for name, frame in frames.items():
    # Original studio background and many shaded model pixels, not empty/blank.
    counts=Counter(frame.getdata())
    assert counts[(36,43,53)] > 100_000, name
    assert sum(n for (r,g,b),n in counts.items() if r>100 and r>g>b) > 5000, name
for a,b in (('front','orbit'),('orbit','edited'),('smaller','larger')):
    diff=ImageChops.difference(frames[a], frames[b])
    assert sum(pixel != (0,0,0) for pixel in diff.getdata()) > 1000, (a,b)
PY
echo "PASS: native window, orbit, morph, skin, undo/redo, dirty-close guard, resize, save, export, reopen, exact export bytes, clean close"
