# Original frontal hairline contour

The original crop's front edge formed two sharp local peaks on either
side of the forehead. The new bind-space contour blends a shallow
frontal arc into the side and nape with a smooth transition. Short and
swept styles retain different front heights and crown relief; the
ear notch, part, pigment choices and positive scalp clearance are
preserved. This is still an original sculpted hair shell, not individual
hair strands or a claim of photorealism.

![Before (top) and after (bottom), independent software GLB diagnostic](evidence/frontal-hairline.png)

The regression first failed on the old frontal profile (peak
1.72937 m, center 1.71699 m). The refined front passes a 12 mm
upper bound from the center across the frontal samples, retaining
6.18 and 8.72 mm rises at the left and right temple sample locations.
The full original hair tests passed, including clipping, ear clearance,
morphed-head attachment, shared atlas indices, crown groove and pigment.
The independent neutral GLB comparison found all thirteen non-hair
primitives, materials and nodes unchanged. Hair is clipped to the
new contour, so its vertex/index count changes; the fixed rest-cage
topology and storage format do not. The neutral export passed the
Khronos validator with no errors or warnings.

The final refactor produced exactly the same neutral GLB and diagnostic
as the tested contour. The independent comparison also preserved all
non-hair primitives and inverse bind matrices in a posed skinned GLB
and in an expression-target GLB, including unchanged hair joint
weights. Both passed the validator with no errors or warnings.
Geometry coverage is 152/152 lines and 14/14 branch outcomes in the
hair source; all remaining geometry sources retain their coverage
floors. All geometry tests and strict Clippy passed.

Both actual browser hosting paths passed all 45 checks each, and
the integrated build with transactional save protections passed 50
checks each. The 132 direct browser artifacts are unchanged between
direct and integrated builds. Compared with the previous milestone,
38 projects and four fixed shape cages stayed byte-identical; all
90 other GLBs differ only in the clipped hair primitive. All 94 GLBs
independently validate with zero errors and warnings.

Swift and Kotlin host tests both passed, with exact shared outputs.
All 46 previous project files, 28 camera packets and four fixed cage
exports remain byte-identical; the other 88 GLBs changed only hair.
All 92 GLBs validate with zero errors and warnings. The software GLES
test suite passed; preview packing independently matches the exported
mesh for every paired fixture. No physical GPU or device claim.

![Software GLES mobile face view](evidence/mobile-frontal-hairline.png)

Both isolated native mouse and keyboard workflows, offscreen renderer,
desktop tests and strict Clippy pass. All 38 previous project snapshots
and four cage GLBs remain byte-exact; 12 ordinary native GLBs change
only sculpted hair. All 16 native GLBs independently validated without
errors or warnings.

![Native raw-wgpu face view](evidence/native-frontal-hairline.png)
