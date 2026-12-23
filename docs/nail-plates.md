# Original distal fingernail plates

The ten fingertips have independently editable closed, thin original
nail plates on the dorsal faces of the last two finger rings. The
top is placed 0.55 mm above the exact dorsal cage triangle vertices,
and the bottom 0.12 mm beneath, leaving the plate seated against the
skin. The original angular cage is still simple; the rounded free
edge and refined cuticle surfaces remain future work.

Each plate adds 12 vertices and 20 triangles, for 120 vertices and
200 triangles total. A shared natural keratin material (roughness
0.42) has its own subtle pigment gradient and independent GLB
primitive; there are no new textures, dependencies, file formats or
joints. The original bind skin and all previous material primitives
are unmodified. The exported mesh has 13 primitives rather than 12.

![Original dorsal plates compared to pigment-only at close range](evidence/nail-plates.png)

The authoring guides register the offset plate vertices against the
same fully weighted distal joint as their skin anchors. This does
not change the original digit bounds or body weight assignment.
The regression test checks ten closed consistently wound positive
volumes, all surface normals and dorsal skin anchors, plus stable
0.55 mm plate-to-skin distance throughout bilateral finger/thumb
curls, including extreme mass, shoulder and leg morphs.

The initial missing-plate test failed and passes with the added
geometry. An initial cross-native/Wasm comparison also rejected
tiny shell-edge normals (1.07e-5 exceeded the existing 1e-5 gate).
The final implementation reuses the broad original skin normals at
the exact anchors, rather than weakening the comparison. The exact material inventory now asserts the original
12 parts plus the new plate part, rather than loosening the count.
All measured geometry source coverage remains 100%: body 509/509
lines, 52/52 branch outcomes; pose 267/267, 44/44; scene 992/992,
90/90. All other coverage floors, formatting and Clippy pass.

The precise-edit static GLB grows 1,409,616 → 1,417,348 bytes
(+7,732 B). It has 24,666 vertices, 45,744 triangles, 13 materials,
and independently validates with zero errors/warnings. Nineteen
prior mobile project files preserve exact bytes, while all 30
previous static/rigged GLBs preserve all 12 old primitives,
original material data, rig hierarchy, matrices and vertex weights.
Every new rigged nail vertex is entirely bound to its matching
distal bone. Both Swift/Kotlin host checks and software GLES pass.

All 48 actual Chromium checks pass on both hosting paths. The 12
previous browser snapshots are byte-identical, and all 42 browser
GLBs preserve the twelve prior primitives and existing rig weights.
All 42 validate without warnings/errors. The final native/Wasm
comparison preserves the existing tolerance: position difference
at most 0.12 µm and normal difference at most 2.15e-6. Independent
rigged skin reconstruction is within 0.14 µm. These are measured
software-host results, not Blender, mobile SDK or physical-device
acceptance.

Both actual isolated native panel and keyboard workflows, offscreen
renderer and Clippy passed. The desktop packet matches the Kotlin
preview exactly (24,666 vertices and 137,232 indices). Three serial
interleaved uninstrumented release batches on Omarchy, CPU scene
regeneration medians:

- common: 5.265 → 5.316 ms (+1.0%)
- neutral: 3.977 → 4.003 ms (+0.7%)
- hands: 5.276 → 5.330 ms (+1.0%)
