# Exact facial surface sampling optimization

The eyes, lip surfaces, eyebrows and other facial landmarks sample the
front-most projected skin triangle. Previously every query recomputed
each candidate's projected edges and determinant, even when the
triangle was far outside the query location. Prepare these values once
per patch and conservatively reject points outside padded projected
bounds. Near-parallel projections retain the scalar path without a
bounds rejection. The original barycentric tolerances, comparison
order, interpolation and normal calculation remain unchanged.

The frozen scalar-reference test in `graphics/tests/private/sampler_equivalence.rs` checks bit-exact depth and normal results at
synthetic tolerated edges (including a nearly parallel and a degenerate
triangle) and 5,625 grid points across the neutral and two alternating
extreme-morph face cages. Test-only reference code is excluded from the
production coverage inventory. Full geometry tests, Clippy and format
pass; scene production coverage 895/895 lines and 82/82 reported
branch outcomes, with all other floors unchanged.

The seven previously saved character fixtures, including pose, preset,
face and hair overrides, independently export 14 pairs of complete
static and rigged GLBs byte-for-byte identical before and after the
optimization. No format, dependency, material, sculpted geometry,
display semantics or draw changes.

Three alternating uninstrumented release CPU batches on Omarchy:

| Fixture | Before scene | After scene | Change |
|---|---:|---:|---:|
| Neutral | 4.291 ms | 3.907 ms | -9.0% |
| Common posed | 5.573 ms | 5.225 ms | -6.2% |
| Hands posed | 5.547 ms | 5.213 ms | -6.0% |

This recovers more than the additional measured eyebrow scene-generation
cost. It is a CPU editing-workload measurement, not a measured
steady-frame or physical-GPU improvement.
[Raw results](evidence/face-sampler-benchmark/).

Both actual browser hosting paths passed all 42 checks; their 42 saved
project/export fixtures match the previous implementation byte-for-byte.
The 45 prior Swift/Kotlin host artifacts (saved models, GLBs and preview
packets) also match exactly. Independent validation of all 14 optimized
paired exports, 34 browser GLBs and four mobile GLBs reports zero errors
or warnings. No native SDK/device claims are made.

In the isolated native viewport both panel and keyboard workflows,
offscreen wgpu and Clippy passed. The actual desktop and mobile preview
packets match exactly (24,985 vertices, 139,128 indices), as before.
Native/Wasm position error remains within 0.12 micrometres and independent
static/skinned reconstruction within 0.132 micrometres.
