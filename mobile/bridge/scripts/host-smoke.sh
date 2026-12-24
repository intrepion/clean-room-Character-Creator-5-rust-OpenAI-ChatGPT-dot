#!/usr/bin/env bash
# Native language integration on a Linux or macOS host; not a mobile app launch.
set -euo pipefail
cd "$(dirname "$0")/../../.."
mode="${1:-both}"
if [[ "$mode" != swift && "$mode" != kotlin && "$mode" != both ]]; then
  echo 'Usage: host-smoke.sh [swift|kotlin|both]' >&2
  exit 2
fi
export CARGO_TARGET_DIR="$PWD/mobile/bridge/target"
cargo build --manifest-path mobile/bridge/Cargo.toml --locked --release
lib="$CARGO_TARGET_DIR/release"
out=$(mktemp -d "$CARGO_TARGET_DIR/host-smoke.XXXXXXXX")
export LD_LIBRARY_PATH="$lib"
export DYLD_LIBRARY_PATH="$lib"
if [[ "$mode" == swift || "$mode" == both ]]; then
  swiftc -I mobile/bridge/include -L "$lib" -lformwright_mobile \
    mobile/swift/NativeModel.swift mobile/swift/PreviewPacket.swift mobile/swift/StudioSession.swift mobile/swift/ProjectStorage.swift mobile/swift/Smoke.swift -o "$out/swift-smoke"
  "$out/swift-smoke" "$out"
fi
if [[ "$mode" == kotlin || "$mode" == both ]]; then
  case "$(uname -s)" in
    Linux) os=linux; extension=so; flags=(-shared) ;;
    Darwin) os=darwin; extension=dylib; flags=(-dynamiclib) ;;
    *) echo 'Unsupported JNI smoke host' >&2; exit 2 ;;
  esac
  : "${JAVA_HOME:?Set JAVA_HOME to your installed JDK}"
  cc -std=c11 -Wall -Wextra -Werror -fPIC "${flags[@]}" \
    -I "$JAVA_HOME/include" -I "$JAVA_HOME/include/$os" -I mobile/bridge/include \
    mobile/kotlin/formwright_jni.c -L "$lib" -lformwright_mobile \
    -o "$out/libformwright_jni.$extension"
  kotlinc mobile/kotlin/NativeModel.kt mobile/kotlin/PreviewPacket.kt mobile/kotlin/StudioSession.kt mobile/kotlin/Smoke.kt -include-runtime -d "$out/kotlin-smoke.jar"
  java -Xcheck:jni --enable-native-access=ALL-UNNAMED -Djava.library.path="$out" \
    -jar "$out/kotlin-smoke.jar" "$out"
