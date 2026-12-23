# Android GLES viewport rendering pilot

Original GLES 3 shaders reproduce the existing studio camera, linear colors
and lighting, converting depth from the shared wgpu convention to GLES
and explicitly encoding sRGB for a linear default EGL framebuffer. The
Kotlin StudioSession retains its immutable geometry packet on camera orbit,
zoom, no-op/invalid edit, and invalid import. Successful editing, undo, redo
and restore refresh geometry; the shared Rust model remains authoritative.

The actual C host program compiles these shaders through Mesa EGL/GLES,
uploads the real JNI-generated vertex/index buffers, and draws indexed
triangles with depth testing and back-face culling. It changes only camera
uniforms for orbit/zoom and back to the original camera without another
geometry upload. It requires visibly drawn pixels, changed orbit pixels
and exact original-frame repeat, plus different pixels from neutral vs
edited packets. Deliberately moving all vertices outside clip space was
rejected. GLSL validator also passed.

![Software GLES3 proof, neutral and edited, front and orbit](evidence/mobile-gles-pilot.png)

Omarchy ARM64, software Mesa GLES3.2/llvmpipe, 384×384:
neutral front 9,004 foreground pixels, orbit 12,466, changed 13,776;
edited front 9,209, orbit 12,459, changed 14,091.
Both return-to-front redraws differed by zero pixels. These are test
images and counts, not native Android app launch or physical GPU results.

```sh
mobile/bridge/scripts/host-smoke.sh kotlin
# Use its printed evidence directory.
mobile/android/host/smoke.sh "$out"
```

This verifies actual shader/geometry interaction once on a Linux host;
the Android activity, native GL surface adapter and APK packaging are
separate next steps. No Android SDK/NDK was found in this host's existing
files, no system install was performed, and mobile device verification
is not claimed.
