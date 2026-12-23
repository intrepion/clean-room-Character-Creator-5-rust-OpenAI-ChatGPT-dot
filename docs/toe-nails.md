# Original toenail plates

Each of the ten connected toes now has a thin, closed nail plate
attached to the actual top three distal toe rings. The plate follows
three columns of the authored toe surface and sits 0.45 mm above it
with an inner surface 0.10 mm underneath. The original ankle skinning
weight is retained, so the nail follows the foot instead of floating
or sliding when it bends. The slightly warmer, lighter natural nail
material is derived from the active skin palette. This is original
stylized human anatomy; toe proportions and nail curvature can still
be refined.

![Before and after isolated original feet](evidence/toe-nails.png)

The fixed array of 90 anchors is collected while building the existing
toe cages and transformed alongside the skin. No extra heap allocation
for anchors, no extra skeleton joints, no project schema change, and
no new dependency. The existing shared closed nail-shell construction
retains the exact fingernail index order. The new material is a 14th
GLB primitive of 180 vertices and 320 triangles; the studio renderer
still batches the geometry into its existing single draw.

Test-first checks verify closed oriented edge incidence, positive
volume of all ten plates, exact skin anchors, extreme shape bounds,
and rigid attachment after a left ankle bend while the right side
stays exact. All geometry production coverage is 100%: body 553/553
lines and 58/58 reported branch outcomes, scene 1025/1025 and 94/94,
pose 298/298 and 48/48. Clippy and formatting pass.

All 56 actual Chromium tests on both HTTP hosting paths and both
Swift/Kotlin host integrations pass. Independently comparing all
50 previous browser GLBs and 42 old mobile GLBs confirms every
original 13 primitive's attributes, indices, material and rig data
(including inverse binds and original weights) are byte-identical.
All 180 added toe vertices have only their correct left/right ankle
weight. Prior browser projects and mobile project/camera packets are
unchanged. All 50 browser GLBs and four mobile GLBs independently
validate with zero errors/warnings. Native/Wasm V11 static maximum
position difference is 0.12 µm, independently reconstructed skin
within 0.087 µm. Software GLES host rendering passes; this is not
physical Android or iOS runtime evidence.

Neutral static GLB increases 11,332 bytes to 1,428,660. The native
preview remains one packed vertex/index buffer; no additional runtime
dependency.

Both isolated native panel and keyboard workflows, offscreen wgpu and
Clippy passed. Eight prior native GLBs retain every original primitive
and all previous native projects are exact. New V11 packed desktop
preview equals the Kotlin host packet (24,846 vertices / 138,192
indices). The neutral scene now has 24,846 vertices and 46,064
triangles; the neutral rigged GLB grows 15,944 bytes.

Three serial alternating uninstrumented Omarchy ARM64 release runs,
120 samples per operation, median of batch medians: common scene
5.345 → 5.349 ms (+0.06%), neutral 4.015 → 4.080 ms (+1.62%), hands
5.354 → 5.378 ms (+0.44%). Fixture project fingerprints are exact.
These are CPU geometry costs, not GPU/frame measurements.
