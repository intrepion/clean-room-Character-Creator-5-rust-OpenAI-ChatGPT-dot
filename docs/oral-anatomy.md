# Original anterior teeth and tongue

The positive jaw-opening control can now reveal two rows of
six individual anterior crowns and an original tongue.
Each is an independent closed rounded surface, with off-white
enamel pigmentation and a darker, recessed tongue. The
central incisors, lateral incisors and canines use distinct
widths and curvature, and each row follows the corresponding
upper and lower mouth edge as facial proportions change.
The same shared head transform applies to all oral surfaces.

![Original oral surface preview](evidence/oral-anatomy.png)

The geometry is absent when the jaw control is zero or
negative. No new project-format fields, assets, dependencies
or platform-specific settings are required. The V13 project
remains byte-identical. This is an initial visible oral
anatomy pilot, not complete dentition: hidden roots, molars,
gingiva, separate jaw articulation and tongue posing are
future refinements.

The first regression failed because the three new material
parts were absent. After implementation, rays through both
rows and the tongue prove their surfaces sit deeper than the
former front skin but in front of the recessed mouth lining.
A central gap separates the teeth rather than painting a
single white strip. A second topology test welds the UV seams
and checks oriented closure and Euler counts for six crowns
per row and one tongue, unit normals, valid indices, and
head-pose attachment at openings 1, 500 and 1000.
The full geometry suite and Clippy passed. Measured scene
coverage is 1234/1234 production lines and 114/114 branch
outcomes; no coverage floor was reduced.

The first high-resolution prototype used 28,200 vertices;
the compact 16-sided oral surfaces reduce that to 26,120
and preserve the tested morphology. Static/rigged GLB sizes
are 1,518,984/2,157,532 bytes, compared with the prior
unadorned aperture at 1,455,352/2,065,856 bytes. The
independent validator reports zero errors/warnings and
static/rigged positions reconstruct within 0.087 µm.
Eight closed-mouth static and skinned exports from four
older saved projects remain byte-exact.

A later all-vertex projection probe under a wide jaw and
maximum smile identifies a submillimetre protrusion from the
former skin surface in the initial tongue crown. The ordinary
neutral aperture is correctly recessed; the wider extreme is
being addressed in a dedicated inset/narrowing refinement.
This pilot therefore does not yet claim interference-free
oral anatomy for every proportion.

Three alternating uninstrumented release batches on Omarchy
ARM64 (120 samples per operation, 10 warmups) report the
following median-of-medians in ms, before → after. Neutral
scene 4.031 → 4.054, static 4.767 → 4.749, rigged 5.457 →
5.409. At maximum opening: scene 4.626 → 4.778 (+3.3%),
static 5.356 → 5.398 (+0.8%), rigged 6.020 → 6.233 (+3.5%).
Half-opening scene 4.486 → 4.604. Face model fingerprints
are unchanged for all three deterministic workloads.
Reproduce the new workloads with the benchmark_scene
example's `--jaw` flag. These CPU operations do not measure
display latency or physical GPU frame times.

All 64 actual browser tests passed at root and subpath.
Across 78 earlier browser artifacts only four intentionally
revised open-mouth GLBs changed, with exact project bytes
and identical artifacts between the two hosting paths.
All 29 GLBs in the root suite independently validate without
errors or warnings. Native/Wasm positions agree to 0.12 µm.

Both Swift/Kotlin host workflows and isolated GLES passed.
Of 125 earlier mobile project, preview, GLB and camera
artifacts, only the six opened-mouth graphics files changed;
V13 project bytes are exact. The new packed GLB preview
matches 26,120 vertices and 145,146 indices. No physical
mobile-device acceptance is claimed.

The full native panel workflow passed and all 13 prior panel
project/GLB files remained byte-identical, including V13.
Full native keyboard interaction passed, and all 11 prior
keyboard project/GLB artifacts are byte-identical.
Actual offscreen wgpu orbit/edit/resize, seven renderer
preparation tests and native Clippy passed.
