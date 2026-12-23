# Original swept crown parts

The two swept scalp-shell styles now have a shallow, mirrored
diagonal crown groove. A compact Gaussian lowers the raised hair
volume locally, keeping positive clearance, the existing clipped
hairline, topology, UVs, material, tint and skinning. The short crop
and silver crop are byte-identical. No new dependencies, textures,
vertices, draw calls or saved parameters.

![Before and after original brown and auburn crown parts](evidence/hair-part.png)

Test-first regression: the old brown sweep clearance was 19.78 mm
at the proposed part and 18.94 mm adjacent, with no groove.
New brown clearance is 10.65 mm versus 18.87 mm adjacent; auburn
9.83 mm versus 17.99 mm. These are measured mean distances
from matched scalp-atlas vertices. Existing hairline and extreme
shape tests retain their guarantees. Hair module coverage is
131/131 lines and 10/10 branch outcomes.

The independent GLB comparison confirms the neutral crop and silver
crop have byte-identical static and rigged files, while both swept
styles change only the hair positions and normals; skin, joints,
UVs, material colors, index topology and other primitives are
unchanged. This is a groove in the original sculpted shell, not
a simulated or open scalp part.

All 62 browser checks (31 each root and subpath) passed. All 54
previous browser GLBs are either byte-exact or hair POSITION/NORMAL
only (four changed); 18 project files are exact. Root/subpath
swept V8 projects/exports match exactly and the native/Wasm
positions agree to 0.12 µm; static/rigged skin reconstructs
within 0.087 µm. Twenty-seven browser GLBs and eight independent
diagnostic GLBs validate with zero errors/warnings.

Swift/Kotlin native host integration and software GLES passed. Of
50 previous mobile GLBs, only four swept-hair GLBs change; 44
project/camera artifacts remain exact. Of 23 old preview packets,
two change only positions/normals; all color and index bytes
remain exact. Two of the 45 GLES images change. The swept V8
preview matches the independently parsed GLB exactly (25,397
vertices and 141,360 indices), and both new V8 GLBs independently
validate. No physical device acceptance is claimed.

Both complete actual native editor panel and keyboard workflows,
offscreen renderer and Clippy passed. All eight prior native
GLBs with swept hair change only its positions/normals, and all
14 prior native project files remain byte-identical.

Three alternating uninstrumented Linux ARM64 release batches
measured neutral scene 4.086 → 4.092 ms (+0.13%), common scene
5.425 → 5.446 ms (+0.40%), hands scene 5.434 → 5.452 ms
(+0.32%). All fixture fingerprints and counts remain identical.
Neutral/common export sizes unchanged; the hands rigged GLB
is four bytes smaller due to JSON extrema formatting, with
identical binary layout. These are CPU scene costs, not displayed FPS.
