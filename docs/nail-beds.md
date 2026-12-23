# Original fingernail-bed coloration

The connected hand cage now carries an authored color gradient on the
dorsal last two rings of each finger and thumb. The palm-facing ring
vertices, proximal phalanges and tip remain ordinary skin. The
gradient uses the original digit guide coordinates before skeletal
posing, so it follows fingers through morphs and posed hands without
extra geometry, materials, texture files, dependencies or draw calls.

This is a subtle pigment pilot, not yet raised nail plates or a
separately editable nail material. The earlier tint range (225–255)
is preserved: the first candidate violated that regression, and the
final blend is bounded rather than weakening the test.

![Before and after dorsal fingertip pigment from three angles](evidence/nail-beds.png)

The test finds all ten generated digit tips through the public
standing mesh and compares distal dorsal color to the palmar side
for neutral and extreme mass/shoulder/leg proportions. Exact tint
bytes are stable across applied finger/thumb poses and skin palette.
All geometry tests, formatting and Clippy pass; scene production
coverage is 942/942 lines and 88/88 branches, all existing floors pass.

Independent before/after precise-edit GLBs: 92 skin vertex color
entries changed by at most 26/255; metadata and all other buffer bytes
are exact, including topology and normals. Static GLB size remains
1,409,616 bytes. The two actual Swift and Kotlin/JNI host workflows,
software GLES and independent validator pass with no errors/warnings.

All 48 browser checks pass in actual Chromium on root and subpath
hosting. Twelve previous browser and eighteen previous mobile
snapshots are byte-identical; all 42 previous browser and 30 mobile
GLBs retain exact metadata and non-skin-color buffers. All 42 browser
GLBs and four representative mobile GLBs validate without errors or
warnings. Independent static native/Wasm positions match within
0.12 µm, and independent posed skin reconstruction within 0.14 µm.

Both isolated native panel and keyboard interaction workflows passed,
including save/reopen, fine edit and undo, and exact reopened exports.
The offscreen renderer and Clippy passed. The new desktop packet
matches the mobile packet exactly (24,546 vertices, 136,632 indices).
Three serial interleaved uninstrumented release batches on Omarchy:
common scene median 5.310 → 5.326 ms (+0.3%), hands 5.283 → 5.307 ms
(+0.5%), neutral 4.049 → 3.972 ms (−1.9%). These are CPU scene
regeneration costs, not physical GPU frame times.
