# Original almond-shaped lid contour

The upper eyelid arc now peaks toward the medial side of the eye and
the lower arc deepens toward the lateral side. The curves mirror around
the facial centerline while retaining the original canthus positions,
slight tilt, attachment ring, eye opening, coordinated gaze, and closed
blink seam. This is a localized refinement, not a new mesh or control.

The regression initially measured zero upper/lower bias when the
canthus tilt was subtracted. After the change the upper medial bias
is 0.810–1.216 mm and lower lateral bias is 0.722–1.083 mm, across
narrow/neutral/wide eye spacing and opening, on both sides. All
geometry tests and Clippy pass, including closed-lid pupil coverage,
turned eye coverage, attached lashes, and exact expression GLB
reconstruction. Scene coverage is 1468/1468 measured production lines
and 142/142 branch outcomes; existing other floors are unchanged.

![Original eyelid arc before and after, three angles](evidence/lid-contour.png)

Neutral static and rigged exports both validate with zero errors and
warnings; independent reconstruction agrees within 0.087 micrometres.
Swift and Kotlin native host tests pass. Comparing 68 mobile-host
GLBs: 64 changed only eyelid/lash surface positions, normals or pigments;
four were exact, maximum position delta 0.802 mm. All 53 prior project
and camera artifacts are byte-identical. There is no new dependency,
format version, geometry count or rig change. The diagnostic is software
rasterization, not a photorealism or physical device claim.

The browser runtime suite passes in both hosting paths (72 tests).
74 GLBs were compared, 68 changed only expected lid/lash attributes,
six were exact; maximum delta 0.875 mm. All 28 project files match
exactly. Native/Wasm static geometry agrees within 0.120 micrometres;
both reconstructed rigged exports agree to 0.087 micrometres. All four
GLBs validate with zero errors/warnings. The mobile preview exactly
matches desktop packing (24,958 vertices, 138,864 indices);
the software GLES face framing changed 108 pixels in the same
camera view, and all existing GLES regression checks pass.

With the transactional browser-save correction, all 82 combined
browser tests pass, and all 102 direct-test project and GLB
artifacts match byte for byte.

Three serial alternating batches of 120 uninstrumented release samples:
neutral scene 4.055 → 4.054 ms, static GLB 4.799 → 4.768 ms and
rigged GLB 5.439 → 5.410 ms. Across all nine common/neutral/posed
hand workloads, median changes stayed within 0.79%. Executable
growth is 8 bytes, GLB byte lengths unchanged. CPU preparation and
export measurements only, not displayed frame rates.

Direct neutral export comparison confirms inner and outer canthus
vertices and the complete outer attachment ring are byte-identical
for both eyes.

Native isolated Wayland panel and keyboard regressions both pass,
with all 12 GLBs restricted to lid/lash changes (maximum 0.664 mm)
and 22 native projects byte-identical. Full renderer/desktop tests
and Clippy pass.
