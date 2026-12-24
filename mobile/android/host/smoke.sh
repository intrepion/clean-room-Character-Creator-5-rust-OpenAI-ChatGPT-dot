#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
: "${1:?Supply Kotlin host-smoke evidence directory}"
evidence=$(realpath "$1")
out=$(mktemp -d "$evidence/gles-smoke.XXXXXXXX")
cc -std=c11 -O2 -Wall -Wextra -Werror mobile/android/host/gles_smoke.c \
  $(pkg-config --cflags --libs egl glesv2) -lm -o "$out/gles-smoke"
for stem in kotlin-neutral kotlin kotlin-tank kotlin-smile kotlin-hair-color kotlin-coiled kotlin-bob kotlin-expr-preset-1 kotlin-expr-preset-2 kotlin-expr-preset-3 kotlin-lips kotlin-fine kotlin-arm kotlin-chest kotlin-colors kotlin-jaw kotlin-gaze kotlin-blink kotlin-neck kotlin-girth kotlin-twist kotlin-hip kotlin-thigh; do
  extra=()
  if [[ "$stem" == kotlin-neutral ]]; then extra=("$evidence/kotlin-face-camera.txt" "$out/kotlin-face.ppm"); fi
  if [[ "$stem" == kotlin-gaze ]]; then extra=("$evidence/kotlin-face-camera.txt" "$out/kotlin-gaze-face.ppm"); fi
  if [[ "$stem" == kotlin-blink ]]; then extra=("$evidence/kotlin-face-camera.txt" "$out/kotlin-blink-face.ppm"); fi
  if [[ "$stem" == kotlin-neck ]]; then extra=("$evidence/kotlin-face-camera.txt" "$out/kotlin-neck-face.ppm"); fi
  EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 "$out/gles-smoke" "$evidence/$stem.preview" \
    mobile/android/shaders/studio.vert mobile/android/shaders/studio.frag \
    "$out/$stem-front.ppm" "$out/$stem-orbit.ppm" "${extra[@]}" | tee "$out/$stem.log"
done
for view in left-hand right-hand posed-hand left-foot right-foot posed-foot; do
  packet=kotlin-neutral
  if [[ "$view" == posed-hand || "$view" == posed-foot ]]; then packet=kotlin-$view; fi
  EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 "$out/gles-smoke" "$evidence/$packet.preview" \
    mobile/android/shaders/studio.vert mobile/android/shaders/studio.frag \
    "$out/$view-body.ppm" "$out/$view-orbit.ppm" "$evidence/kotlin-$view.camera" "$out/$view.ppm" --hand | tee "$out/$view.log"
done
for view in lower-body posed-legs; do
  packet=kotlin-neutral
  if [[ "$view" == posed-legs ]]; then packet=kotlin-posed-legs; fi
  EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 "$out/gles-smoke" "$evidence/$packet.preview"     mobile/android/shaders/studio.vert mobile/android/shaders/studio.frag     "$out/$view-body.ppm" "$out/$view-orbit.ppm" "$evidence/kotlin-$view.camera" "$out/$view.ppm" --legs | tee "$out/$view.log"
done
if cmp -s "$out/lower-body.ppm" "$out/posed-legs.ppm"; then
  echo "Posed lower body did not change the focused drawing" >&2; exit 1
fi
for view in orthographic-body orthographic-left-foot; do
  EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 "$out/gles-smoke" "$evidence/kotlin-neutral.preview" \
    mobile/android/shaders/studio.vert mobile/android/shaders/studio.frag \
    "$out/$view-front.ppm" "$out/$view-orbit.ppm" "$evidence/kotlin-$view.camera" "$out/$view.ppm" --orthographic | tee "$out/$view.log"
done
for mode in soft raking; do
  EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 "$out/gles-smoke" "$evidence/kotlin-neutral.preview" \
    mobile/android/shaders/studio.vert mobile/android/shaders/studio.frag \
    "$out/light-$mode-body.ppm" "$out/light-$mode-orbit.ppm" "$evidence/kotlin-light-$mode.camera" "$out/light-$mode.ppm" --lighting | tee "$out/light-$mode.log"
done
if cmp -s "$out/light-soft.ppm" "$out/light-raking.ppm"; then
  echo "Distinct studio lights produced identical pixels" >&2; exit 1
fi
for angle in front left back right; do
  view=angle-$angle
  EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 "$out/gles-smoke" "$evidence/kotlin-neutral.preview" \
    mobile/android/shaders/studio.vert mobile/android/shaders/studio.frag \
    "$out/$view-body.ppm" "$out/$view-orbit.ppm" "$evidence/kotlin-$view.camera" "$out/$view.ppm" --angle | tee "$out/$view.log"
done
for a in front left back right; do
  for b in front left back right; do
    if [[ "$a" != "$b" ]] && cmp -s "$out/angle-$a.ppm" "$out/angle-$b.ppm"; then
      echo "Exact $a and $b views produced identical pixels" >&2; exit 1
    fi
  done
done
if cmp -s "$out/left-foot.ppm" "$out/right-foot.ppm"; then
  echo "Left and right foot framing produced identical pixels" >&2; exit 1
fi
if cmp -s "$out/left-hand.ppm" "$out/right-hand.ppm"; then
  echo "Left and right framing produced identical pixels" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-front.ppm"; then
  echo "Model edits did not affect drawn pixels" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-tank-front.ppm"; then
  echo "Outfit edit did not affect drawn pixels" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-smile-front.ppm"; then
  echo "Expression edit did not affect drawn pixels" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-hair-color-front.ppm"; then
  echo "Hair edit did not affect drawn pixels" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-lips-front.ppm"; then
  echo "Lip fullness edit did not affect drawn pixels" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-jaw-front.ppm"; then
  echo "Jaw opening did not change the rendering" >&2; exit 1
fi
if cmp -s "$out/kotlin-face.ppm" "$out/kotlin-neck-face.ppm"; then
  echo "Neck width did not change the close-up rendering" >&2; exit 1
fi
if cmp -s "$out/kotlin-face.ppm" "$out/kotlin-blink-face.ppm"; then
  echo "Lid closure did not change the face rendering" >&2; exit 1
fi
if cmp -s "$out/kotlin-face.ppm" "$out/kotlin-gaze-face.ppm"; then
  echo "Eye gaze did not change the face rendering" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-colors-front.ppm"; then
  echo "Garment colors did not change the rendering" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-fine-front.ppm"; then
  echo "Fine edit fixture did not affect drawn pixels" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-twist-front.ppm"; then
  echo "Forearm twist did not change the rendering" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-hip-front.ppm"; then
  echo "Hip spread did not change the rendering" >&2; exit 1
fi
if cmp -s "$out/kotlin-neutral-front.ppm" "$out/kotlin-thigh-front.ppm"; then
  echo "Thigh girth did not change the rendering" >&2; exit 1
fi
echo "Evidence: $out"
