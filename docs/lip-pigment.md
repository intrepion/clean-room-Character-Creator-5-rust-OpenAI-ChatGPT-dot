# Original soft vermilion pigment

The original lips used a hard-edged, solid-color material. Upper and
lower lip surface multipliers now taper gradually to the exact local
bind-space skin color at the outer rim and mouth corners, with slightly
different natural central tones. The closed-mouth division retains its
original separate material. The palette remains independent of the lip
fullness, smile and head pose; no baked illumination or image texture
was added.

![Previous solid lips (top) and revised soft pigment (bottom)](evidence/lip-pigment.png)

The test-first regression rejected the former uniform material. Tests
now verify both lip rims, bounded central pigment, and unchanged
bind-space colors under posing and a different skin palette. All
geometry tests pass; production scene coverage 912/912 lines and
84/84 branch outcomes. All prior coverage floors remain.

Independent same-full-lip-character GLB comparison shows exact geometry,
normals, UVs and index data for all twelve parts, exact material/colors
for the eleven non-lip parts, and 264 original lip color multipliers.
Static file 1,408,388 → 1,409,592 bytes (1,204 bytes added); both
independently validate with no errors or warnings. No geometry,
part count, draw, save format or dependency changes.

Both actual browser paths passed all 44 checks. The ten earlier browser
project snapshots and sixteen prior Swift/Kotlin project snapshots
are byte-identical. Thirteen prior Kotlin static/rigged GLB exports retain
exact geometry, all non-lip materials and colors, and rig/weight data.
The new bind-space tint matches in Swift/Kotlin host previews and the
actual software GLES renders. All 38 browser and four mobile GLBs
independently validate with zero errors or warnings; native/Wasm
positions match within 0.12 micrometres and static/skinned reconstruction
within 0.132 micrometres. No device claims.

Both actual isolated native viewport workflows, offscreen wgpu and
Clippy passed. Desktop and mobile preview packets match exactly
(24,546 vertices, 136,632 indices).

Three alternating uninstrumented release CPU batches on Omarchy:
neutral scene 3.916 → 3.921 ms (+0.1%); common scene 5.128 → 5.167 ms
(+0.8%). This measures CPU scene construction, not physical-GPU frame time.
[Raw results](evidence/lip-pigment-benchmark/).
