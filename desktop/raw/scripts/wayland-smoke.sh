#!/usr/bin/env bash
# Isolated software Wayland compositor. Never connect to the caller's desktop.
set -euo pipefail
bin=$(realpath "${1:?Pass the built Formwright desktop executable}")
panel_mode=${2:-keyboard}
[[ "$panel_mode" == keyboard || "$panel_mode" == panel ]]
d=$(mktemp -d /tmp/formwright-native-smoke.XXXXXXXX)
echo "Smoke evidence: $d"
chmod 700 "$d"
if [[ "$panel_mode" == panel ]]; then
    protocol=${FORMWRIGHT_WLR_PROTOCOL_XML:-$(find "${CARGO_HOME:-$HOME/.cargo}/registry/src" -path '*/wayland-protocols-wlr-0.3.12/wlr-protocols/unstable/wlr-virtual-pointer-unstable-v1.xml' -print -quit)}
    test -f "$protocol"
    wayland-scanner client-header "$protocol" "$d/pointer.h"
    wayland-scanner private-code "$protocol" "$d/pointer.c"
    cc -std=c11 -O2 -Wall -Wextra -Werror -I"$d" "$(dirname "$0")/isolated-click.c" "$d/pointer.c" $(pkg-config --cflags --libs wayland-client) -o "$d/click"
