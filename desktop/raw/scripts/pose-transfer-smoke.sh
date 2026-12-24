#!/usr/bin/env bash
# Focused real-window verification of an explicit component-source startup route.
# Never connect to the caller's desktop.
set -euo pipefail
bin=$(realpath "${1:?Pass the built desktop executable}")
cli=$(realpath "${2:?Pass the built headless executable}")
component=${3:-pose}
case "$component" in
  pose) label=Pose;;
  face) label="Face shape";;
  body) label="Body shape";;
  expression) label=Expression;;
  *) echo "Expected pose, face, body, or expression" >&2;exit 2;;
esac
d=$(mktemp -d /tmp/formwright-component-transfer.XXXXXXXX)
chmod 700 "$d"
echo "Smoke evidence: $d"
"$cli" new "$d/source.formwright"
"$cli" set-morph "$d/source.formwright" head-width -1000
"$cli" set-appearance "$d/source.formwright" skin 1
"$cli" set-joint "$d/source.formwright" head-pitch 300
"$cli" set-joint "$d/source.formwright" head-roll -250
if [[ "$component" != pose ]]; then
  "$cli" set-morph "$d/source.formwright" height -1000
  "$cli" set-morph "$d/source.formwright" jaw-opening -1000
fi
cp "$d/source.formwright" "$d/source-original.formwright"
"$cli" new "$d/target.formwright"
"$cli" set-morph "$d/target.formwright" head-width 1000
"$cli" set-appearance "$d/target.formwright" skin 4
"$cli" set-appearance "$d/target.formwright" hair 5
if [[ "$component" == pose ]]; then
  "$cli" set-joint "$d/target.formwright" right-knee-bend 950
else
  "$cli" set-morph "$d/target.formwright" height 1000
  "$cli" set-morph "$d/target.formwright" smile 100
  "$cli" set-morph "$d/target.formwright" jaw-opening 350
  "$cli" set-joint "$d/target.formwright" head-roll 250
  if [[ "$component" == body ]]; then
    "$cli" copy-shape "$d/target.formwright" "$d/source.formwright" face
  fi
fi
cp "$d/target.formwright" "$d/target-original.formwright"
cp "$d/target.formwright" "$d/expected.formwright"
if [[ "$component" == pose ]]; then
  "$cli" copy-pose "$d/expected.formwright" "$d/source.formwright"
  transfer_args=(--pose-from "$d/source.formwright")
  invalid_args=(--pose-from "$d/invalid.formwright")
elif [[ "$component" == expression ]]; then
  "$cli" copy-expression "$d/expected.formwright" "$d/source.formwright"
  transfer_args=(--expression-from "$d/source.formwright")
  invalid_args=(--expression-from "$d/invalid.formwright")
else
  "$cli" copy-shape "$d/expected.formwright" "$d/source.formwright" "$component"
  transfer_args=(--shape-from "$d/source.formwright" "$component")
  invalid_args=(--shape-from "$d/invalid.formwright" "$component")
fi
printf bad >"$d/invalid.formwright"
for mode in invalid unknown missing extra; do
  case "$mode" in
    invalid) args=("${invalid_args[@]}");;
    unknown) args=(--unknown "$d/source.formwright");;
    missing) args=("${transfer_args[0]}");;
    extra) args=("${transfer_args[@]}" extra);;
  esac
  case "$mode" in
    invalid) expected='InvalidFile';;
    unknown) expected='Expected optional --pose-from';;
    missing) expected="${transfer_args[0]} requires a source project";;
    extra) expected='Provide distinct project and GLB paths';;
  esac
  status=0
  env -u WAYLAND_DISPLAY -u DISPLAY -u SWAYSOCK XDG_RUNTIME_DIR="$d" timeout 5 "$bin" "$d/target.formwright" "$d/invalid.glb" "${args[@]}" >"$d/invalid-$mode.log" 2>&1 || status=$?
  [[ "$status" -ne 0 && "$status" -ne 124 ]]
  grep -F -- "$expected" "$d/invalid-$mode.log"
  cmp "$d/target.formwright" "$d/target-original.formwright"
  [[ ! -e "$d/invalid.glb" ]]
