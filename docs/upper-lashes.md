# Original individually tapered upper eyelashes

Forty-two original, three-sided tapered lash wedges are rooted directly
in the existing upper lid rim vertices, with modest length variation and
an outward/upward curl. They share the eye-opening and spacing morphs,
head pose and the hair color palette. The shape is intentionally subtle,
with no opaque lash decals, external artwork or added dependency.
They are a separate editable GLB material primitive.

![Previous (top) and revised (bottom) eyes at three angles](evidence/upper-lashes.png)

The new regression first failed because the lash part did not exist.
It now verifies every root against the corresponding lid vertex,
taper, length, unit normals and valid indices under eye-opening,
head-yaw and independent hair-color edits. All geometry tests pass;
the exact scene part-count contract is now twelve and explicitly
identifies the new final part. Existing parts are not removed.

Independent before/after static GLBs have identical geometry, materials
and color arrays for all eleven existing primitives. The lash mesh
adds 294 vertices and 420 triangles in one primitive; the neutral static
GLB grows from 1,381,064 to 1,396,356 bytes. Both validate with zero errors
or warnings. This original stylized detail is not a claim of realism.

Scene production coverage is 825/825 lines and 72/72 branch outcomes.

An independent GLB triangle check also finds all 42 individual wedges
closed and consistently outward-oriented, with positive signed volumes
and no degenerate triangles; the Rust regression checks matching
opposite directed half-edges within each individual strand.

Both native panel and keyboard workflows, offscreen wgpu and Clippy pass,
alongside all 42 actual browser checks, Swift/Kotlin JNI host and software
GLES. All 14 prior project snapshots are byte-identical. Desktop/mobile
preview packets match exactly (24,609 vertices, 139,128 indices).
Static/skinned reconstruction within 0.132 micrometres; native/Wasm
positions within 0.12 micrometres; all 34 browser and four mobile GLBs
independently validate with zero errors or warnings.

Three alternating uninstrumented release CPU batches on Omarchy:
neutral scene 4.017 → 4.019 ms (+0.0% rounded); common 5.262 → 5.279 ms
(+0.3%). [Raw results](evidence/upper-lashes-benchmark/).
