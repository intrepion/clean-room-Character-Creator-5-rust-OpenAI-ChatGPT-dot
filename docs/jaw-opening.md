# Original signed jaw-opening pilot

The shared editor now has a 21st shape control, Jaw opening.
Positive values lower the jaw slightly, separate the lower lip,
clip an actual opening into the existing front skin at visible aperture sizes, and show
a recessed dark inner-mouth lining. Negative values raise the
jaw subtly and compress the lips without opening the skin.
The original closed mouth is unchanged when the control is zero.
The opening follows the existing mouth width, lip fullness and
smile curve; it works with the shared head-pose transform.

![Original closed and opened mouth at several angles](evidence/jaw-opening.png)

This is an initial oral aperture and lining, with no teeth,
tongue, detailed inner-lip rim, or separate articulated jaw bone.
The closeup shows the coarse clipped boundary. A follow-up
ray test identifies a 3.25 mm lower and 3.00 mm upper bare-skin
band at x=-18 mm, so lip overlap and contour need refinement.
This is not a finished photorealistic mouth.

![Native editor with jaw opening at maximum](evidence/native-jaw-opening.png)

Canonical V13 (FWRIGHTD, 103 bytes) stores the appended signed
control and all preceding fields. V1–V12 decoding and minimum
encoding remain byte-exact, and clearing the new control
selects the appropriate earlier format. Replay version 13
supports `morph jaw-opening VALUE`; older replay headers reject
that field. Tests reject invalid magic, noncanonical zero
extension and out-of-range values even with recomputed hashes.
Signed opening and closing use the existing undo/redo and
shared local-save mechanisms.

Test-first geometry checks verify an actual front-skin aperture
rather than merely a dark patch, a recessed lining behind the
former front surface, preserved adjacent cheek skin, lower-lip
movement and the unchanged closed-mouth path. The neutral
default scene, topology and old exports remain byte-identical.
Core 347/347 lines, 112/112 branch outcomes; CLI 121/121 and
48/48; geometry lib 242/242 and 20/20, scene 1142/1142 and
106/106; desktop panel 525/525 and 96/96. Existing gates are
preserved and measured floors strengthened.

Twenty combined face/jaw fixtures, including tiny positive
opening, signed extremes, mixed mouth/jaw widths, lip fullness,
smiling/frowning, height and head yaw, construct finite meshes
with valid indices. The independently exported 30° head-yaw
open-mouth fixture's static/skinned GLBs reconstruct within
0.161 µm and validate without warnings/errors.

Both complete real browser suites passed (32 each, 64 total),
including the targeted aperture, V13 save/reload and exact
neutral reset. All 72 prior browser project/GLB artifacts and
117 prior mobile project/GLB/preview/camera artifacts remain
byte-identical. V13 browser root/subpath exports are identical;
the V13 project matches Swift/Kotlin and both native host
sessions pass. The new packed preview exactly matches its GLB
(24,983 vertices / 138,894 indices), and native/Wasm positions
agree to 0.12 µm. The neutral posed-skin reconstruction error
is 0.087 µm. All 29 browser GLBs and both mobile V13 GLBs
validate with zero errors/warnings. Isolated GLES verifies a
changed render for the jaw control; no physical-device
acceptance is claimed.

Actual isolated Wayland native panel and keyboard workflows
both passed, including editing the new control, saving the
same V13 bytes as the browser and mobile hosts, and undoing
to the exact neutral project. All 22 prior native project and
GLB artifacts matched byte-for-byte. Offscreen wgpu orbit,
edit and resize and all seven renderer preparation tests passed.

On Omarchy ARM64, three alternating uninstrumented release
batches (120 samples per operation, 10 warmups) showed unchanged
closed-mouth fixtures, geometry counts, and export sizes.
Median of batch medians, before → after (ms): neutral scene
4.097 → 4.061, static export 4.829 → 4.833, rigged export
5.498 → 5.498; posed common scene 5.418 → 5.328. All nine
fixture/operation medians changed by under 2%; this is a CPU
workload report, not a display-frame or opened-mouth benchmark.
