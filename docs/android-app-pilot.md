# Native Android editor source and test package

The platform-native activity and GLSurfaceView adapter connect the tested
Kotlin session, shared Rust model/immutable viewport packet, and the
previously verified GLES3 shaders. The UI exposes all 12 shape, four appearance
and 19 joint controls, undo/redo, single-finger orbit and pinch zoom. The GL
thread uploads only a new immutable packet or after context recreation; camera
redraws set uniforms and draw retained buffers. No AndroidX, Gradle, game
engine, network permission or server dependency is required.

Android's AtomicFile owns the local project, saved explicitly. Saved-state
recreation preserves the canonical snapshot and pending document-picker
operation; invalid import does not replace the open project, and unreadable
local files are protected. Native document picker supports canonical project
copy/open and static/skinned GLB exports. This is an early discrete-control
pilot, not a complete mobile studio.

## Disposable test APK

An SDK-supported host with the pinned Android SDK 37.0, build tools 37.0.0,
NDK 30.0.16248370, Rust 1.100.1 (Android ARM64 and x86-64 targets), Kotlin/JDK
is needed. No local SDK install is undertaken.

```sh
python3 -m unittest discover -s mobile/android/scripts -p 'test_*.py'
mobile/android/scripts/build-test-apk.sh /path/to/new-Formwright-test.apk
```

The recipe compiles Kotlin, DEX and the two Rust/JNI native libraries, packs
the original shaders and uncompressed native libraries, zipaligns for 16 KiB,
signs with a fresh disposable certificate, and checks signature, alignment,
ELF machine, LOAD and GNU_RELRO boundaries. If writable data follows RELRO
inside the same LOAD segment, its end must be on a 16 KiB boundary; if RELRO
fills the remaining segment, no trailing writable data shares that page.
This implements the static [Android page-size guidance](https://developer.android.com/guide/practices/page-sizes#check-relro)
and does not reduce RELRO protection. The header checker has synthetic
positive and negative tests, including the conditional RELRO boundary.
No real APK was available to inspect on Omarchy.

**Verification status:** shared Kotlin/JNI session host smoke passed and
the existing GLES3 host renderer produced actual neutral/edited pixels.
Python static header tests, manifest parse, and shell syntax passed.
The [merged milestone's hosted Android job](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-ChatGPT-dot/actions/runs/51465508009/job/159041321828)
passed on exact PR head `37494b6`: SDK compilation of the Android activity
and GLSurfaceView, disposable APK build and static inspection. The hosted
job does not supply a downloadable release APK. Device/emulator launch,
touch, document provider, close/reopen and physical 16 KiB device
verification remain distinct future work. No APK published or device
installed.
