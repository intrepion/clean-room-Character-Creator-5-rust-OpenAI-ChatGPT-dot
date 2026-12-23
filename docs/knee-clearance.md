# Original bent-knee clothing clearance

At a deep knee bend, the compressed rear surface could carry parts of the
fitted trouser shell through nearby skin triangles despite the nominal 4 mm
rest clearance. The test-first 95-degree left bend reproduced 106 pairs.
Spread the knee's existing skinning transition across the posterior region of
the joint, retaining the original weights toward the front of the knee. The
physical transition width is preserved for short legs instead of shrinking
in proportion to their length. The joint hierarchy, rest anatomy, materials,
topology and project format remain unchanged.

![Independent software render of the same left knee bent 95 degrees before and after](evidence/knee-clearance.png)

All 104 targeted checks pass across outfits, presets, shape corners and
intermediate height/hip/leg/thigh values at 60 and 95 degrees. The [36-file
independent report](evidence/knee-clearance-matrix.json) shows skin/bottom
strict crossing pairs falling from 1,284 to zero, with all other measured
categories unchanged: 2,270 skin/top, 162 skin self and 114 top self. No
per-file category worsened. Counts are summed over fixtures, not unique
physical collision points. The detector excludes touching, coplanar,
shared-vertex and near-boundary intersections; untested poses and true cloth
simulation remain outside this result.

The 12 rest static exports remain byte-identical and all 48 project files
remain exact. The 96 static/rigged GLBs independently validate without errors
or warnings. The scoped comparison allows only skin/bottom knee joint and
weight changes in rigs, and corresponding position/normal changes in posed
static files. Indices, UVs, materials, inverse binds, rig nodes and other
primitives remain exact. Maximum actual pose vertex displacement in the
matrix is 11.224 mm. Independent reconstruction of all 48 rigged/static
pairs matches within 0.222 micrometres in position components and 1.948e-7
in normal components. See the existing `export_limb_pose_probe` and
`posed_garment_crossings.py` tools for reproduction.

The full geometry tests, strict Clippy, formatting and all existing coverage
floors pass (pose 386/386 measured lines, 56/56 branch outcomes). Swift/Kotlin
native host and Linux renderer/desktop unit tests plus strict Clippy pass.
The 52 prior mobile projects and 28 camera records remain byte-identical;
98 host GLBs pass the scoped comparator and independent validator. Software
GLES tests passed (6 of 41 preview packets changed).
Both browser hosting paths passed all 48 tests each in isolated Chromium.
All 44 prior project files and 106 GLBs passed the scoped comparator
(54 byte-identical GLBs); the other 52 changed only the documented knee
deformation attributes, with a maximum displacement of 11.012 mm. All 106
GLBs independently validate with zero errors or warnings. The two isolated
software Wayland native interaction suites (panel and keyboard) also
passed, including input, save/reopen, GLB export, resize and close. All
44 prior native project files match byte for byte; 16 exported GLBs pass
the scoped comparator and independent validator (4 byte-identical).
No physical GPU/device or Blender verification is claimed.

## Uninstrumented CPU preparation and export measurements

Three interleaved 120-sample release batches on Omarchy, using identical
neutral/common deterministic fixtures and no concurrent local builds or
render checks. Median of batch medians:

| Fixture | Scene before → after | Static GLB before → after | Rigged GLB before → after |
|---|---:|---:|---:|
| Neutral | 4.082 → 4.020 ms | 4.721 → 4.748 ms | 5.430 → 5.432 ms |
| Common | 5.293 → 5.346 ms | 5.986 → 6.050 ms | 5.411 → 5.438 ms |

All six median differences are within 1.5%; no meaningful performance
change is established. Benchmark executable 871,120 → 871,144 bytes.
These are CPU preparation/export timings, not display FPS.
[Raw samples](evidence/knee-benchmark/).