fi
if [[ "$mode" == both ]]; then
  for light in soft raking; do cmp "$out/swift-light-$light.camera" "$out/kotlin-light-$light.camera"; done
  for index in 1 2 3; do for ext in formwright glb; do cmp "$out/swift-face-preset-$index.$ext" "$out/kotlin-face-preset-$index.$ext"; done; done
  for index in 1 2 3; do
    for ext in formwright glb; do cmp "$out/swift-pose-preset-$index.$ext" "$out/kotlin-pose-preset-$index.$ext"; done
    cmp "$out/swift-pose-preset-$index-rigged.glb" "$out/kotlin-pose-preset-$index-rigged.glb"
  done
  for field in JawWidth ThighGirth; do cmp "$out/swift-$field.cage.glb" "$out/kotlin-$field.cage.glb"; done
  for extension in formwright glb preview; do cmp "$out/swift.$extension" "$out/kotlin.$extension"; done
  cmp "$out/swift-rigged.glb" "$out/kotlin-rigged.glb"
  cmp "$out/swift-v6.formwright" "$out/kotlin-v6.formwright"
  cmp "$out/swift-v6.glb" "$out/kotlin-v6.glb"
  for extension in formwright glb preview; do cmp "$out/swift-tank.$extension" "$out/kotlin-tank.$extension"; done
  cmp "$out/swift-tank-rigged.glb" "$out/kotlin-tank-rigged.glb"
  cmp "$out/swift-mirror.formwright" "$out/kotlin-mirror.formwright"
  cmp "$out/swift-mirror.glb" "$out/kotlin-mirror.glb"
  for extension in formwright glb preview; do cmp "$out/swift-smile.$extension" "$out/kotlin-smile.$extension"; done
  cmp "$out/swift-hair-color.formwright" "$out/kotlin-hair-color.formwright"
  cmp "$out/swift-hair-color.glb" "$out/kotlin-hair-color.glb"
  cmp "$out/swift-hair-color-rigged.glb" "$out/kotlin-hair-color-rigged.glb"
  cmp "$out/swift-hair-color.preview" "$out/kotlin-hair-color.preview"
  for ext in formwright glb preview; do cmp "$out/swift-coiled.$ext" "$out/kotlin-coiled.$ext"; done
  cmp "$out/swift-coiled-rigged.glb" "$out/kotlin-coiled-rigged.glb"
  for ext in formwright glb preview; do cmp "$out/swift-bob.$ext" "$out/kotlin-bob.$ext"; done
  cmp "$out/swift-bob-rigged.glb" "$out/kotlin-bob-rigged.glb"
  for i in 1 2 3; do
    for ext in formwright glb preview; do cmp "$out/swift-expr-preset-$i.$ext" "$out/kotlin-expr-preset-$i.$ext"; done
    cmp "$out/swift-expr-preset-$i-rigged.glb" "$out/kotlin-expr-preset-$i-rigged.glb"
  done
  for ext in formwright glb preview; do cmp "$out/swift-body-only.$ext" "$out/kotlin-body-only.$ext"; done
  cmp "$out/swift-body-only-rigged.glb" "$out/kotlin-body-only-rigged.glb"
  for ext in formwright glb preview; do cmp "$out/swift-head-pitch.$ext" "$out/kotlin-head-pitch.$ext"; done
  for ext in formwright glb preview; do cmp "$out/swift-head-roll.$ext" "$out/kotlin-head-roll.$ext"; done
  for ext in formwright glb preview; do cmp "$out/swift-copied-pose.$ext" "$out/kotlin-copied-pose.$ext"; done
  for ext in formwright glb preview; do cmp "$out/swift-copied-shape.$ext" "$out/kotlin-copied-shape.$ext"; done
  cmp "$out/swift-head-pitch-rigged.glb" "$out/kotlin-head-pitch-rigged.glb"
  cmp "$out/swift-head-roll-rigged.glb" "$out/kotlin-head-roll-rigged.glb"
  cmp "$out/swift-copied-pose-rigged.glb" "$out/kotlin-copied-pose-rigged.glb"
  cmp "$out/swift-copied-shape-rigged.glb" "$out/kotlin-copied-shape-rigged.glb"
  for ext in formwright glb preview; do cmp "$out/swift-copied-expression.$ext" "$out/kotlin-copied-expression.$ext"; done
  cmp "$out/swift-copied-expression-rigged.glb" "$out/kotlin-copied-expression-rigged.glb"
  cmp "$out/swift-smile-rigged.glb" "$out/kotlin-smile-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-lips.$extension" "$out/kotlin-lips.$extension"; done
  cmp "$out/swift-lips-rigged.glb" "$out/kotlin-lips-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-fine.$extension" "$out/kotlin-fine.$extension"; done
  cmp "$out/swift-fine-rigged.glb" "$out/kotlin-fine-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-arm.$extension" "$out/kotlin-arm.$extension"; done
  cmp "$out/swift-arm-rigged.glb" "$out/kotlin-arm-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-chest.$extension" "$out/kotlin-chest.$extension"; done
  cmp "$out/swift-chest-rigged.glb" "$out/kotlin-chest-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-colors.$extension" "$out/kotlin-colors.$extension"; done
  cmp "$out/swift-colors-rigged.glb" "$out/kotlin-colors-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-jaw.$extension" "$out/kotlin-jaw.$extension"; done
  cmp "$out/swift-jaw-rigged.glb" "$out/kotlin-jaw-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-gaze.$extension" "$out/kotlin-gaze.$extension"; done
  cmp "$out/swift-gaze-rigged.glb" "$out/kotlin-gaze-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-blink.$extension" "$out/kotlin-blink.$extension"; done
  cmp "$out/swift-blink-rigged.glb" "$out/kotlin-blink-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-neck.$extension" "$out/kotlin-neck.$extension"; done
  for extension in formwright glb preview; do cmp "$out/swift-girth.$extension" "$out/kotlin-girth.$extension"; done
  cmp "$out/swift-neck-rigged.glb" "$out/kotlin-neck-rigged.glb"
  cmp "$out/swift-girth-rigged.glb" "$out/kotlin-girth-rigged.glb"
  cmp "$out/swift-blink-expression.glb" "$out/kotlin-blink-expression.glb"
  for extension in formwright glb preview; do cmp "$out/swift-twist.$extension" "$out/kotlin-twist.$extension"; done
  cmp "$out/swift-twist-rigged.glb" "$out/kotlin-twist-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-hip.$extension" "$out/kotlin-hip.$extension"; done
  cmp "$out/swift-hip-rigged.glb" "$out/kotlin-hip-rigged.glb"
  for extension in formwright glb preview; do cmp "$out/swift-thigh.$extension" "$out/kotlin-thigh.$extension"; done
  cmp "$out/swift-thigh-rigged.glb" "$out/kotlin-thigh-rigged.glb"
  for stem in angle-front angle-left angle-back angle-right; do cmp "$out/swift-$stem.camera" "$out/kotlin-$stem.camera"; done
  for stem in lower-body posed-legs; do cmp "$out/swift-$stem.camera" "$out/kotlin-$stem.camera"; done
  for extension in formwright glb preview; do cmp "$out/swift-posed-legs.$extension" "$out/kotlin-posed-legs.$extension"; done
  cmp "$out/swift-posed-legs-rigged.glb" "$out/kotlin-posed-legs-rigged.glb"
  for stem in left-hand right-hand posed-hand; do cmp "$out/swift-$stem.camera" "$out/kotlin-$stem.camera"; done
  for extension in formwright glb preview; do cmp "$out/swift-posed-hand.$extension" "$out/kotlin-posed-hand.$extension"; done
  cmp "$out/swift-posed-hand-rigged.glb" "$out/kotlin-posed-hand-rigged.glb"

fi
echo "Evidence: $out"
