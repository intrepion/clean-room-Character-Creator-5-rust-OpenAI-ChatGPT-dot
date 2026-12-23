#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
[[ $# == 1 && $1 == /* && $1 == *.app && ! -e $1 ]] || { echo "Pass an absolute, unused .app output path." >&2; exit 2; }
app=$1
sdk=$(xcrun --sdk iphonesimulator --show-sdk-path)
case "$(uname -m)" in
  arm64) rust_target=aarch64-apple-ios-sim; swift_target=arm64-apple-ios17.0-simulator ;;
  x86_64) rust_target=x86_64-apple-ios; swift_target=x86_64-apple-ios17.0-simulator ;;
  *) echo "Unsupported macOS architecture" >&2; exit 2 ;;
esac
export SDKROOT="$sdk"
export CARGO_TARGET_DIR="$PWD/mobile/bridge/target"
cargo rustc --manifest-path mobile/bridge/Cargo.toml --locked --release --lib \
  --target "$rust_target" --crate-type staticlib
lib="$CARGO_TARGET_DIR/$rust_target/release/libformwright_mobile.a"
mkdir "$app"
cp mobile/ios/app/Info.plist "$app/"
# Runtime source fallback is explicit if the SDK host lacks the Metal compiler.
cp mobile/ios/shaders/studio.metal "$app/"
if xcrun --sdk iphonesimulator metal -c mobile/ios/shaders/studio.metal -o "$CARGO_TARGET_DIR/studio.air"; then
  xcrun --sdk iphonesimulator metallib "$CARGO_TARGET_DIR/studio.air" -o "$app/default.metallib"
fi
xcrun --sdk iphonesimulator swiftc -swift-version 6 -O -target "$swift_target" -sdk "$sdk" \
  -I mobile/bridge/include mobile/swift/{NativeModel,PreviewPacket,StudioSession,ProjectStorage}.swift \
  mobile/ios/app/{FormwrightApp,MetalStudioRenderer}.swift "$lib" \
  -framework SwiftUI -framework MetalKit -framework UIKit -o "$app/Formwright"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
