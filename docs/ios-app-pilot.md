# Native iOS Metal editor source

The native UIKit controller is presented by SwiftUI. A retained MetalKit
viewport consumes the same immutable 36-byte mesh packet with one GPU buffer
and vertex/index offsets. Camera-only gestures update 32 uniform bytes and
redraw only on demand; a successfully changed model increments the revision
and uploads a new buffer. The original Metal shader mirrors the shared studio
projection, depth and lighting conventions, with an sRGB drawable.

The native controls cover every morph, appearance and articulated joint,
undo/redo, pinch zoom, orbit, explicit atomic save, canonical project
open/copy and static/skinned GLB export with the system document picker.
ProjectStorage protects an unreadable previous save; invalid imports leave
the current Rust editor unchanged. Export temporary files are created in a
unique app-owned folder and removed when the picker completes or cancels.

## Host and packaging evidence

Swift host test-first regressions cover retained preview on camera-only/no-op
updates, valid edits, undo/redo, invalid import, save, reopen, corrupt-file
preservation, bounded reads and failed atomic save. Actual Swift and Kotlin
host tests pass together with byte-identical exports. Rust 1.100.1 release
archives cross-compiled without an Apple or Android SDK on the existing
Linux ARM64 toolchain:
- aarch64-apple-ios-sim and aarch64-apple-ios (about 6.6 MiB each);
- aarch64-linux-android and x86_64-linux-android (about 9.4 MiB each).

These archive sizes include Rust and linker objects, not linked app sizes.
They do not demonstrate Apple SDK or Android NDK linkability. The Android
build script now requests only the static archive actually linked into JNI.

A host with installed Xcode/iOS simulator SDK can run:
```sh
python3 -m unittest discover -s mobile/ios/scripts -p 'test_*.py'
mobile/ios/scripts/build-simulator.sh /absolute/unused/Formwright.app
python3 mobile/ios/scripts/verify-simulator.py /absolute/unused/Formwright.app
```

The bundle recipe uses the installed supported iOS simulator SDK, Rust
simulator static library, and Swift 6, then ad-hoc signs the disposable app.
The shader is precompiled where the Metal compiler is present and otherwise
compiled from its bundled original source when the actual Metal device opens.
The test creates only its own disposable iPhone simulator, launches the
exact application, and requires sampled skin, teal clothing and studio
background pixels, rather than accepting a clear screen.

**Status:** Swift host smoke and cross-target Rust archive builds passed.
Swift platform source syntax, plist, shell syntax and runtime-picker tests
pass on Omarchy. The [merged milestone's hosted iOS job](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-ChatGPT-dot/actions/runs/51465508009/job/159041321201)
passed on exact PR head `37494b6`: Apple SDK/UIKit/Metal compilation,
disposable simulator installation/launch and independent actual Metal
pixel verification. This is historical simulator evidence, not a
physical-device GPU, touch, file provider or distribution-signing check.
No SDK installed on Omarchy or app published.
