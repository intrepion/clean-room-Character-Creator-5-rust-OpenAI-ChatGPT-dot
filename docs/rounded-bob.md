# Original rounded bob hairstyle

A sixth authored hairstyle broadens the silhouette of the original
character editor: a chestnut, jaw-length rounded bob with an uncovered
front face and a longer side and nape. The clipped shell uses a
canonical scalp contour and stable radial outward displacement across
the ear's local relief, with a shorter taper at the frontal rim.
It is a stylized sculpted shell, not individual strands, physics
simulation, or a claim of photorealistic hair.

![Actual browser viewport: short crop and rounded bob](evidence/rounded-bob-browser.png)

The original five style values, appearance defaults, geometry and
encoded snapshots remain unchanged. The new appearance value 5 uses
distinct [V22 magic](format.md#v22-rounded-bob-hairstyle) in the same
123-byte maximum snapshot. Its color is independently editable, and
existing undo/redo, pose and save workflows are retained.

The initial frontal test exposed a floating rim of 18.975 mm. The
front rim is now tapered to approximately 1 mm with a bounded
test of 0.4–3 mm on the original reference scalp while preserving
free side and nape volume. The new shell is finite and nondegenerate;
the five prior styles retain their separate close-scalp and ear-clearance
tests. Six actual release static/rigged pairs (neutral, broad and narrow
head/jaw/ear edits, two compound head pose variants, and a compound
height/leg-length/neck edit) pass independent skin reconstruction.
The independent strict triangle diagnostic reported no crossings
involving hair in those six baked models, including hair self-crossings.
Touching, coplanar contact, clothing interaction and other poses
are not covered by this statement.

![Actual exported models in three software diagnostic views](evidence/rounded-bob-geometry.png)

[Per-fixture clearance report](evidence/rounded-bob-clearance.jsonl).
To check another baked model:

```sh
python3 graphics/validation/posed_hair_crossings.py character.glb
```

All 22 release GLBs (five original pairs and six bob pairs) independently
validated with zero errors/warnings; the ten original exports match
prior bytes exactly. The neutral bob model contains 25,275 vertices
and 140,568 indices. It is 1,480,304 bytes static and 2,098,040 bytes rigged.
All 74 core and 146 geometry tests passed. Targeted browser v22 editing,
undo, save/reopen and export, plus Swift and Kotlin host checks, passed.
No new runtime dependency.

Full verification across root, generic subpath and GitHub Pages path
passed 174 browser tests; all 177 generated GLBs independently validate
with zero errors/warnings. The 171 previous browser GLBs and 69 saved
projects are byte-identical. Swift/Kotlin host evidence retains 114
prior GLBs, 61 ordinary projects, 32 camera packets and 43 preview
packets byte-for-byte. The new pair of native preview packets has
exact vertex/index bytes compared to the production optimized desktop
packer, and software GLES passed. The desktop, mobile and browser
measured coverage floors pass, including hair at 290/290 lines and
32/32 reported branch outcomes, engine at 501/501 and 200/200,
and headless at 157/157 and 66/66. All 59 Python diagnostics passed.

Both actual isolated native panel and keyboard walkthroughs passed the
new sixth-style export/save/reopen and full prior interactions. All
32 native GLBs independently validate; the 26 previous native GLBs and
50 prior project files match exactly. All three browser paths and the
Swift, Kotlin and both desktop exports have the identical canonical
V22 project. The independent browser/native comparison matched
25,275 vertices, indices, colors and UVs (max position 0.060 μm,
normal difference 0.00000260). Both native snapshots reopened with
byte-identical exports. These are software-rendered and host proofs,
not physical GPU or Blender import tests.


## Uninstrumented CPU preparation and export cost

Three alternating release runs on Omarchy ARM64, 120 samples per
operation after warmup; no concurrent application build, browser or
native test. Median of run medians:

| Operation | Short crop | Rounded bob | Difference | Short crop p95 | Rounded bob p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Scene | 3.917 ms | 3.973 ms | +1.4% | 3.936–4.102 ms | 3.984–4.065 ms |
| Static GLB | 4.636 ms | 4.663 ms | +0.6% | 4.688–4.828 ms | 4.729–4.843 ms |
| Rigged GLB | 5.316 ms | 5.362 ms | +0.9% | 5.387–5.599 ms | 5.438–5.521 ms |

The bob adds 1,308 vertices, 2,544 triangles, 77,616 static GLB
bytes and 109,008 rigged GLB bytes versus the neutral short crop.
These compare two different authored hairstyles on the same release
revision and do not measure displayed FPS or a regression in prior
hairstyles. [Raw reports](evidence/rounded-bob-benchmark/).
