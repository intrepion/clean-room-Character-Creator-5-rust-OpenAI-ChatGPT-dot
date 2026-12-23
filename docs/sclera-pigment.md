# Original eye-white pigment

The existing sclera (white of the eye) receives a subtle UV-based
color multiplier: a soft limbal shadow, restrained peripheral warmth,
and broad periodic variation. It uses the renderer's existing
normalized vertex-color path; no new mesh, texture, draw call,
dependency, project field or pose transform.

Test-first regression originally found no tint. The new sampled
linear RGBA multipliers are rim [246,246,248,255], mid-sclera
[255,252,251,255], and periphery [255,240,230,255]. The seam is exact,
colors bounded and opaque, and the same colors travel with both eyes
when head or gaze changes and iris palette changes. The uncolored
pupil retains its default white multiplier. All geometry tests and
Clippy pass. Scene coverage is 1480/1480 source lines and 144/144
branch outcomes; all other floors remain unchanged.

![Eye pigment before and after](evidence/sclera.png)

The independent CPU diagnostic shows a subtle difference rather than
a photorealistic cornea. The neutral static and rigged GLBs validate
with zero errors/warnings, reconstructing within 0.087 micrometres.
The only added GLB payload is the 1,962 sclera RGBA vertices and
their accessor metadata: +8,012–8,016 bytes in the tested exports.
The neutral static GLB is 1,462,088 bytes (+0.55%). Geometry, UVs,
indices, materials, rig joints/weights, inverse-bind matrices and
expression target data are byte-identical. Swift and Kotlin
host tests passed; 68 GLBs have only the sclera color addition,
and all 53 project/camera files remain exact. Preview packing
matches desktop exactly (24,958 vertices, 138,864 indices), with
no change in packet size. Software GLES tests pass; the neutral face
image changed 44 pixels, at most 5 byte-level channel values.

Both browser hosting paths passed (72 tests). All 74 GLBs add
only the sclera color channel and 28 project files are exact.
Native/Wasm static geometry matches within 0.120 micrometres;
independent rig reconstruction matches within 0.087 micrometres.
All four cross-platform GLBs validate without errors/warnings.

The combined transactional save correction passes both browser
paths (82 tests) with all 102 direct-test artifacts byte-identical.
All 31 previous mobile preview packets preserve their byte lengths.

Three serial alternating 120-sample uninstrumented release batches:
neutral scene 4.054 → 4.052 ms, static GLB 4.774 → 4.750 ms,
rigged GLB 5.359 → 5.420 ms; all nine geometry/GLB median changes
within 1.84%. Mobile-host preview and static export in the first
three batches measured +0.93% and +6.19%. To verify the latter,
three more batches reversed the order: +1.73% and +1.37%.
Across six batch medians the mobile preview is 8.921 → 9.025 ms
(+1.16%) and static export 8.736 → 8.989 ms (+2.89%).
The modest one-time export overhead is acceptable for the original
pigment; there is no additional GPU vertex stride or draw call.
These are CPU preparation/export timings, not GPU frame measurements.

Native isolated panel and keyboard checks passed. All 12 previous
GLB exports have only the new sclera color attribute, and 22
native projects are byte-identical. Full native renderer, desktop
tests and Clippy pass.
