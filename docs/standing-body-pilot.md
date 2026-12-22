# Connected standing-body topology pilot

![Neutral and edited standing-body pilot, viewed front, three-quarter and side](evidence/standing-body-pilot.png)

Extends the original bust with authored torso, shared crotch bridge and two leg rings, and cut-in shoulder junctions with attached arms. One connected closed surface after welding the original seam; no separate intersecting capsules intended. Supports all twelve logical morph controls at least geometrically, with static skin palette. Basic closed hands and feet, no separated digits, detailed eyes/eyelids, skin textures, clothing, rig or animation. Actual visual inspection shows a crude control cage, including angular shoulder junctions and unrealistic facial detail; not a realistic character. UV charting is placeholder (overlap/stretch is not validated), no texture map yet. No exhaustive collision/self-intersection proof. Continue anatomical refinement before claiming first usable milestone. Geometry does not determine project logical fingerprints.

## Evidence on Omarchy ARM64, December 22, 2026

TDD red-to-green: disconnected/missing lower-body and shoulder contract checks failed before implementation. Five body contracts and three existing bust contracts pass; verify seam-welded manifold edge incidence, opposite edge winding, connected graph, Euler characteristic 2, positive signed volume, nonzero triangle area, unit normals, finite coordinates, UV range, distinct shape edits and unchanged topology, including simultaneous min/max controls. Khronos validator independently accepted two body exports with zero errors or warnings. Both 10,244 vertices and 20,316 triangles, 572,728/572,732 bytes. Geometry source coverage 236/236 lines and 22/22 reported outcomes for body.rs; lib.rs 198/198 and 6/6. GLB export example is tested by file workflow, not library coverage. No Blender install on Omarchy; software diagnostic preview is not an actual application UI or Blender import.

## Export

Use any v1 project created with root headless CLI. In a new output directory:

```sh
cargo run --manifest-path graphics/Cargo.toml --locked --release --example export_body -- person.formwright person.glb
node graphics/validation/validate.mjs person.glb
```

For the diagnostic, create neutral.formwright and variant.formwright in a scratch directory, independently export both as neutral.glb and variant.glb, then run `python graphics/validation/render_diagnostic.py SCRATCH --body`. In this comparison variant uses head-width 600, jaw-width -700, nose-width 800, skin 4, waist-width 800, hip-width 400, leg-length -500. All generated models and diagnostic render are original; original bundled art CC0. Continue with face detail, body landmarks/UVs, then raw wgpu viewport and authentic editor workflow.
