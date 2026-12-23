# Independent neck width and girth

A new signed body morph adjusts the neck's transverse width and
front-to-back thickness without moving the vertical profile. The
deformation tapers smoothly to zero at the shoulder base and below
the mandible. Head proportions, limbs and other facial controls remain
independent. At an authored mid-neck ring, the measured transverse
widths are 69.13, 90.00 and 110.87 mm for narrow, neutral and wide.
Front-to-back extents are 71.83, 89.21 and 106.59 mm.

![Narrow, neutral and wide original neck profiles](evidence/neck-width.png)

The new canonical V16 project (FWRIGHTG, 111 bytes) is used only when
neck width is non-neutral. Older V1–V15 files retain their exact
encoding. Resetting the field returns the applicable prior format.
The 23rd morph is classified in the Body group on desktop, browser and
mobile-client sources.

The test-first girth fixture failed before geometry support and now
verifies both axes change while the head/shoulder rings remain exact,
all vertical positions, UVs and topology remain unchanged, and the
deformation is finite. Three fitted-outfit states with body-mass and
height morphs plus head yaw retain the topology and unrelated mesh
positions; clearing the new morph returns the exact starting export.
Both direct Chromium routes passed 36 tests each and all 96 previous
project and GLB artifacts are byte-identical. Swift and Kotlin
host integration and software GLES face-view tests pass, with all 143
previous native host project/GLB/preview/camera artifacts exact.
New 24,958-vertex preview matches desktop packing; the independently
reconstructed skinned GLB agrees within 0.087 µm. Browser and host
projects match exactly; independently produced native/Wasm geometry
agrees within 0.120 µm in position. Khronos validator reports zero
errors and warnings. No new dependencies.

Core coverage: engine 375/375 measured lines and 146/146 branch
outcomes; headless 133/133 and 54/54. Geometry position module
249/249 and 24/24; existing remaining geometry and mobile coverage
floors pass unchanged.

## Release CPU benchmark

Three alternating serial runs of 120 samples each in uninstrumented
release builds on Omarchy ARM64. Median of batch medians for the six
ordinary neutral/common scene, static GLB and rigged GLB workloads
changed by at most 0.62%. For the new `--neck` workload, narrow/wide
scene preparation took 4.007/3.979 ms, static GLB 4.655/4.669 ms and
rigged GLB 5.323/5.275 ms. These are CPU preparation/export measurements,
not displayed frame rates. Raw timing and fixture reports are included.

The combined transactional browser-save correction and neck-width control
passed 41 tests in each browser hosting path (82 total); all 102
direct-test project and GLB artifacts were byte-identical. Updated
desktop panel coverage is 531/531 lines and 98/98 branch outcomes.
The renderer, mobile, browser and desktop session coverage floors
remain passing. Core, geometry, browser bridge and mobile Clippy pass.

Native isolated Wayland panel and keyboard smoke both pass, including
neck edit, exact undo, save/reopen, export and unchanged outputs for
all 32 earlier native project/GLB artifacts. Full renderer tests,
desktop tests and Clippy pass.
