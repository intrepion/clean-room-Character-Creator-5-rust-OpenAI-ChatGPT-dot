# Original expressive nasolabial contour

The continuous head atlas now includes a shallow paired crease
running from each nasal ala outward toward the corner of the
mouth. It tapers at both ends, follows nose and mouth width,
and becomes more pronounced with the existing positive smile
parameter. The adjacent rim is subtly raised. Original lips and
lip-division ribbons continue to follow the sculpted surface.
This is a small contour refinement, not a photorealistic wrinkle
system, open oral cavity, or a replacement anatomical mesh.

![Original neutral, smiling and frowning cheek-to-mouth contour](evidence/cheek-fold.png)

The test-first regression measured neutral upper/lower fold
depth 0.055 / -0.119 mm before the change; after, the paired
concavity is 1.477 / 1.205 mm. The central crease measures 2.162
mm with a full smile and 1.267 mm with a full frown. Existing
face, nose, cheek and extreme morph tests passed; the original
atlas connectivity and UVs are preserved. Geometry lib coverage
is 236/236 lines and 18/18 branch outcomes.

Independent static/rigged GLB comparison for neutral, smiling
and frowning fixtures verifies unchanged topology, UV, rig and
materials, with position/normal and existing skin tint differences
only in the lower face and attached lips/division. All six
diagnostic GLBs validate with zero errors/warnings. No dependencies,
draw calls, vertices, or saved fields were added.

A second regression measures the fold's strongest discrete
curvature moving one atlas column outward with wider noses
and two atlas columns with wider mouths, mirrored on both sides.

All 62 browser tests (31 per hosting path) and the Swift/Kotlin
host integrations passed, including the isolated software GLES
renderer. All 54 prior browser GLBs and all 50 prior mobile GLBs
change only permitted lower-face geometry or associated color;
18 browser and 44 mobile project/camera artifacts remain exact.
Twenty-three prior preview packets retain exact vertex/index
counts and index bytes.

The smiling V7 project is byte-identical between both browser
hosting paths and mobile hosts, and the browser static/rigged
GLBs match across root/subpath. Native/Wasm positions agree to
0.12 µm and skin reconstruction to 0.087 µm. The smiling
preview packet independently matches its GLB exactly, with
24,958 vertices and 138,864 indices. All 27 browser GLBs and
both new mobile V7 GLBs validate with no errors/warnings. No
physical mobile-device acceptance is claimed.

Both complete native desktop panel and keyboard workflows,
offscreen renderer and Clippy passed. All eight previous native
GLBs change only the allowed lower-face attributes, and 14
previous native project files remain byte-identical. Of 45
previous GLES frames, 38 change with the largest difference
555 pixels; the rest remain pixel-exact.

Three alternating uninstrumented Linux ARM64 release batches
measured neutral scene 4.109 → 4.109 ms (+0.01%), common scene
5.528 → 5.460 ms (-1.24%), hands scene 5.544 → 5.445 ms
(-1.78%). These small timing differences are not a claimed
speedup. All fixture fingerprints and mesh counts are identical;
GLB size changes are at most four bytes of JSON due to
position bounds and formatting. CPU scene costs are not FPS.
