#!/usr/bin/env bash
# Disposable test signing only. No publish, installation or device launch.
set -euo pipefail
if [[ $# != 1 || -e "$1" ]]; then echo "Usage: $0 path/to/new-test.apk" >&2; exit 2; fi
out="$(cd -- "$(dirname -- "$1")" && pwd -P)/$(basename -- "$1")"
cd "$(dirname "$0")/../../.."
sdk="${ANDROID_SDK_ROOT:-${ANDROID_HOME:?Set Android SDK path}}"
tools="$sdk/build-tools/37.0.0"
platform="$sdk/platforms/android-37.0/android.jar"
ndk="$sdk/ndk/30.0.16248370"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) host=linux-x86_64 ;;
  Darwin-arm64|Darwin-x86_64) host=darwin-x86_64 ;;
  *) echo "Android SDK/NDK package build requires a supported host." >&2; exit 2 ;;
esac
bin="$ndk/toolchains/llvm/prebuilt/$host/bin"
[[ -f "$platform" ]] || { echo "Missing pinned platform: $platform" >&2; exit 2; }
for tool in "$tools"/{aapt2,d8,zipalign,apksigner} "$bin"/{clang,llvm-readelf}; do
  [[ -x "$tool" ]] || { echo "Missing pinned tool: $tool" >&2; exit 2; }
done
jdk="${JAVA_HOME:?Set JAVA_HOME to an available JDK}"
kotlin_lib="$(dirname "$(dirname "$(realpath "$(command -v kotlinc)")")")/lib/kotlin-stdlib.jar"
test -f "$kotlin_lib"
export CARGO_TARGET_DIR="$PWD/mobile/bridge/target"
mkdir -p "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/apk.XXXXXXXX")
mkdir "$work/classes" "$work/dex"
"$tools/aapt2" link -I "$platform" --manifest mobile/android/app/AndroidManifest.xml \
  -A mobile/android/shaders -o "$work/unaligned.apk"
kotlinc -Werror -jvm-target 1.8 -classpath "$platform" \
  mobile/kotlin/{NativeModel,PreviewPacket,StudioSession}.kt mobile/android/app/{MainActivity,StudioSurface}.kt \
  -d "$work/classes"
"$jdk/bin/jar" cf "$work/app.jar" -C "$work/classes" .
"$tools/d8" --release --min-api 26 --lib "$platform" --output "$work/dex" "$work/app.jar" "$kotlin_lib"
for pair in aarch64-linux-android:arm64-v8a x86_64-linux-android:x86_64; do
  triple=${pair%:*}; abi=${pair#*:}
  linker="$bin/${triple}26-clang"
  test -x "$linker"
  target_var="CARGO_TARGET_$(echo "$triple" | tr '[:lower:]-' '[:upper:]_')_LINKER"
  env "$target_var=$linker" cargo rustc --manifest-path mobile/bridge/Cargo.toml --locked --release --lib --target "$triple" --crate-type staticlib
  mkdir -p "$work/dex/lib/$abi"
  "$linker" -std=c11 -O2 -Wall -Wextra -Werror -fPIC -shared \
    -I mobile/bridge/include -Wl,--exclude-libs,ALL,--no-undefined,--strip-all,-z,max-page-size=16384,-z,relro,-z,now \
    mobile/kotlin/formwright_jni.c "$CARGO_TARGET_DIR/$triple/release/libformwright_mobile.a" \
    -ldl -llog -lunwind -lm -lc -o "$work/dex/lib/$abi/libformwright_jni.so"
done
(cd "$work/dex"; zip -q -0 -r "$work/unaligned.apk" lib; zip -q -9 "$work/unaligned.apk" classes*.dex)
"$tools/zipalign" -P 16 -f 4 "$work/unaligned.apk" "$work/aligned.apk"
"$jdk/bin/keytool" -genkeypair -keystore "$work/disposable.p12" -storetype PKCS12 \
  -storepass formwright-test-only -keypass formwright-test-only -alias test -keyalg EC \
  -dname 'CN=Formwright disposable test' -validity 7
"$tools/apksigner" sign --ks "$work/disposable.p12" --ks-pass pass:formwright-test-only \
  --v4-signing-enabled false --out "$work/signed.apk" "$work/aligned.apk"
"$tools/apksigner" verify "$work/signed.apk"
"$tools/zipalign" -c -P 16 -v 4 "$work/signed.apk"
python3 mobile/android/scripts/check_apk.py "$work/signed.apk" "$bin/llvm-readelf"
(set -o noclobber; cat "$work/signed.apk" > "$out")
printf 'Disposable test APK: %s bytes\n' "$(wc -c < "$out")"