fi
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
    "$bin" "${2:-$d/test.formwright}" "$1" >>"$d/app.log" 2>&1 &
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
click() {
    window >/dev/null
    read -r x y < <(swaymsg -t get_tree | python3 -c '
import sys,json
def walk(n):
    if n.get("pid")==int(sys.argv[1]) and n.get("focused"): yield n
    for c in n.get("nodes",[])+n.get("floating_nodes",[]): yield from walk(c)
n,=walk(json.load(sys.stdin))
r=n["rect"];v=n["window_rect"];w=v["width"];h=v["height"]
scale=min(h/760,w/480,3)
x=r["x"]+v["x"]+w-224*scale+float(sys.argv[2])*scale
y=r["y"]+v["y"]+float(sys.argv[3])*scale
print(round(x),round(y))
' "$app" "$1" "$2")
    "$d/click" "$x" "$y"
    sleep .4
}
shape_click() {
    local x="$1" index="$2"
    local y
    y=$(python3 - "$index" <<'SHAPE'
import sys
print(67.+(int(sys.argv[1])+.5)*min(16.,300./25))
SHAPE
)
    click "$x" "$y"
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
# A separate new document exercises the fifth style without changing any
# of the established native fixtures or their expected legacy bytes.
launch "$d/coiled.glb" "$d/coiled.formwright"
grim "$d/coiled-neutral.png"
for _ in 1 2 3 4; do
    if [[ "$panel_mode" == panel ]]; then click 150 510; else key 4; fi
done
grim "$d/coiled.png"
key F5
key F6
key F7
python3 - "$d/coiled.formwright" <<'COILED'
from pathlib import Path
import sys
b=Path(sys.argv[1]).read_bytes()
assert len(b)==123 and b[:8]==b'FWRIGHTL' and b[60]==4
COILED
close
launch "$d/coiled-reopened.glb" "$d/coiled.formwright"
grim "$d/coiled-reopened.png"
key F6
cmp "$d/coiled.glb" "$d/coiled-reopened.glb"
close
# A separate new document exercises the sixth style without changing any
# of the established native fixtures or their expected legacy bytes.
launch "$d/bob.glb" "$d/bob.formwright"
grim "$d/bob-neutral.png"
for _ in 1 2 3 4 5; do
    if [[ "$panel_mode" == panel ]]; then click 150 510; else key 4; fi
done
grim "$d/bob.png"
key F5
key F6
key F7
python3 - "$d/bob.formwright" <<'BOB'
from pathlib import Path
import sys
b=Path(sys.argv[1]).read_bytes()
assert len(b)==123 and b[:8]==b'FWRIGHTM' and b[60]==5
BOB
close
launch "$d/bob-reopened.glb" "$d/bob.formwright"
grim "$d/bob-reopened.png"
key F6
cmp "$d/bob.glb" "$d/bob-reopened.glb"
close
launch "$d/test.glb"
grim "$d/front.png"
key F2
window | grep "RIG MM S348 H172 A422 L816"

# Lighting is a camera-only change; switch three modes on the same model.
for light in soft raking studio; do
    if [[ "$panel_mode" == panel ]]; then click 108 714; else key s; fi
    grim "$d/light-$light.png"
done
# Missing or corrupt reload is non-destructive; a saved external change
# is loaded only when clean and its GPU mesh is prepared before swapping.
if [[ "$panel_mode" == panel ]]; then click 191 441; else key F12; fi
window | grep 'Reload failed'
key F5
cp "$d/test.formwright" "$d/reload-original.formwright"
python3 - "$d/test.formwright" <<'RELOAD'
from pathlib import Path
import struct,sys
p=Path(sys.argv[1])
b=bytearray(p.read_bytes())
assert len(b)==44 and b[:8]==b'FWRIGHT1'
struct.pack_into('<h',b,8,200)
h=0xcbf29ce484222325
for n in b[:-8]:
    h=((h^n)*0x100000001b3)&0xffffffffffffffff
b[-8:]=h.to_bytes(8,'little')
p.write_bytes(b)
RELOAD
cp "$d/test.formwright" "$d/reload-external.formwright"
if [[ "$panel_mode" == panel ]]; then click 191 441; else key F12; fi
window | grep 'Height: 200' | grep 'Reloaded saved project'
grim "$d/reload-external.png"
key equal
window | grep 'Height: 300'
if [[ "$panel_mode" == panel ]]; then click 191 441; else key F12; fi
window | grep 'Height: 300' | grep 'Unsaved changes: save or undo before reloading'
cmp "$d/test.formwright" "$d/reload-external.formwright"
grim "$d/reload-blocked.png"
# Recovery must preserve the competing saved file and the active edit.
printf 'existing recovery' >"$d/test.recovery-1.formwright"
if [[ "$panel_mode" == panel ]]; then click 86 441; else key F4; fi
window | grep 'Height: 300' | grep 'Recovery saved: .*test.recovery-2.formwright'
cmp "$d/test.formwright" "$d/reload-external.formwright"
python3 - "$d" <<'RECOVERY'
from pathlib import Path
import sys,struct
d=Path(sys.argv[1])
assert (d/'test.recovery-1.formwright').read_bytes()==b'existing recovery'
b=(d/'test.recovery-2.formwright').read_bytes()
assert len(b)==44 and b[:8]==b'FWRIGHT1' and struct.unpack_from('<h',b,8)==(300,)
h=0xcbf29ce484222325
for n in b[:-8]:
    h=((h^n)*0x100000001b3)&0xffffffffffffffff
assert b[-8:]==h.to_bytes(8,'little')
RECOVERY
grim "$d/recovery-copy.png"
key z
window | grep 'Height: 200'
cp "$d/reload-original.formwright" "$d/test.formwright"
if [[ "$panel_mode" == panel ]]; then click 191 441; else key F12; fi
window | grep 'Height: 0' | grep 'Reloaded saved project'
grim "$d/reload-restored.png"
cmp "$d/test.formwright" "$d/reload-original.formwright"
if [[ "$panel_mode" == panel ]]; then click 180 714; else key o; fi
grim "$d/orthographic.png"
for angle in left back right front; do
    if [[ "$panel_mode" == panel ]]; then click 110 750; else key v; fi
    grim "$d/angle-$angle.png"
done
key Up
if [[ "$panel_mode" == panel ]]; then click 110 750; else key v; fi
grim "$d/angle-free-reset.png"
if [[ "$panel_mode" == panel ]]; then click 180 714; else key o; fi
grim "$d/perspective-return.png"
if [[ "$panel_mode" == panel ]]; then click 200 20; else key h; fi
grim "$d/face.png"
# The appended signed jaw field can be reached through existing controls.
if [[ "$panel_mode" == panel ]]; then
    for _ in $(seq 1 10); do shape_click 206 20; done
else
    for _ in $(seq 1 20); do key Tab; done
    for _ in $(seq 1 10); do key equal; done
fi
window | grep 'JawOpening: 1000'
grim "$d/jaw-open.png"
key F5
cp "$d/test.formwright" "$d/jaw-v13.formwright"
python3 - "$d/test.formwright" <<'JAW'
import sys,struct
b=open(sys.argv[1],'rb').read();assert len(b)==103 and b[:8]==b'FWRIGHTD' and struct.unpack_from('<h',b,48)==(1000,)
JAW
for _ in $(seq 1 10); do key z; done
grim "$d/jaw-undo.png"
key F5
python3 - "$d/test.formwright" <<'JAW'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
JAW
# The appended lid closure is a separate signed expression field.
if [[ "$panel_mode" == panel ]]; then
    for _ in $(seq 1 10); do shape_click 206 21; done
else
    key Tab
    for _ in $(seq 1 10); do key equal; done
fi
window | grep 'LidClosure: 1000'
grim "$d/blink.png"
key F5
cp "$d/test.formwright" "$d/blink-v15.formwright"
python3 - "$d/test.formwright" <<'BLINK'
import sys,struct
b=open(sys.argv[1],'rb').read();assert len(b)==109 and b[:8]==b'FWRIGHTF' and struct.unpack_from('<h',b,50)==(1000,)
BLINK
for _ in $(seq 1 10); do key z; done
grim "$d/blink-undo.png"
key F5
python3 - "$d/test.formwright" <<'BLINK'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
BLINK
# The appended neck control edits girth without changing head proportions.
if [[ "$panel_mode" == panel ]]; then
    for _ in $(seq 1 10); do shape_click 206 22; done
else
    key Tab
    for _ in $(seq 1 10); do key equal; done
fi
window | grep 'NeckWidth: 1000'
grim "$d/neck-width.png"
key F5
cp "$d/test.formwright" "$d/neck-v16.formwright"
python3 - "$d/test.formwright" <<'NECK'
import sys,struct
b=open(sys.argv[1],'rb').read();assert len(b)==111 and b[:8]==b'FWRIGHTG' and struct.unpack_from('<h',b,52)==(1000,)
NECK
for _ in $(seq 1 10); do key z; done
grim "$d/neck-undo.png"
key F5
python3 - "$d/test.formwright" <<'NECK'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
NECK
# Upper arm girth is independent; switch to the body framing to see it.
if [[ "$panel_mode" == panel ]]; then click 160 20; else key b; fi
grim "$d/girth-before.png"
if [[ "$panel_mode" == panel ]]; then
    for _ in $(seq 1 10); do shape_click 206 23; done
else
    key Tab
    for _ in $(seq 1 10); do key equal; done
fi
window | grep 'UpperArmGirth: 1000'
grim "$d/girth.png"
key F5
cp "$d/test.formwright" "$d/girth-v17.formwright"
python3 - "$d/test.formwright" <<'GIRTH'
import sys,struct
b=open(sys.argv[1],'rb').read();assert len(b)==113 and b[:8]==b'FWRIGHTH' and struct.unpack_from('<h',b,54)==(1000,)
GIRTH
for _ in $(seq 1 10); do key z; done
grim "$d/girth-undo.png"
key F5
python3 - "$d/test.formwright" <<'GIRTH'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
GIRTH
# Thigh girth changes the lower body without changing the neutral save.
grim "$d/thigh-before.png"
if [[ "$panel_mode" == panel ]]; then
    for _ in $(seq 1 10); do shape_click 206 24; done
else
    key Tab
    for _ in $(seq 1 10); do key equal; done
fi
window | grep 'ThighGirth: 1000'
grim "$d/thigh.png"
key F5
cp "$d/test.formwright" "$d/thigh-v20.formwright"
python3 - "$d/test.formwright" <<'THIGH'
import sys,struct
b=open(sys.argv[1],'rb').read();assert len(b)==123 and b[:8]==b'FWRIGHTK' and struct.unpack_from('<h',b,56)==(1000,)
THIGH
for _ in $(seq 1 10); do key z; done
grim "$d/thigh-undo.png"
key F5
python3 - "$d/test.formwright" <<'THIGH'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
THIGH
if [[ "$panel_mode" == panel ]]; then click 200 20; else key h; fi
# Previous pose page wraps to presets; returning restores the full panel,
# with identical camera and saved project bytes and no shape/pose edit.
cp "$d/test.formwright" "$d/pose-page-before.formwright"
grim "$d/pose-page-before.png"
if [[ "$panel_mode" == panel ]]; then click 19 540; else key bracketleft; fi
grim "$d/pose-page-previous.png"
if [[ "$panel_mode" == panel ]]; then click 70 540; else key bracketright; fi
grim "$d/pose-page-return.png"
key F5
cmp "$d/pose-page-before.formwright" "$d/test.formwright"
# Fifth pose page controls eye gaze and forearm twist; undo restores neutral.
for _ in 1 2 3 4; do
    if [[ "$panel_mode" == panel ]]; then click 70 540; else key p; fi
done
if [[ "$panel_mode" == panel ]]; then click 206 558; click 206 582; else key 5; key 6; fi
grim "$d/eye-gaze.png"
key F5
cp "$d/test.formwright" "$d/gaze-v14.formwright"
python3 - "$d/test.formwright" <<'GAZE'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==107 and b[:8]==b'FWRIGHTE'
GAZE
key z
key z
grim "$d/eye-gaze-undo.png"
key F5
python3 - "$d/test.formwright" <<'GAZE'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
GAZE
if [[ "$panel_mode" == panel ]]; then click 90 20; else key j; fi
grim "$d/twist-neutral.png"
for _ in 1 2 3 4; do
    if [[ "$panel_mode" == panel ]]; then click 206 606; else key 7; fi
done
if [[ "$panel_mode" == panel ]]; then click 168 630; else key 8; fi
grim "$d/twist-posed.png"
key F5
cp "$d/test.formwright" "$d/twist-v18.formwright"
python3 - "$d/test.formwright" "$panel_mode" <<'TWIST'
import sys,struct
b=open(sys.argv[1],'rb').read();assert len(b)==117 and b[:8]==b'FWRIGHTI'
assert struct.unpack_from('<hh',b,len(b)-12)==(600,-150 if sys.argv[2]=='panel' else 150)
TWIST
if [[ "$panel_mode" == panel ]]; then click 190 540; else key n; fi
grim "$d/twist-reset.png"
key F5
python3 - "$d/test.formwright" <<'TWIST'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
TWIST
# Sixth page opens the stance without changing the other articulation lanes.
if [[ "$panel_mode" == panel ]]; then click 70 540; click 160 20; else key p; key b; fi
grim "$d/hip-neutral.png"
if [[ "$panel_mode" == panel ]]; then click 178 20; else key d; fi
grim "$d/legs-neutral.png"
if [[ "$panel_mode" == panel ]]; then click 160 20; else key b; fi

for _ in 1 2 3; do
    if [[ "$panel_mode" == panel ]]; then click 206 558; click 206 582; else key 5; key 6; fi
done
grim "$d/hip-spread.png"
if [[ "$panel_mode" == panel ]]; then click 178 20; else key d; fi
grim "$d/legs-posed.png"
if [[ "$panel_mode" == panel ]]; then click 160 20; else key b; fi

key F5
cp "$d/test.formwright" "$d/hip-v19.formwright"
python3 - "$d/test.formwright" <<'HIP'
import sys,struct
b=open(sys.argv[1],'rb').read();assert len(b)==121 and b[:8]==b'FWRIGHTJ'
assert struct.unpack_from('<hh',b,len(b)-12)==(450,450)
HIP
if [[ "$panel_mode" == panel ]]; then click 190 540; else key n; fi
grim "$d/hip-reset.png"
if [[ "$panel_mode" == panel ]]; then click 178 20; else key d; fi
grim "$d/legs-reset.png"
if [[ "$panel_mode" == panel ]]; then click 160 20; else key b; fi

key F5
python3 - "$d/test.formwright" <<'HIP'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
HIP
# Head pitch is the third field on the existing hip/head page.
if [[ "$panel_mode" == panel ]]; then click 200 20; else key h; fi
grim "$d/head-pitch-neutral.png"
if [[ "$panel_mode" == panel ]]; then click 206 606; click 206 606; else key 7; key 7; fi
grim "$d/head-pitch.png"
key F5
cp "$d/test.formwright" "$d/head-pitch-v23.formwright"
python3 - "$d/test.formwright" <<'HEADPITCH'
import sys,struct
b=open(sys.argv[1],'rb').read();assert len(b)==125 and b[:8]==b'FWRIGHTN';assert struct.unpack_from('<h',b,115)==(300,)
HEADPITCH
[[ ! -e "$d/test.glb" && ! -e "$d/test.rigged.glb" ]]
key F6
mv "$d/test.glb" "$d/head-pitch.glb"
key F7
mv "$d/test.rigged.glb" "$d/head-pitch-rigged.glb"
key z; key z; key F5
grim "$d/head-pitch-reset.png"
python3 - "$d/test.formwright" <<'NEUTRALHEAD'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
NEUTRALHEAD
# Head roll is the fourth field on the existing hip/head page.
grim "$d/head-roll-neutral.png"
if [[ "$panel_mode" == panel ]]; then click 206 630; click 206 630; else key 8; key 8; fi
grim "$d/head-roll.png"
key F5
cp "$d/test.formwright" "$d/head-roll-v24.formwright"
python3 - "$d/test.formwright" <<'HEADROLL'
import sys,struct
b=open(sys.argv[1],'rb').read();assert len(b)==127 and b[:8]==b'FWRIGHTO';assert struct.unpack_from('<h',b,117)==(250,)
HEADROLL
[[ ! -e "$d/test.glb" && ! -e "$d/test.rigged.glb" ]]
key F6
mv "$d/test.glb" "$d/head-roll.glb"
key F7
mv "$d/test.rigged.glb" "$d/head-roll-rigged.glb"
key z; key z; key F5
grim "$d/head-roll-reset.png"
python3 - "$d/test.formwright" <<'NEUTRALROLL'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
NEUTRALROLL
if [[ "$panel_mode" == panel ]]; then click 160 20; else key b; fi
# Seventh page exposes original atomic pose presets on the panel and keys 5–8.
if [[ "$panel_mode" == panel ]]; then click 70 540; else key p; fi
cp "$d/test.formwright" "$d/pose-preset-neutral.formwright"
grim "$d/pose-preset-neutral.png"
if [[ "$panel_mode" == panel ]]; then click 165 599; else key 8; fi
grim "$d/pose-preset-step.png"
key F5
cp "$d/test.formwright" "$d/pose-preset-step.formwright"
python3 - "$d/pose-preset-step.formwright" <<'PRESET'
import sys,struct
b=open(sys.argv[1],'rb').read();assert b[:8]==b'FWRIGHT5' and len(b)==82
assert struct.unpack_from('<h',b,36+6*2)==(180,)
assert struct.unpack_from('<h',b,36+8*2)==(260,)
PRESET
key F6
mv "$d/test.glb" "$d/pose-preset-step.glb"
key F7
mv "$d/test.rigged.glb" "$d/pose-preset-step-rigged.glb"
key z
key F5
cmp "$d/pose-preset-neutral.formwright" "$d/test.formwright"
key y
key F5
cmp "$d/pose-preset-step.formwright" "$d/test.formwright"
if [[ "$panel_mode" == panel ]]; then click 59 565; else key 5; fi
key F5
cmp "$d/pose-preset-neutral.formwright" "$d/test.formwright"
# Expression controls share the preset page: apply atomically, undo/redo, then reset.
grim "$d/expression-neutral.png"
if [[ "$panel_mode" == panel ]]; then
    click 59 653
else
    key F3
    key F5
    cp "$d/test.formwright" "$d/expression-gentle.formwright"
    python3 - "$d/expression-gentle.formwright" <<'GENTLE'
import sys,struct
b=open(sys.argv[1],'rb').read();assert struct.unpack_from('<h',b,8+16*2)==(450,)
GENTLE
    key F3
fi
grim "$d/expression-open.png"
key F5
cp "$d/test.formwright" "$d/expression-open.formwright"
python3 - "$d/expression-open.formwright" <<'EXPR'
import sys,struct
b=open(sys.argv[1],'rb').read()
assert struct.unpack_from('<h',b,8+16*2)==(100,)
assert struct.unpack_from('<h',b,8+20*2)==(350,)
EXPR
key F6
mv "$d/test.glb" "$d/expression-open.glb"
key F7
mv "$d/test.rigged.glb" "$d/expression-open-rigged.glb"
key z
key F5
# The keyboard cycles through Gentle Smile before Open Mouth. Each is one undo.
if [[ "$panel_mode" == keyboard ]]; then
    cmp "$d/expression-gentle.formwright" "$d/test.formwright"
    key z
    key F5
fi
cmp "$d/pose-preset-neutral.formwright" "$d/test.formwright"
key y
key F5
if [[ "$panel_mode" == keyboard ]]; then
    cmp "$d/expression-gentle.formwright" "$d/test.formwright"
    key y
    key F5
fi
cmp "$d/expression-open.formwright" "$d/test.formwright"
if [[ "$panel_mode" == panel ]]; then click 59 629; else key F3; key F3; fi
key F5
cmp "$d/pose-preset-neutral.formwright" "$d/test.formwright"
# Wrap back to first joint page so the existing workflow keeps its exact controls.
if [[ "$panel_mode" == panel ]]; then click 70 540; else key p; fi
key Tab
window | grep 'Height: 0'
if [[ "$panel_mode" == panel ]]; then click 90 20; else key j; fi
grim "$d/left-hand.png"
if [[ "$panel_mode" == panel ]]; then click 124 20; else key k; fi
grim "$d/right-hand.png"
if [[ "$panel_mode" == panel ]]; then click 24 20; else key u; fi
grim "$d/left-foot.png"
if [[ "$panel_mode" == panel ]]; then click 56 20; else key i; fi
grim "$d/right-foot.png"
if [[ "$panel_mode" == panel ]]; then click 160 20; else key b; fi
grim "$d/body-return.png"
for _ in 1 2 3 4; do if [[ "$panel_mode" == panel ]]; then click 200 510; else key c; fi; done
grim "$d/hair-color.png"
key F5
python3 - "$d/test.formwright" <<'PYCODE'
import sys
b=open(sys.argv[1],'rb').read();assert b[:8]==b'FWRIGHT8' and len(b)==93 and b[46]==4
PYCODE
for _ in 1 2 3 4; do if [[ "$panel_mode" == panel ]]; then click 40 407; else key z; fi; done
key F5
python3 - "$d/test.formwright" <<'PYCODE'
import sys
b=open(sys.argv[1],'rb').read();assert b[:8]==b'FWRIGHT1' and len(b)==44
PYCODE
for _ in 1 2 3 4; do if [[ "$panel_mode" == panel ]]; then click 85 369; else key t; fi; done
grim "$d/top-color.png"
for _ in 1 2; do if [[ "$panel_mode" == panel ]]; then click 192 369; else key l; fi; done
grim "$d/garment-colors.png"
key F5
cp "$d/test.formwright" "$d/colors-v12.formwright"
python3 - "$d/test.formwright" <<'COLOR'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==101 and b[:8]==b'FWRIGHTC' and b[53:55]==bytes([4,2])
COLOR
for _ in 1 2 3 4 5 6; do if [[ "$panel_mode" == panel ]]; then click 40 407; else key z; fi; done
grim "$d/garment-colors-undo.png"
key F5
python3 - "$d/test.formwright" <<'COLOR'
import sys
b=open(sys.argv[1],'rb').read();assert len(b)==44 and b[:8]==b'FWRIGHT1'
COLOR
key Right
grim "$d/orbit.png"
if [[ "$panel_mode" == panel ]]; then
    click 40 475
else
    key Page_Up
fi
grim "$d/zoom.png"
if [[ "$panel_mode" == panel ]]; then click 150 475; else key Page_Down; fi
if [[ "$panel_mode" == panel ]]; then
    click 206 77
    click 40 369
else
    key equal
    key 1
fi
window | tee "$d/edited-title.txt" | grep 'Height: 100'
grim "$d/edited.png"
# Fine mode changes one stored unit and the toggle itself does not edit.
if [[ "$panel_mode" == panel ]]; then click 40 59; click 206 77; else key f; key equal; fi
window | grep 'Height: 101'
if [[ "$panel_mode" == panel ]]; then click 206 560; else key 5; fi
grim "$d/fine.png"
key F5
python3 - "$d/test.formwright" <<'FINE'
import struct,sys
b=open(sys.argv[1],'rb').read()
assert b[:8]==b'FWRIGHT2' and len(b)==54
assert struct.unpack_from('<h',b,8)==(101,)
assert struct.unpack_from('<h',b,36)==(1,)
FINE
cp "$d/test.formwright" "$d/fine.formwright"
key z
key z
window | grep 'Height: 100'
if [[ "$panel_mode" == panel ]]; then click 40 59; else key f; fi

if [[ "$panel_mode" != panel ]]; then
    key Home
    window | grep 'Height: 0'
    key z
    window | grep 'Height: 100'
fi
if [[ "$panel_mode" == panel ]]; then
    click 40 407
    click 40 407
else
    key z
    key z
fi
window | grep 'Height: 0'
if [[ "$panel_mode" == panel ]]; then
    click 150 407
    click 150 407
else
    key y
    key y
fi
window | grep 'Height: 100'
if [[ "$panel_mode" == panel ]]; then click 70 510; else key 3; fi
grim "$d/outfit.png"
if [[ "$panel_mode" == panel ]]; then click 70 510; else key 3; fi
grim "$d/tank.png"
if [[ "$panel_mode" == panel ]]; then click 40 407; else key z; fi
grim "$d/tank-undo.png"
if [[ "$panel_mode" == panel ]]; then click 150 510; else key 4; fi
grim "$d/hair.png"
if [[ "$panel_mode" == panel ]]; then click 206 582; else key 6; fi
grim "$d/posed.png"
if [[ "$panel_mode" == panel ]]; then click 70 540; click 206 582; else key p; key 6; fi
grim "$d/lower-pose.png"
if [[ "$panel_mode" == panel ]]; then click 70 540; click 206 558; else key p; key 5; fi
grim "$d/distal-pose.png"
if [[ "$panel_mode" == panel ]]; then click 70 540; click 206 558; else key p; key 5; fi
grim "$d/finger-pose.png"
window >"$d/before-unsaved-close-title.txt"
key Escape
for _ in $(seq 1 20); do
    window >"$d/unsaved-close-title.txt"
    if grep -q 'Unsaved changes' "$d/unsaved-close-title.txt"; then break; fi
    sleep .1
done
grep 'Unsaved changes' "$d/unsaved-close-title.txt"
# Resize precisely the isolated, verified app window.
window >/dev/null
swaymsg "[pid=$app]" floating enable
swaymsg "[pid=$app]" resize set width 700 height 600
sleep .4
grim "$d/smaller.png"
swaymsg "[pid=$app]" resize set width 1050 height 760
sleep .4
grim "$d/larger.png"
if [[ "$panel_mode" == panel ]]; then
    click 40 441
    click 150 441
else
    key F5
    key F6
fi
test -s "$d/test.formwright" && test -s "$d/test.glb"
window | grep 'GLB exported'
if [[ "$panel_mode" == panel ]]; then click 70 685; else key F7; fi
window | grep 'Rigged GLB exported'
test -s "$d/test.rigged.glb"
if [[ "$panel_mode" == panel ]]; then click 150 685; else key F11; fi
window | grep 'Expression GLB exported'
test -s "$d/test.expression.glb"
python3 - "$d/test.formwright" <<'PY'
import struct,sys
b=open(sys.argv[1],'rb').read()
assert len(b)==82 and b[:8]==b'FWRIGHT5'
assert struct.unpack_from('<h',b,66)==(150,)
assert struct.unpack_from('<h',b,56)==(150,)
assert struct.unpack_from('<h',b,48)==(150,)
assert struct.unpack_from('<h', b,38)==(150,)
assert struct.unpack_from('<h', b,8)==(100,) and b[32]==1 and b[35]==1 and b[34]==1
PY
close
launch "$d/reopened.glb"
window | grep 'Height: 100'
grim "$d/reopened.png"
if [[ "$panel_mode" == panel ]]; then click 150 441; else key F6; fi
cmp "$d/test.glb" "$d/reopened.glb"
if [[ "$panel_mode" == panel ]]; then click 70 685; else key F7; fi
cmp "$d/test.rigged.glb" "$d/reopened.rigged.glb"
if [[ "$panel_mode" == panel ]]; then click 150 685; else key F11; fi
cmp "$d/test.expression.glb" "$d/reopened.expression.glb"
# The reopened window selects Height. Cage export is explicit and non-destructive.
if [[ "$panel_mode" == panel ]]; then click 190 685; else key x; fi
window | grep 'Rest cage exported: Height'
test -s "$d/reopened.Height.cage.glb"
cp "$d/reopened.Height.cage.glb" "$d/rest-cage-first.glb"
if [[ "$panel_mode" == panel ]]; then click 190 685; else key x; fi
window | grep 'Cage export failed'
cmp "$d/rest-cage-first.glb" "$d/reopened.Height.cage.glb"

if [[ "$panel_mode" == panel ]]; then
    cp "$d/test.formwright" "$d/legacy.formwright"
    click 136 44
    click 40 441
    python3 - "$d/test.formwright" <<'PRESET'
import struct,sys
b=open(sys.argv[1],'rb').read()
assert b[:8]==b'FWRIGHT6' and len(b)==90
assert struct.unpack_from('<h',b,10)==(500,) # shoulder
assert b[40]==1 and b[42]==1 and b[43]==1 # appearance preserved
PRESET
    grim "$d/broad-preset.png"
    click 40 407
    click 40 441
    cmp "$d/legacy.formwright" "$d/test.formwright"
    for index in 12 13 14 15; do shape_click 206 "$index"; done
    click 40 441
    python3 - "$d/test.formwright" <<'PY2'
import struct,sys
b=open(sys.argv[1],'rb').read()
assert len(b)==90 and b[:8]==b'FWRIGHT6'
assert struct.unpack_from('<4h', b,32)==(100,100,100,100)
PY2
    for i in 1 2 3 4; do click 40 407; done
    click 40 441
    cmp "$d/legacy.formwright" "$d/test.formwright"
    shape_click 206 16
    click 40 441
    python3 - "$d/test.formwright" <<'SMILE'
import struct,sys
b=open(sys.argv[1],'rb').read()
assert b[:8]==b'FWRIGHT7' and len(b)==92
assert struct.unpack_from('<h',b,40)==(100,)
SMILE
    click 40 407
    click 40 441
    cmp "$d/legacy.formwright" "$d/test.formwright"
    shape_click 206 17
    click 40 441
    python3 - "$d/test.formwright" <<'LIPS'
import struct,sys
b=open(sys.argv[1],'rb').read()
assert b[:8]==b'FWRIGHT9' and len(b)==95
assert struct.unpack_from('<h',b,42)==(100,)
LIPS
    cp "$d/test.formwright" "$d/lips-before-reset.formwright"
    click 182 59
    click 40 441
    cmp "$d/legacy.formwright" "$d/test.formwright"
    click 40 407
    click 40 441
    cmp "$d/lips-before-reset.formwright" "$d/test.formwright"
    click 40 407
    click 40 441
    cmp "$d/legacy.formwright" "$d/test.formwright"
fi
cp "$d/test.formwright" "$d/ref-original.formwright"
grim "$d/ref-current.png"
if [[ "$panel_mode" == panel ]]; then click 40 750; click 206 77; else key F8; key equal; fi
grim "$d/ref-edited.png"
if [[ "$panel_mode" == panel ]]; then click 150 750; else key F9; fi
window | grep 'REFERENCE VIEW'
grim "$d/ref-preview.png"
key F5
python3 - "$d/test.formwright" <<'REF'
import struct,sys
assert struct.unpack_from('<h',open(sys.argv[1],'rb').read(),8)==(200,)
REF
key z
key F5
cmp "$d/ref-original.formwright" "$d/test.formwright"
grim "$d/ref-undo.png"
cp "$d/test.formwright" "$d/pose-original.formwright"
if [[ "$panel_mode" == panel ]]; then click 140 540; else key m; fi
grim "$d/pose-mirror.png"
key F5
cp "$d/test.formwright" "$d/pose-mirror.formwright"
if [[ "$panel_mode" == panel ]]; then click 190 540; else key n; fi
grim "$d/pose-reset.png"
key F5
python3 - "$d/pose-original.formwright" "$d/pose-mirror.formwright" "$d/test.formwright" <<'POSETOOLS'
import struct,sys
original,mirrored,reset=[open(p,'rb').read() for p in sys.argv[1:]]
assert original[:8]==mirrored[:8]==b'FWRIGHT5'
assert original[8:36]==mirrored[8:36]==reset[8:36]
assert reset[:8]==b'FWRIGHT1' and len(reset)==44
pose=list(struct.unpack('<19h', original[36:74]))
for a,b in ((1,2),(3,4),(6,7),(8,9),(10,11),(12,13),(15,16),(17,18)):
    pose[a],pose[b]=pose[b],pose[a]
for i in (0,5):pose[i]=-pose[i]
assert tuple(pose)==struct.unpack('<19h',mirrored[36:74])
POSETOOLS
key z
key z
key F5
cmp "$d/pose-original.formwright" "$d/test.formwright"
grim "$d/pose-undo.png"
# Filtered groups keep the same model, and Tab moves within visible rows.
if [[ "$panel_mode" == panel ]]; then click 112 59; click 70 157; else key g; key Tab; key Tab; key Tab; key Tab; key Tab; fi
window | grep 'LegLength: 0'
grim "$d/shape-body.png"
key Tab
window | grep 'ArmLength: 0'
key equal
window | grep 'ArmLength: 100'
key F5
python3 - "$d/test.formwright" <<'ARM'
import struct,sys
b=open(sys.argv[1],'rb').read()
assert len(b)==97 and b[:8]==b'FWRIGHTA'
assert struct.unpack_from('<h',b,44)==(100,)
ARM
key z
key F5
cmp "$d/pose-original.formwright" "$d/test.formwright"
key Tab
window | grep 'ChestDepth: 0'
key equal
window | grep 'ChestDepth: 100'
key F5
python3 - "$d/test.formwright" <<'CHEST'
import struct,sys
b=open(sys.argv[1],'rb').read()
assert len(b)==99 and b[:8]==b'FWRIGHTB'
assert struct.unpack_from('<h',b,46)==(100,)
CHEST
key z
key F5
cmp "$d/pose-original.formwright" "$d/test.formwright"
key Tab
window | grep 'NeckWidth: 0'
key Tab
window | grep 'UpperArmGirth: 0'
key Tab
window | grep 'ThighGirth: 0'
key Tab
window | grep 'Height: 100'
if [[ "$panel_mode" == panel ]]; then click 112 59; else key g; fi
window | grep 'HeadWidth: 0'
grim "$d/shape-face.png"
# Face-only starting shapes occupy the existing header in Face group.
for preset in soft angular narrow; do
    case "$preset" in
      soft) px=83; hotkey=w; expected=350;;
      angular) px=136; hotkey=e; expected=100;;
      narrow) px=189; hotkey=r; expected=-400;;
    esac
    if [[ "$panel_mode" == panel ]]; then click "$px" 44; else key "$hotkey"; fi
    window | grep "HeadWidth: $expected"
    key F5
    cp "$d/test.formwright" "$d/face-preset-$preset.formwright"
    key z
    key F5
    cmp "$d/pose-original.formwright" "$d/test.formwright"
