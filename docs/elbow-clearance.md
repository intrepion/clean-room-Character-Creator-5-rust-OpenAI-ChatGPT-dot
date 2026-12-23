# Preserve skin surface through sleeve cuts

The previous fitted-garment clipping inserted a skin counterpart for
each hem or sleeve boundary and then triangulated incident skin polygons
around a newly inserted centroid. The skinning weights are nonlinear;
these unnecessary interior vertices could fold across neighboring
triangles as a sleeve passed through a bent elbow. Independent whole-skin
reports reproduced 9 crossings in the 60-degree right elbow mirror
fixture and 4 in the 60-degree left elbow hand-pose fixture.

![Independent wireframe of the sleeve-cut region](evidence/elbow-clearance.png)

The unclipped raw cage passed the same elbow-region test; widening or
linearizing the elbow weight transition did not resolve the issue.
Instead, split each existing boundary edge in its original winding,
fanning each cut segment to the opposite vertex of the owning triangle.
Subsequent edge splits act on the appropriate local triangle. The
boundary vertices, positions, normals, UVs, material and rig weights
are unchanged; the extra interior centroids are no longer generated.
Debug assertions check directed edge winding and the exact expected
triangle count after each split. A synthetic paired-triangle test with
multiple/duplicate edge cuts verifies exact area, orientation, original
vertices and shared-edge incidence. No skinning weight or garment geometry
changes, no dependency, no coverage gate changes.

Test-first: the prior sleeve triangulation fails the 60-degree left
elbow crossing check. The revised elbow region passes 60 combinations
of both sides, two heights, five angles through 95 degrees and all
three outfits. Full geometry tests and strict Clippy pass; outfit source
coverage before the additional synthetic unit is 233/233 lines and
26/26 branch outcomes; with that unit included the measured file is
274/274 lines and 28/28 branch outcomes. The original gate and all other
coverage floors remain unchanged.

An independent whole-skin [matrix](evidence/elbow-clearance-matrix.json)
of 24 default-outfit static GLBs (including neutral controls) reports
159 strict crossing pairs in total before and zero after. This is a sum
over test files, not unique defects. The 25 existing Kotlin static skin
fixtures also go from 13 total to zero. The strict detector excludes
coplanar, shared-vertex and boundary contacts; no general collision-free
guarantee is implied. All 24 exact skinned GLBs independently reconstruct
their matching baked static exports within 0.199 micrometres maximum
position distance and 2.16e-7 maximum unit-normal distance.

![Original fitted garment remains in place](evidence/elbow-clearance-render.png)

The 24 static and 24 rigged matrix exports each lose exactly 978
redundant skin vertices and 1,956 triangles. Every retained skin
vertex's full attribute tuple is present byte-for-byte in the original,
and all other primitives, materials, indices and rig information are
unchanged. The existing neutral static GLB falls from 1,461,380 to
1,402,688 bytes (-4.0%); its rigged GLB from 2,071,184 to 1,989,032
bytes (-4.0%). These are actual file sizes, not CPU/GPU benchmarks.
The independent comparator also rejects a deliberately shifted
1 mm skin position.

The initial browser suite passed all 48 checks at each hosting path;
44 project files and four editable cage GLBs remain byte-exact.
All 102 other browser GLBs retain the original material/rig/non-skin
attributes and exact remaining skin vertex attributes. Swift and Kotlin
host and isolated software GLES passed; 52 projects, 28 camera records
and four cage GLBs remained exact, the other 94 GLBs passed the same
scoped comparator. All 252 matrix, mobile and browser GLBs independently
validated without errors or warnings. The final invariant-checked
source generates byte-identical 48 matrix GLBs and 220 mobile artifacts
compared with the initial corrected candidate. Both final browser reruns passed all 48 checks, and all 150 project/GLB
artifacts are byte-identical to the initial corrected candidate. Both isolated native GUI workflows passed, including save/reopen,
focus/close recovery and byte-exact repeat export. The 44 earlier native
project files remained byte-identical, with 16 GLBs passing the scoped
comparison and independent validator. Renderer and desktop tests and
strict Clippy passed. No physical GPU, device or
Blender verification is claimed.

## Uninstrumented CPU preparation and export measurements

Three interleaved 120-sample release batches on Omarchy, using the same
deterministic neutral/common/hands projects, without concurrent local
builds or rendering checks. Median of batch medians:

| Fixture | Scene before → after | Static GLB before → after | Rigged GLB before → after |
|---|---:|---:|---:|
| Neutral | 4.052 → 4.019 ms | 4.742 → 4.687 ms | 5.415 → 5.383 ms |
| Common | 5.334 → 5.272 ms | 5.910 → 5.975 ms | 5.437 → 5.382 ms |
| Hands | 5.344 → 5.277 ms | 5.924 → 5.983 ms | 5.437 → 5.395 ms |

Changes are small (all within approximately 1.3%); do not infer a
meaningful speed gain from these timings. The uninstrumented benchmark
executable remains 870,456 bytes. The output mesh/file size reduction is
measured directly. This is CPU preparation/export time, not display FPS.
[Raw reproducible samples](evidence/elbow-clearance-benchmark/).
