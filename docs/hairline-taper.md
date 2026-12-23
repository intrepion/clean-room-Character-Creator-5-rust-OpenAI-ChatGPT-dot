# Original scalp edge taper

The clipped hair shell used to stand about 2.5 mm away from the original
scalp even at the exposed hairline. The cut edge now tapers to about
0.9 mm, blending smoothly into the unchanged clearance and lock relief
at the crown. A small lift around the temples retains the existing
short-style forehead and recession targets. All four styles keep their
original contour families and independent colors.

![Previous (top) and updated (bottom) blond swept style, three angles](evidence/hairline-taper.png)

A test independently resolves the fractional hair UV coordinates back to
actual skin triangle edges and measures the distance to the corresponding
interpolated scalp point. It rejected the previous default style (90th
percentile 2.509 mm); the new four styles cover 236, 259, 269 and 239 edge
samples with 10th percentile 0.900 mm and 90th percentile 0.907–0.913 mm.
The existing temple-recession test caught an unintended loss of height
from tapering; the authoring contour was adjusted instead of relaxing that
check. All seven hair checks pass including extreme morph attachment,
nondegenerate cut triangles, ear clearance, color independence and UV seams.
Hair coverage is 127/127 lines, 8/8 branches; all other floors unchanged.

Independent static export comparison of the same blond swept character
shows all ten non-hair parts retain identical positions and indices. The
new contour clips 12 fewer hair vertices and 78 fewer hair indices
(26 triangles); export shrinks from 1,407,584 to 1,406,840 bytes. No save
format, runtime dependency, draw, or other asset changes. This is a
sculpted scalp refinement, not individual simulated strands.

All final 42 actual browser checks and native panel/keyboard smoke passed,
as did offscreen wgpu, Clippy, Swift and Kotlin/JNI hosts and software GLES.
All 14 preceding mobile project snapshots remain byte-identical. The
colored mobile and desktop packets match exactly (24,315 vertices, 137,868
indices), independent static/skinned reconstruction matches within 0.087
micrometres, cross-native/Wasm static export matches within 0.12
micrometres and all 34 browser/4 mobile exports have zero validator errors
or warnings. CPU benchmark: neutral scene 3.941 → 4.004 ms (+1.6%); common scene 5.199 → 5.202 ms (+0.1%). [Raw results](evidence/hairline-taper-benchmark/).
