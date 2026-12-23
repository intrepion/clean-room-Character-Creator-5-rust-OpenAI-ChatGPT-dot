# Pose-stable original limb coloration

The original skin palette had local face coloration, but skin below the
head used a uniform multiplier. The new original color variation adds
subtle warm knee, elbow and hand regions in bind space. The inverse
above/below-pelvis height transform and shoulder/hip scale keep these
regions tied to anatomical proportions. The existing neutral material
palette remains independent. The multipliers are not pre-baked
illumination, pores, scanned skin, or texture maps.

![Previous (top) and revised (bottom) exposed leg coloration](evidence/limb-tints-legs.png)

![Previous (top) and revised (bottom) exposed elbow coloration](evidence/limb-tints-arms.png)

The test-first regression checks bilateral knee, elbow and hand color
variation and unaffected lower shin; prior flat skin failed the knee
assertion. Posed and recolored characters retain exactly the same
bind-space multipliers. The prior bounded skin, pose invariance and
eyelid tests remain unchanged. All geometry tests and all coverage floors
pass; scene production coverage is 780/780 lines and 72/72 branches.

Independent same-character shorts GLB comparison validates both exports.
Metadata, index arrays, positions, normals and UVs are byte-identical;
1,544 skin color entries change (largest channel difference 16/255).
Other material color arrays are unchanged. Static file size remains
1,324,036 bytes, and both exports validate with zero errors or warnings.
This is a very subtle original material refinement; not a claim of
photorealism or sub-surface rendering.

Both native panel/keyboard workflows, offscreen wgpu and Clippy pass,
as do all 42 actual browser checks, Swift/Kotlin host smoke and software
GLES. All 14 prior project snapshots remain byte-identical. Exact
desktop/mobile preview: 24,315 vertices, 137,868 indices. Native/Wasm
positions within 0.12 micrometres; independent static/skinned
reconstruction within 0.132 micrometres; 34 browser and four mobile
GLBs pass independent validation with zero warnings/errors.

Three alternating uninstrumented release CPU batches on Omarchy:
neutral scene 4.028 → 4.061 ms (+0.8%); common 5.292 → 5.334 ms (+0.8%).
[Raw results](evidence/limb-tints-benchmark/).
