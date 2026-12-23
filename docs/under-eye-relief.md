# Lower orbital relief

The original continuous facial surface now has bilateral tear-trough
relief. Each shallow depression travels from the medial lower orbit
outward and downward toward the upper cheek. A compact window and
squared sine taper avoid abrupt discontinuities; the centerline follows
the existing eye-spacing morph rather than fixed atlas coordinates.
The lower eyelid is reattached to the refined surface. No topology,
project schema, controls, assets or dependencies were added.

The test was written before the geometry: the two intended neutral
curvature samples measured -0.152 and -0.369 mm before; after they
measure +1.761 and +0.519 mm on both sides. Narrow and wide eyes move
the trough in the corresponding direction. The closed, oriented atlas,
UVs, eye/lid attachment, expression, rig reconstruction and combined
pose tests continue to pass. Geometry position coverage is 261/261
instrumented production lines and 26/26 branch outcomes; other geometry
floors pass unchanged. Geometry Clippy passes.

![Lower orbital relief before and after, three angles](evidence/under-eye.png)

The diagnostic is an independent CPU rasterization, not a claim of
photorealism. Neutral static and rigged GLBs have zero Khronos validator
errors or warnings; independent skin reconstruction agrees within
0.087 micrometres. The direct browser suite passed both hosting paths
(72 tests). All 74 GLBs differ only in facial skin and attached
eyelid/lash geometry or color; maximum position delta 3.405 mm;
28 project files are exact. Swift and Kotlin host tests passed:
68 GLBs have the same restricted changes, 53 project/camera files
unchanged; shared preview 24,958 vertices and 138,864 indices matches
desktop packing exactly. Existing GLES checks passed; neutral
same-camera face comparison changed 461 pixels with software rendering.
No physical-device or Blender verification is claimed.

Independent native/Wasm static geometry agrees to 0.120 micrometres
on the neck-width project; both independently reconstructed rigged
exports agree with their static exports to 0.087 micrometres.
All four cross-platform GLBs validate without errors or warnings.

The combined transactional browser-save correction and geometry
passed 41 browser tests at each hosting path (82 total); all 102
direct-test artifacts matched byte for byte.

Three alternating serial 120-sample uninstrumented release batches on
Omarchy ARM64: neutral scene 4.089 → 4.055 ms, static GLB 4.718 →
4.773 ms and rigged GLB 5.433 → 5.441 ms. Across neutral, common
and posed-hands workloads all nine median changes stayed within 1.17%.
CPU preparation/export measurements, not display FPS. The benchmark
executable grew 8 bytes; exports preserve their byte lengths.

Isolated native Wayland panel and keyboard smoke pass, including
save/reopen and rigged/expression export. All 12 native GLBs changed
only the expected facial surfaces, maximum 3.405 mm; all 22 native
project files match the previous build exactly. Full renderer and
desktop tests and Clippy pass.
