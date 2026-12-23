# Original fabric hem and side-seam detail

The three original fitted garments now carry subtle matte color
multipliers on their neutral reference atlas. The clipped collar,
cuff, armhole, waist and trouser edges darken toward their boundary;
a restrained side-seam tone follows the lateral surface. The pattern
is quantized to an 8-bit linear RGB multiplier. It is original
painted-in vertex detail, not simulated folds, an actual stitched
edge, or a texture map.

![Original before/after garment color detail](evidence/fabric-detail.png)

The reference mesh determines all values before any shape or pose
deformation. The existing clipped skin anchors, mesh topology,
material base colors, skinning, UVs, project schema and dependencies
remain unchanged. The preview's existing vertex color channel is
reused; each GLB gains a normalized COLOR_0 attribute on the top and
bottom garment only. Test-first coverage verifies bound opaque
multipliers, visibly darker hem samples, mostly undarkened fabric
and exact tint vectors across substantial morph/pose changes for all
three styles. All older skin anchor and extreme tests still pass.

The neutral static GLB increases from 1,435,384 to 1,454,076 bytes
(+18,692 B), and the rigged GLB from 2,045,148 to 2,063,840
(+18,692 B). This adds only per-garment color bytes and container
metadata: no new geometry or draw calls.

Outfit production coverage is 228/228 lines and 24/24 branch
outcomes; all other geometry floors, Clippy and formatting pass.
Both actual Swift and Kotlin hosts and software GLES pass; 46 prior
mobile GLBs have identical geometry, base material, UV, rig and
every existing attribute, with only the two garment COLOR_0
attributes added. All 43 prior project/camera artifacts are exact.
The new chest preview matches its GLB; skin reconstruction position
error is below 0.087 µm. Four independent mobile GLB validations
report zero errors/warnings. No physical mobile SDK launch is claimed.

Both actual Chromium hosting paths pass all 60 checks. All 50
prior browser GLBs pass the color-only comparison and 16 prior
project files are byte-identical. All 50 final browser and two
diagnostic GLBs independently validate without errors or warnings.
Root/subpath V11 exports are exact and native/Wasm positions agree
within 0.12 µm. Twenty previous mobile preview packets have exact
geometry and index bytes; all changed vertex color bytes are
within the two garment ranges.

![Actual browser views of all three original garment styles](evidence/fabric-outfits.png)

Both actual raw-wgpu native panel and keyboard workflows, offscreen
projection/renderer tests and Clippy passed. Eight previous native
GLBs have only the two additional garment color attributes; all
12 prior saved projects remain exact. The final chest preview packet
matches its raw-wgpu desktop counterpart (24,958 vertices / 138,864
indices).

Three alternating uninstrumented release CPU batches on Linux ARM64
measured neutral scene 4.116 → 4.139 ms (+0.54%), common scene
5.440 → 5.473 ms (+0.62%), and hands scene 5.451 → 5.487 ms (+0.66%).
Fixture fingerprints and geometry counts are exact. These are CPU
scene costs, not displayed FPS.
