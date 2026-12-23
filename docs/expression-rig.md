# Editable eyelid expression rig

The optional Expression rig export (web button, native Face/F11, mobile
client source control, or `export_expression_rigged` example) retains the
current character and pose as its default shape. It adds three named
glTF morph targets: Eyes open, Eyes closed and Alert, all initially at
weight zero. Select one endpoint at weight one to edit the eyelids and
lashes; the 37-joint skeleton retains the head and eye rotations. This
is not a baked animation. Intermediate and combined target weights are
linear approximations; material tint is held at the base shape.

The exporter checks matching material, vertex counts, indices and UVs
before writing an optional expression rig. The ordinary static/rigged
exports and project encoding remain unchanged. As specified by
[Khronos glTF 2.0](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html),
unchanged attributes use zero-initialized accessors rather than storing
large zero-filled buffers. Only changed position/normal deltas are
written. No additional dependencies.

A half-closed, head-turned fixture with separate gaze exports a
2,129,476-byte expression GLB. An independent importer sets each target
to one, applies the deltas before skinning, and matches the corresponding
authored static endpoint within 0.140 µm in position. Each endpoint moves
662 eyelid/lash vertices; no other primitive changes. Zero-weight base
also reconstructs accurately. The Khronos validator reports zero errors
and warnings. Blender import and physical mobile-device UI are not tested.

Both browser paths passed 35 tests each, and Swift/Kotlin native host
exports match exactly. All 90 preceding browser project/GLB files and
141 preceding mobile project/GLB/preview/camera files remain identical.
Geometry coverage: scene 1429/1429 lines, 142/142 branch outcomes; updated
desktop, browser and mobile wrapper coverage remains complete.

The same posed fixture's ordinary rigged GLB is 2,064,228 bytes, so the
optional targets add 65,248 bytes (3.16%). Of 84 target attribute
accessors, 72 are zero-initialized without buffer storage.
Both complete native graphical panel and keyboard regressions passed,
including F11/panel export, reopen and byte-identical re-export. The
independently validated native panel expression export reconstructed
25,694 vertices within 0.203 µm. All 28 prior native project/GLB files
were unchanged. Combined transactional save and expression-export
testing passed 40 browser tests on each hosting path; all 96 direct-test
project and GLB artifacts match. Core, geometry, browser, mobile and
native Clippy passed.

## Release CPU benchmark

Three serial alternating uninstrumented runs of 120 samples on Omarchy
ARM64, using the existing neutral and common posed fixtures:
ordinary scene/static/rigged export median changes range from
-0.91% to +0.46%. The new optional `benchmark_scene --expression`
fixture measures 17.64 ms neutral and 17.66 ms half-closed (median of
three batch medians), versus 5.19 ms and 5.09 ms for their ordinary
rigged exports. This includes preparation and encoding, not displayed
frame rate or physical GPU performance. The optional extra scenes are
generated only when the expression export is requested.
