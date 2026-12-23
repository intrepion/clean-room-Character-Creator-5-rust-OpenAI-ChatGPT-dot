# Original fitted underarm clearance

A fitted garment uses an offset along the body normal. Despite each vertex
having a positive offset, the larger nearby shoulder-ring triangles could
dominate the area-weighted skin normals at the small, concave underarm
triangles. The resulting direction could carry the fitted top through a
neighboring skin face. The neutral jersey regression found 24 strict pairs
in the left underarm region, before the new test passed.

The original 8 mm shirt offset, 4 mm trousers offset, triangle topology,
skin positions and bind skeleton remain unchanged. In a compact underarm
region, blend the area-weighted normal toward equal face-normal
contributions. Normalize the region by height, leg length and shoulder
width and calculate the per-vertex weights once. Skin and fitted clothing
continue to use the same local normal and anchor through the rig; outside
the region the original area-weighted calculation is unchanged.

![Before and after independent software rendering of the same original rest character](evidence/underarm-clearance.png)

The change passed 24 independent rest underarm region checks (four body
presets, three outfits, both sides). The [baked mesh report](evidence/underarm-clearance-matrix.json)
independently measured strict triangle-interior crossings across
all three fitted body/clothing parts:

| Workload | Before | After |
|---|---:|---:|
| 12 rest preset/outfit samples: skin × top | 320 | 0 |
| 36 combined posed samples: skin × top | 3,214 | 2,270 |
| Posed skin × bottom | 1,284 | 1,284 |
| Posed skin × skin | 162 | 162 |
| Posed top × top | 114 | 114 |

Counts are summed over fixtures, not unique collision locations. No sampled
file or category worsened. The detector excludes shared vertices, edge
contacts, coplanar overlaps, and near-boundary intersections. The remaining
posed folds show that this is not a general collision-free cloth solution.
The rendered crop demonstrates the subtle rest silhouette/shading change,
not physical cloth simulation or photorealism.

To reproduce the rest and posed samples:

```sh
cargo run --locked --release --manifest-path graphics/Cargo.toml \
  --example export_garment_probe -- /path/to/new-rest
cargo run --locked --release --manifest-path graphics/Cargo.toml \
  --example export_limb_pose_probe -- /path/to/new-poses
find /path/to/new-rest /path/to/new-poses -maxdepth 1 -name '*.glb' ! -name '*-rigged.glb' -print0 \
  | sort -z | xargs -0 python3 graphics/validation/posed_garment_crossings.py
```

All 48 original project files remain byte-identical and 96 static/rigged
GLBs independently validate without errors or warnings. The scoped GLB
comparison preserves indices, all skin positions, materials, rig nodes,
joint IDs, inverse binds, UVs and other primitives exactly. Only skin and
top normals, top positions (maximum displacement 4.811 mm in this matrix),
and float-level top rig weight differences (maximum component 5.365e-7)
change. All 96 optimized candidate exports are byte-identical to the
first successful normal-field candidate.

The full geometry suite, strict Clippy, formatting and unchanged coverage
checks pass: body 654/654 instrumented production/test lines and 78/78
reported branch outcomes. Both browser hosting paths pass all 48 tests;
44 projects remain byte-exact and 106 GLBs pass the scoped comparison and
validator. Swift and Kotlin host workflows and software GLES pass; 52
projects and 28 camera records remain exact, 98 GLBs pass the same scoped
comparison and validator. Both isolated native GUI workflows passed, including clean close,
reopen and repeat exports. All 44 previous native project files are
byte-exact, and all 16 native GLBs pass scoped comparison and independent
validation. Renderer and desktop tests and strict Clippy passed. No physical GPU, device or Blender verification is claimed.

## Uninstrumented CPU preparation and export measurements

Three interleaved 120-sample release batches on Omarchy, using the
identical deterministic neutral/common projects and no concurrent local
builds or render checks. Median of batch medians:

| Fixture | Scene before → after | Static GLB before → after | Rigged GLB before → after |
|---|---:|---:|---:|
| Neutral | 3.997 → 4.015 ms | 4.700 → 4.719 ms | 5.331 → 5.348 ms |
| Common | 5.274 → 5.294 ms | 5.948 → 6.009 ms | 5.413 → 5.423 ms |

All six measurements are within approximately 1.1%; no meaningful timing
change is established. Benchmark executable size increased 664 bytes
(870,456 → 871,120); exported neutral/common file sizes are unchanged.
These are CPU preparation/export timings, not display FPS.
[Raw samples](evidence/underarm-benchmark/).
