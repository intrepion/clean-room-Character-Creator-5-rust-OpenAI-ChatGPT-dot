# Lower jaw and neck transition

The original lower face previously tapered almost continuously from cheek
to neck. A bilateral lateral/posterior mandibular ridge beneath the ears
now separates the jaw angle from the neck, with a softer recess just below
it. The ridge scales with the existing JawWidth morph; no new field,
dependency or part is needed.

![Original profile before (top) and after (bottom)](evidence/mandible-refinement.png)

The cross-section regression rejected the previous 0.961 mm angle and
requires more than 3 mm of bilateral relief plus an 8 mm taper into the neck.
All geometry tests pass; facial surface coverage is 225/225 production lines
and 16/16 reported branch outcomes. Other coverage floors are unchanged.

For the same neutral character, all eleven parts retain their exact vertex
counts and index arrays. Only the skin positions change materially (1,248
vertices above 0.1 µm, maximum 5.945 mm); the remaining parts are unchanged
within 0.045 µm. Each static GLB is 1,381,064 bytes and independently validates
with zero errors or warnings. This is an original stylized anatomical
refinement, not a claim of photorealism.

Both native panel and keyboard window workflows, offscreen wgpu, Clippy,
42 actual browser checks on both hosting routes, Swift/Kotlin hosts and
software GLES passed. All 14 prior mobile project snapshots remain
byte-identical. The desktop and mobile preview packets match exactly
(24,315 vertices, 137,868 indices), independent static/skinned reconstruction
is within 0.132 micrometres and native/Wasm static positions within 0.12
micrometres. All 34 browser and four mobile exports independently validate
with zero errors or warnings.

Uninstrumented release CPU benchmark, three alternating batches on Omarchy:
neutral scene 4.007 → 4.025 ms (+0.4%); common scene 5.267 → 5.278 ms (+0.2%).
[Raw results](evidence/mandible-benchmark/).
