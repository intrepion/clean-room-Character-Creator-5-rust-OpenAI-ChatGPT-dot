# Face inspection framing

The native editor has Body and Face buttons next to the Formwright title
(B/H keyboard shortcuts). The browser has Full body and Face buttons; the
native mobile screen sources include the same two choices. Choose Face
for a head-and-shoulders inspection view, then scroll or pinch to zoom on
facial details. Full body returns to the exact original camera. Switching
framing resets the orbit and zoom without editing the model. There are no
new saved fields or dependencies.

![Native face inspection](evidence/face-framing-native.png)

The shared geometry function computes the display character's head-local
vertical target using the same height, leg length and rig/spine transform
as the face attachments. It does not rebuild meshes. The vertex and index
buffers stay resident for camera-only changes. The native overlay cache
also tracks the selected frame, so the highlighted Body/Face button
actually changes; an actual screenshot regression caught the stale highlight
before that was fixed. Both viewport and selection reset to exact original
pixels. Model edits or reference comparison select the current displayed
character's target, while exports and undo continue to use the working
character. The camera still orbits around the vertical axis, so extreme
poses may require manual zoom/orbit adjustments.

![Browser face inspection](evidence/face-framing-browser.png)

Tests compare the target with actual pupil positions across extreme height,
leg length and spine bends, and verify no camera action invalidates model
geometry, changes save bytes or adds undo history. Both actual Chromium
hosting paths passed all 20 tests (including original pixels after reset,
exact model snapshot and GLB), and Swift and Kotlin/JNI host adapters
retained the exact preview packet during camera changes. 37 prior host
project/GLB/preview files remained byte-identical. Geometry coverage
759/759 lines and 60/60 branch outcomes in scene; desktop session 153/153
and 10/10, panel 359/359 and 54/54, native ABI 120/120 and 32/32. All prior
coverage floors passed. Native mobile SDK/device acceptance remains pending.

Kotlin's actual neutral face-camera distance and target also drove the
Android GLES shader in the isolated software host. It produced a changed
foreground using the same vertex buffers, then an exact full-body reset.
This is not an Android device screenshot.

![Software GLES host inspection](evidence/face-framing-gles.png)

The exact shared target is inexpensive: 3 serial uninstrumented release
runs, each 5 batches of 100,000 calls after warmup, median 81 ns/call
(neutral) and 121 ns/call (tall, bent spine and turned head). These are
local CPU calculation costs, not GPU/frame timing. [Raw benchmark CSVs](evidence/face-framing-benchmark/).
The full exact native panel and keyboard suites, offscreen wgpu and all
previous browser/host tests passed. Both viewport and framing selection
return to exact pixels; all 36 previous browser exports were byte-for-byte
identical to the preceding model geometry.