done
if [[ "$component" != pose ]]; then
  status=0
  env -u WAYLAND_DISPLAY -u DISPLAY -u SWAYSOCK XDG_RUNTIME_DIR="$d" timeout 5 "$bin" "$d/target.formwright" "$d/invalid.glb" --shape-from "$d/source.formwright" expression >"$d/invalid-region.log" 2>&1 || status=$?
  [[ "$status" -ne 0 && "$status" -ne 124 ]]
  grep -F -- '--shape-from region must be body or face' "$d/invalid-region.log"
  cmp "$d/target.formwright" "$d/target-original.formwright"
fi
cat >"$d/sway.conf" <<'CONF'
output HEADLESS-1 resolution 1280x900
default_border pixel 0
default_floating_border pixel 0
focus_follows_mouse no
CONF
export XDG_RUNTIME_DIR="$d"
unset WAYLAND_DISPLAY DISPLAY SWAYSOCK
export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 WLR_HEADLESS_OUTPUTS=1
sway -c "$d/sway.conf" >"$d/sway.log" 2>&1 & sw=$!
app=
cleanup(){
  if [[ -n "$app" ]]; then kill "$app" 2>/dev/null || true;wait "$app" 2>/dev/null || true; fi
  kill "$sw" 2>/dev/null || true;wait "$sw" 2>/dev/null || true
}
trap cleanup EXIT
for i in {1..60}; do
  socket=$(find "$d" -maxdepth 1 -type s -name 'sway-ipc.*.sock' -print -quit)
  wl=$(find "$d" -maxdepth 1 -type s -name 'wayland-*' -print -quit)
  [[ -n "$socket" && -n "$wl" ]] && break
  sleep .1
done
test -n "$socket" && test -n "$wl"
export SWAYSOCK="$socket" WAYLAND_DISPLAY="${wl##*/}"
export WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 EGL_PLATFORM=wayland
window(){
  swaymsg -t get_tree | python3 -c '
import json,sys
def walk(n):
    if n.get("pid")==int(sys.argv[1]) and n.get("focused") and (n.get("name") or "").startswith("Formwright"):yield n
    for c in n.get("nodes",[])+n.get("floating_nodes",[]):yield from walk(c)
nodes=list(walk(json.load(sys.stdin)))
if len(nodes)!=1:sys.exit(1)
print(nodes[0]["name"])
' "$app"
}
launch(){
  "$bin" "$d/target.formwright" "$1" "${transfer_args[@]}" >>"$d/app.log" 2>&1 & app=$!
  for i in {1..100}; do
    if window >"$d/current-window.txt"; then break; fi
    kill -0 "$app";sleep .1
  done
  window;sleep .5
}
key(){
  window >/dev/null
  timeout 4 wtype -s 500 -k Shift_L -s 300 -P "$1" -s 180 -p "$1" -s 180
  sleep .3
}
close(){
  key Escape
  for i in {1..50}; do
    kill -0 "$app" 2>/dev/null || break
    sleep .1
  done
  if kill -0 "$app" 2>/dev/null; then echo "Window failed to close" >&2;exit 1;fi
  wait "$app";app=
}
launch "$d/copied-$component.glb"
window | grep -F "$label copied; F5 saves, Z undoes"
window | grep -F '• * '
cmp "$d/target.formwright" "$d/target-original.formwright"
grim "$d/copied.png"
key z
window | grep -F '• Height:'
grim "$d/undo.png"
cmp "$d/target.formwright" "$d/target-original.formwright"
key y
window | grep -F '• * '
grim "$d/redo.png"
python3 - "$d" <<'PIXELS'
from pathlib import Path
from PIL import Image
import sys
d=Path(sys.argv[1]); frames=[]
for n in ('copied','undo','redo'):
    im=Image.open(d/(n+'.png')).convert('RGB');frames.append(im.crop((0,0,900,im.height)).tobytes())
assert frames[0]==frames[2]!=frames[1]
PIXELS
key F6
key F7
key F5
cmp "$d/target.formwright" "$d/expected.formwright"
cmp "$d/source.formwright" "$d/source-original.formwright"
close
launch "$d/reopened.glb"
window | grep -F "$label already matches"
window | grep -F '• Height:'
key F6
cmp "$d/copied-$component.glb" "$d/reopened.glb"
close
cmp "$d/target.formwright" "$d/expected.formwright"
echo "PASS: native $component-source startup, dirty baseline, undo/redo, exact saved component, read-only source and reopen"