done
# Neutral is a no-op for the structural face of this fixture.
if [[ "$panel_mode" == panel ]]; then click 30 44; else key q; fi
key F5
cmp "$d/pose-original.formwright" "$d/test.formwright"
# A hidden previous selection is replaced by the first visible field.
if [[ "$panel_mode" == panel ]]; then click 206 77; else key equal; fi
window | grep 'HeadWidth: 100'
key z
window | grep 'HeadWidth: 0'
# Body-only header/keyboard preserves the newly authored angular face.
if [[ "$panel_mode" == panel ]]; then click 136 44; else key e; fi
key F5
cmp "$d/face-preset-angular.formwright" "$d/test.formwright"
if [[ "$panel_mode" == panel ]]; then click 112 59; click 112 59; click 136 44; else key g; key g; key e; fi
key F5
cp "$d/test.formwright" "$d/body-only.formwright"
python3 - "$d/face-preset-angular.formwright" "$d/body-only.formwright" <<'BODYONLY'
import struct,sys
a,b=[open(p,'rb').read() for p in sys.argv[1:]]
assert a[:8]==b[:8]==b'FWRIGHT9' and len(a)==len(b)==95
body={0,1,2,3,10,11}
for i in range(18):
    av,bv=struct.unpack_from('<h',a,8+2*i)[0],struct.unpack_from('<h',b,8+2*i)[0]
    if i not in body: assert av==bv,(i,av,bv)
