# Original nasal base and alar detail

The original paired nasal depressions are preserved. A narrow central
columella separates them beneath the nasal tip, with a modest bilateral
alar-to-cheek fold on the outer edge. These are continuous sculpted
surface features scaled by existing nose width and projection, not
open nostril canals or an external texture.

![Previous (top) and revised (bottom) nose from three angles](evidence/nasal-detail.png)

The test-first neutral cross-section detected the old columella
(-1.273 mm relative to adjacent rings) and alar crease (0.324 mm).
The new same-atlas relief measures 2.773 mm and 2.569 mm respectively
on both sides; both exceed the 1.2 mm acceptance threshold. Existing
nasal recess, philtral and other geometry tests are unchanged and pass.
Bust production coverage is 228/228 lines and 16/16 branch outcomes;
all other floors remain.

Independent same-neutral-character exports retain exact material,
UV and index arrays for all twelve parts. Only 94 skin positions move
more than 0.1 micrometres (maximum 5.800 mm); the attached lip
surface follows within 0.134 micrometres and the remaining non-skin
positions within 0.015 micrometres. Static GLB size is unchanged at
1,409,596 bytes; both validate with zero errors or warnings. No change
to the project format, dependencies, topology or number of draw calls.

Both actual browser hosting paths pass all 44 checks, including the new
v9 lip-fullness workflow; all ten prior browser and sixteen prior
Swift/Kotlin host project files are byte-identical. Swift/Kotlin host
and software GLES pass; all 38 browser and four mobile GLBs
independently validate without errors or warnings. Native/Wasm
positions match within 0.12 micrometres and static/skinned reconstruction
within 0.132 micrometres. These are host checks, not mobile device tests.

Both isolated native window workflows, offscreen wgpu and Clippy pass.
Desktop/mobile preview matches exactly (24,546 vertices, 136,632 indices).
Three alternating uninstrumented release CPU batches on Omarchy:
neutral scene 3.938 → 3.991 ms (+1.3%); common scene 5.206 → 5.313 ms
(+2.1%, or 0.107 ms). These added smooth local anatomical functions cost
time only when regenerating the scene, not a new draw call.
[Raw results](evidence/nasal-detail-benchmark/).
