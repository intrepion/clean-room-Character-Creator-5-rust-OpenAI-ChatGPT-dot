# Original nasal root (nasion) contour

Create a subtle central depression where the forehead joins the
bridge of the nose. The original continuous mesh had a convex
transition at that point. The new bounded shallow sculpt preserves
the independent nose-projection control and the nasal tip and base.

![Previous and revised face, three angles](evidence/nasion-profile.png)

The new geometry test measures the depth relative to a chord
between adjacent cross sections. Initially the recess was −1.323 mm
at minimum nose projection. After the change it is 3.020/3.289/
3.558 mm at minimum/default/maximum projection, and the bilateral
lateral orbital transition remains distinct. All geometry targets
and strict Clippy passed; lib source floor increased to 264/264
lines and 28/28 reported branch outcomes, other floors unchanged.

Independent static/rigged validation returned zero errors and
warnings; reconstructed positions agree within 0.087 micrometres.
Neutral 99 skin positions shift at most 4.8 mm, localized near the
nasal root; attached brows, lids and lashes follow automatically.
The eye sampler changes eyeball coordinates and eye joint translation
only at floating-point precision (sub-micrometre); all other nodes,
topology, rig weights, skin UVs and unrelated parts are exact. The
long sculpted hair fringe also follows the altered skin; its
sampled positions, normals, UVs and colors adapt with unchanged
indices and vertex counts. No project, dependency or mesh-count
changes.

Direct Chromium passed 38 tests at root and 38 at project subpath;
all 78 GLBs passed the limited semantic comparator and 32 project
files were exact. Swift/Kotlin host smokes passed; 72 native exports
have the same allowed changes, 39 projects and 16 camera fixtures
byte-exact. All 32 independently compared preview packets match their
GLB, and actual desktop packer exactly matches neutral mobile packet
(24,959 vertices, 138,870 indices). GLES software rendering passed.
Browser/mobile V17 project exact, static positions within 0.060 µm,
rigged reconstruction within 0.087 µm; all four cross-platform GLBs
validate with zero errors or warnings. Physical mobile, GPU and Blender
acceptance are not claimed.

Three serial alternating uninstrumented 120-sample release batches:
neutral scene 4.021→4.006 ms, static GLB 4.743→4.730 ms, rigged GLB
5.389→5.363 ms. All nine median changes were within 0.48%; benchmark
executable shrank 24 bytes. These measure CPU preparation and export,
not displayed FPS.

The combined transactional-storage browser suite passed 43 tests
at the root and 43 at project subpath; all 110 direct browser
project and GLB artifacts remained byte-identical.

Both complete isolated native panel and keyboard suites passed,
as did all renderer and desktop tests and strict Clippy. All 32
previous native project artifacts were byte-identical; all 12
earlier native GLB exports passed the scoped semantic comparator.