assert struct.unpack_from('<h',b,10)[0]==500
assert a[44:-8]==b[44:-8]
BODYONLY
# The current window was launched with reopened.glb, not test.glb.
# Preserve and restore its earlier exact exports so neither can be mistaken
# for the newly exported body-only fixture.
mv "$d/reopened.glb" "$d/reopened-before-body.glb"
mv "$d/reopened.rigged.glb" "$d/reopened-before-body.rigged.glb"
key F6
window | grep 'GLB exported'
test -s "$d/reopened.glb"
mv "$d/reopened.glb" "$d/body-only.glb"
key F7
window | grep 'Rigged GLB exported'
test -s "$d/reopened.rigged.glb"
mv "$d/reopened.rigged.glb" "$d/body-only-rigged.glb"
mv "$d/reopened-before-body.glb" "$d/reopened.glb"
mv "$d/reopened-before-body.rigged.glb" "$d/reopened.rigged.glb"
cmp "$d/test.glb" "$d/reopened.glb"
cmp "$d/test.rigged.glb" "$d/reopened.rigged.glb"
key z
key F5
cmp "$d/face-preset-angular.formwright" "$d/test.formwright"
key z
key F5
cmp "$d/pose-original.formwright" "$d/test.formwright"
if [[ "$panel_mode" == panel ]]; then click 112 59; click 112 59; else key g; key g; fi
key F5
cmp "$d/pose-original.formwright" "$d/test.formwright"
close
python3 - "$d" <<'PY'
import sys
from pathlib import Path
from PIL import Image, ImageChops
from collections import Counter
d=Path(sys.argv[1])
frames={name:Image.open(d/(name+'.png')).convert('RGB') for name in ('front','orbit','zoom','edited','outfit','tank','tank-undo','hair','posed','lower-pose','distal-pose','finger-pose','reopened','smaller','larger')}
for name, frame in frames.items():
    # Original studio background and many shaded model pixels, not empty/blank.
    counts=Counter(frame.getdata())
    assert counts[(36,43,53)] > 100_000, name
    assert sum(n for (r,g,b),n in counts.items() if r>100 and r>g>b) > 5000, name
