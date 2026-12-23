# Original feathered eyebrow strands

The earlier brow was a single solid surface ribbon. Each brow now uses
64 individually tapered strokes in two staggered rows, following the
original arch from inner to outer brow. Each root, narrow middle and
tip sample the actual deformed face; brow height, eye spacing, head
width and the independent hair pigment continue to work. No additional
material, texture download, runtime dependency or draw call is required.

![Original flat brow (top) and feathered brow (bottom)](evidence/brow-strands.png)

The new test rejected the old 264-vertex solid ribbons. It measures
every stroke's outward direction, taper and 0.1–0.9 mm clearance
against the actual skin in neutral and raised-brow characters and
checks recolor independence. All prior geometry tests pass; scene
production coverage is 871/871 lines and 72/72 branch outcomes.
Both static GLBs independently validate with no errors or warnings.
The brow's original 384 triangles are unchanged in total count while
the vertex count rises from 264 to 640. All 128 strokes are
nondegenerate, independently wound forward-facing triangles. The
remaining eleven primitives have exact material/position/normal/UV/
color/index arrays. Neutral GLB 1,396,356 → 1,408,392 bytes.

The technique improves the silhouette and visible hair breakup at
close zoom, remaining an original low-detail sculpt rather than
photorealistic hair.

Both native workflows, offscreen renderer and Clippy pass, as do all
42 actual browser checks, Swift/Kotlin host and software GLES.
All 14 prior project snapshots are byte-identical. Exact desktop/mobile
preview: 24,985 vertices, 139,128 indices. Static/skinned reconstruction
within 0.132 micrometres; native/Wasm static positions within 0.12
micrometres; 34 browser and four mobile GLBs validate with zero errors
or warnings.

Three alternating uninstrumented release CPU batches on Omarchy:
neutral scene 4.076 → 4.250 ms (+4.3%); common scene 5.338 → 5.603 ms
(+5.0%, or 0.265 ms). This is scene generation when editing, not a
measured steady-frame renderer overhead. The extra facial samples buy
distinct hair contours without extra triangles or draw calls. A future
exact face-sampling optimization can reduce the editing cost.
[Raw results](evidence/brow-strands-benchmark/).
