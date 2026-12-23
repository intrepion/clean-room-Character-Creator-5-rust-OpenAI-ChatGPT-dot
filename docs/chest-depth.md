# Independent chest depth

Chest Depth changes the front/back ribcage profile, not shoulder or
waist width or the arm and leg lengths. It is an original shape control,
not a copied body model. The authored eleven torso rings use a tapered
profile with up to ±24% local depth at the central ribcage, fading out
toward the neck, waist and side sockets. The deformation is applied
after shoulder-junction relaxation so the arms, head, waist and legs
stay exact. Existing topology and UVs remain unchanged, normals are
recomputed, and fitted clothing follows the same skin anchors. The
neutral extra field takes the original no-op path.

![Shallow, neutral and deep ribcage silhouettes](evidence/chest-depth.png)

V11 uses the existing bounded signed integer morph and undo/redo path.
The 99-byte FWRIGHTB snapshot exists only when chest depth is nonzero.
Resetting the control restores the appropriate earlier canonical
project format and replay fingerprints. No new dependency. Native
Body group now contains eight shape fields; the browser and Swift and
Kotlin controls expose the same field.

Core tests validate both bounds, malformed canonical V11, preserving
earlier V10, rejection by prior replay headers, and independent
positive/negative chest depth with unchanged limb/head positions.
All geometry tests, including the existing extreme full-shape garment
anchors, passed. Core coverage: engine 327/327 lines and 94/94 reported
branch outcomes, CLI 113/113 and 44/44, storage 76/76 and 12/12.
Geometry body 532/532 and 58/58, pose 298/298 and 48/48, scene 992/992
and 90/90. Desktop session 165/165 and 12/12, panel 479/479 and 78/78.
Browser bridge 83/83 and 8/8, mobile ABI 127/127 and 32/32,
preview 56/56 and 24/24. All existing floors retained or raised.

Swift and Kotlin host integration passes including V11 save/reopen,
V10 and neutral reset, exact static/rigged GLBs and preview packets.
All 83 previous mobile project, preview, static/rigged export, and
camera artifacts remain byte-identical. Software GLES checks including
the new fixture pass; all four new mobile and three diagnostic static
GLBs independently validate without errors/warnings. These host checks
do not claim native iOS/Android SDK or physical-device testing.

Both actual Chromium hosting paths passed all 27 tests each. The V11
save, reload, reset, undo and protected import paths pass, including
preservation of the V10 snapshot; all 60 prior browser project/GLB
artifacts remain byte-identical. All 50 browser GLBs validate without
errors/warnings. Both hosting paths produce exact matching V11 files.
The browser and Swift/Kotlin host V11 projects match byte-for-byte;
native/Wasm static mesh maximum position difference is 0.12 µm,
and independent skinned reconstruction within 0.087 µm.

Both actual software-rendered native panel and keyboard workflows
passed, including saving and undoing the V11 control, and all 20
previous native project/GLB artifacts remained exact. Desktop raw
wgpu preview packing matches the mobile V11 packet exactly (24,666
vertices, 137,232 indices); offscreen tests and Clippy pass.

Three serial alternating uninstrumented Omarchy ARM64 release runs
(120 samples per operation, median of batch medians): common scene
5.335 → 5.345 ms (+0.19%), neutral 4.070 → 4.108 ms (+0.94%), hands
5.339 → 5.363 ms (+0.47%). Existing fixture bytes are identical.
These are CPU geometry timings, not GPU frame measurements.