# Pose-page selection changes only the overlay, and wraps both directions.
page_frames=[Image.open(d/(name+'.png')).convert('RGB') for name in ('pose-page-before','pose-page-previous','pose-page-return')]
assert page_frames[0].tobytes()==page_frames[2].tobytes()!=page_frames[1].tobytes()
assert len({f.crop((0,0,900,f.height)).tobytes() for f in page_frames})==1
# Compare viewport pixels independent of the panel status text.
w,h=frames['outfit'].size
assert frames['outfit'].crop((0,0,900,h)).tobytes()==frames['tank-undo'].crop((0,0,900,h)).tobytes()
assert frames['outfit'].crop((0,0,900,h)).tobytes()!=frames['tank'].crop((0,0,900,h)).tobytes()
frame={name:Image.open(d/(name+'.png')).convert('RGB').crop((0,0,900,h)) for name in ('front','face','body-return')}
assert frame['front'].tobytes()==frame['body-return'].tobytes()
lights={name:Image.open(d/('light-'+name+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for name in ('soft','raking','studio')}
assert lights['soft']!=lights['raking']!=lights['studio']
assert lights['studio']==frame['front'].tobytes()
coiled={name:Image.open(d/(name+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for name in ('coiled-neutral','coiled','coiled-reopened')}
assert coiled['coiled-neutral']!=coiled['coiled']
assert coiled['coiled']==coiled['coiled-reopened']
bob={name:Image.open(d/(name+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for name in ('bob-neutral','bob','bob-reopened')}
assert bob['bob-neutral']!=bob['bob']
assert bob['bob']==bob['bob-reopened']


ortho=Image.open(d/'orthographic.png').convert('RGB').crop((0,0,900,h))
perspective=Image.open(d/'perspective-return.png').convert('RGB').crop((0,0,900,h))
assert ortho.tobytes()!=frame['front'].tobytes()
assert perspective.tobytes()==frame['front'].tobytes()
angles={name:Image.open(d/('angle-'+name+'.png')).convert('RGB') for name in ('left','back','right','front','free-reset')}
view_pixels=lambda im:im.crop((0,0,900,h)).tobytes()
assert len({view_pixels(angles[name]) for name in ('left','back','right','front')})==4
assert view_pixels(angles['front'])==view_pixels(angles['free-reset'])==ortho.tobytes()
# Expect the cached panel's angle label to follow the camera as well.
angle_label=lambda im:im.crop((w-175,h-24,w-99,h-2)).tobytes()
assert len({angle_label(angles[name]) for name in ('left','back','right','front')})==4
assert angle_label(angles['front'])==angle_label(angles['free-reset'])
# The GPU overlay is cached separately: the toggle must visibly change
# its status label, not merely render the correct scene behind it.
# Exclude the separate save/reload status line below the projection button.
projection_panel={name:Image.open(d/(name+'.png')).convert('RGB').crop((w-100,h-80,w,h-45)).tobytes() for name in ('front','orthographic','perspective-return')}
assert projection_panel['front']!=projection_panel['orthographic'], "stale projection label"
assert projection_panel['front']==projection_panel['perspective-return']

assert sum(n for (r,g,b),n in Counter(ortho.getdata()).items() if r>100 and r>g>b)>5000

assert frame['front'].tobytes()!=frame['face'].tobytes()
jaw=Image.open(d/'jaw-open.png').convert('RGB').crop((0,0,900,h))
jaw_undo=Image.open(d/'jaw-undo.png').convert('RGB').crop((0,0,900,h))
assert jaw.tobytes()!=frame['face'].tobytes()
assert jaw_undo.tobytes()==frame['face'].tobytes()
gaze=Image.open(d/'eye-gaze.png').convert('RGB').crop((0,0,900,h))
gaze_undo=Image.open(d/'eye-gaze-undo.png').convert('RGB').crop((0,0,900,h))
assert gaze.tobytes()!=frame['face'].tobytes()
assert gaze_undo.tobytes()==frame['face'].tobytes()
twist={name:Image.open(d/('twist-'+name+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for name in ('neutral','posed','reset')}
assert twist['neutral']!=twist['posed'] and twist['neutral']==twist['reset']
hip={name:Image.open(d/('hip-'+name+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for name in ('neutral','spread','reset')}
assert hip['neutral']!=hip['spread'] and hip['neutral']==hip['reset']
head=[Image.open(d/(n+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for n in ('head-pitch-neutral','head-pitch','head-pitch-reset')]
assert head[0]==head[2]!=head[1]
roll=[Image.open(d/(n+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for n in ('head-roll-neutral','head-roll','head-roll-reset')]
assert roll[0]==roll[2]!=roll[1]
expression_neutral=Image.open(d/'expression-neutral.png').convert('RGB').crop((0,0,900,h))
expression_open=Image.open(d/'expression-open.png').convert('RGB').crop((0,0,900,h))
assert expression_neutral.tobytes()!=expression_open.tobytes()
pose_neutral=Image.open(d/'pose-preset-neutral.png').convert('RGB').crop((0,0,900,h))
pose_step=Image.open(d/'pose-preset-step.png').convert('RGB').crop((0,0,900,h))
assert pose_neutral.tobytes()!=pose_step.tobytes()

legs={name:Image.open(d/('legs-'+name+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for name in ('neutral','posed','reset')}
assert legs['neutral']!=hip['neutral'] and legs['posed']!=hip['spread']
assert legs['neutral']!=legs['posed'] and legs['neutral']==legs['reset']

blink=Image.open(d/'blink.png').convert('RGB').crop((0,0,900,h))
blink_undo=Image.open(d/'blink-undo.png').convert('RGB').crop((0,0,900,h))
assert blink.tobytes()!=frame['face'].tobytes()
assert blink_undo.tobytes()==frame['face'].tobytes()
neck=Image.open(d/'neck-width.png').convert('RGB').crop((0,0,900,h))
neck_undo=Image.open(d/'neck-undo.png').convert('RGB').crop((0,0,900,h))
assert neck.tobytes()!=frame['face'].tobytes()
assert neck_undo.tobytes()==frame['face'].tobytes()
girth_before=Image.open(d/'girth-before.png').convert('RGB').crop((0,0,900,h))
girth=Image.open(d/'girth.png').convert('RGB').crop((0,0,900,h))
girth_undo=Image.open(d/'girth-undo.png').convert('RGB').crop((0,0,900,h))
assert girth.tobytes()!=girth_before.tobytes()
assert girth_undo.tobytes()==girth_before.tobytes()
thigh_before=Image.open(d/'thigh-before.png').convert('RGB').crop((0,0,900,h))
thigh=Image.open(d/'thigh.png').convert('RGB').crop((0,0,900,h))
thigh_undo=Image.open(d/'thigh-undo.png').convert('RGB').crop((0,0,900,h))
assert thigh.tobytes()!=thigh_before.tobytes()
assert thigh_undo.tobytes()==thigh_before.tobytes()

reload_external=Image.open(d/'reload-external.png').convert('RGB').crop((0,0,900,h))
reload_blocked=Image.open(d/'reload-blocked.png').convert('RGB').crop((0,0,900,h))
reload_restored=Image.open(d/'reload-restored.png').convert('RGB').crop((0,0,900,h))
assert reload_external.tobytes()!=frame['front'].tobytes()
assert reload_blocked.tobytes()!=reload_external.tobytes()
recovery=Image.open(d/'recovery-copy.png').convert('RGB').crop((0,0,900,h))
assert recovery.tobytes()==reload_blocked.tobytes()
assert reload_restored.tobytes()==frame['front'].tobytes()





hands={name:Image.open(d/(name+'.png')).convert('RGB').crop((0,0,900,h)) for name in ('left-hand','right-hand')}
for name,pixels in hands.items():
    assert pixels.tobytes()!=frame['front'].tobytes()
    assert pixels.tobytes()!=frame['face'].tobytes()
    assert sum(n for (r,g,b),n in Counter(pixels.crop((300,240,600,560)).getdata()).items() if r>100 and r>g>b)>4000,name
assert hands['left-hand'].tobytes()!=hands['right-hand'].tobytes()
feet={name:Image.open(d/(name+'.png')).convert('RGB').crop((0,0,900,h)) for name in ('left-foot','right-foot')}
for name,pixels in feet.items():
    assert pixels.tobytes()!=frame['front'].tobytes()
    assert pixels.tobytes()!=hands['left-hand'].tobytes()
    assert sum(n for (r,g,b),n in Counter(pixels.crop((300,240,600,560)).getdata()).items() if r>100 and r>g>b)>4000,name
assert feet['left-foot'].tobytes()!=feet['right-foot'].tobytes()

garment={name:Image.open(d/(name+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for name in ('top-color','garment-colors','garment-colors-undo')}
assert garment['top-color']!=frame['front'].tobytes()
assert garment['top-color']!=garment['garment-colors']!=frame['front'].tobytes()
assert garment['garment-colors-undo']==frame['front'].tobytes()
colored=Image.open(d/'hair-color.png').convert('RGB').crop((0,0,900,h))
assert sum(p!=(0,0,0) for p in ImageChops.difference(frame['front'],colored).getdata())>100
# The cached graphical panel must also update its selected frame indicator.
header={name:Image.open(d/(name+'.png')).convert('RGB').crop((w-150,0,w,70)).tobytes() for name in ('front','face','body-return')}
assert header['front']==header['body-return'] and header['front']!=header['face']
assert sum(n for (r,g,b),n in Counter(frame['face'].getdata()).items() if r>100 and r>g>b)>20000
ref={name:Image.open(d/(name+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for name in ('ref-current','ref-edited','ref-preview','ref-undo')}
assert ref['ref-current']==ref['ref-preview']==ref['ref-undo']
assert ref['ref-current']!=ref['ref-edited']
pose={name:Image.open(d/(name+'.png')).convert('RGB').crop((0,0,900,h)).tobytes() for name in ('pose-mirror','pose-reset','pose-undo')}
assert pose['pose-undo']==ref['ref-undo']
assert pose['pose-mirror']!=pose['pose-undo']!=pose['pose-reset']
groups={name:Image.open(d/(name+'.png')).convert('RGB') for name in ('pose-undo','shape-body','shape-face')}
assert groups['pose-undo'].crop((0,0,900,h)).tobytes()==groups['shape-body'].crop((0,0,900,h)).tobytes()==groups['shape-face'].crop((0,0,900,h)).tobytes()
assert groups['pose-undo'].tobytes()!=groups['shape-body'].tobytes()!=groups['shape-face'].tobytes()


for a,b in (('front','orbit'),('orbit','zoom'),('orbit','edited'),('edited','outfit'),('outfit','tank'),('outfit','hair'),('hair','posed'),('posed','lower-pose'),('lower-pose','distal-pose'),('smaller','larger')):
    diff=ImageChops.difference(frames[a], frames[b])
    assert sum(pixel != (0,0,0) for pixel in diff.getdata()) > 1000, (a,b)
PY
echo "PASS ($panel_mode): native window, orbit/zoom, morph, skin, outfit, hair, pose, undo/redo, dirty-close guard, resize, save, export, reopen, exact export bytes, clean close"
