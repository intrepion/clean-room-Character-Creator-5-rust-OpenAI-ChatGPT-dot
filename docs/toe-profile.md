# Refined toe proportions

The original connected feet now have shorter, broader and more rounded
toe pads. The five distinct toe lengths change from 64/59/52/45/40 mm
to 52/47/41/37/34 mm in the neutral atlas, with correspondingly fuller
distal widths. The fixed topology and toe sockets are unchanged.
The ring angles gradually regularize from the crowded socket sample
positions to the terminal pad, avoiding the original finger-like
narrow tips. Fingers keep their original profile and angular path.
The natural nail plates continue to follow the actual dorsal toe
rings and ankle skinning chain.

![Original foot profile refinement, before and after](evidence/toe-profile.png)

Test-first regressions verify a compact tapered toe-length silhouette
and distal pad widths, five distinct plane sections on each foot with
positive lateral separation, no floor penetration, welded topology and
bounded extreme shapes. The original closed nail attachment and pose
tests still pass. This improves the original stylized foot; individual
toe articulation and detailed plantar arch are not yet complete.

All geometry tests pass. Authored body coverage 566/566 lines and
62/62 reported branch outcomes; scene 1025/1025 and 94/94,
pose 298/298 and 48/48. No new dependency, project field, rig joint
or triangle count. The old project and camera packets remain exact.

The actual Swift and Kotlin host integrations pass, along with the
software GLES checks. All 42 previous mobile GLBs have the same
topology, materials, UVs, skinning weights, inverse binds and unaffected
primitives. In bind space the changed skin positions are restricted
to toes below 12 cm; lower trouser hem geometry has only bounded
floating-point differences (position below 1 µm, normal below 0.0001).
The independently exported static/rigged GLBs validate without
errors/warnings. The native/Wasm V11 position agreement remains
within 0.12 µm, independent skin reconstruction within 0.087 µm.
Physical device and native mobile SDK smoke are not claimed.

Both real Chromium hosting paths passed all 56 tests. All 50 previous
browser GLBs pass the same localized toe-refinement comparison, and
all sixteen browser project files remain byte-identical. Both hosting
paths generate exact matching V11 files. Original skin and nail colors,
non-foot bind-space normals and unaffected material primitives remain
exact. All 50 browser GLBs independently validate without errors or
warnings. Static neutral GLB remains 1,428,660 bytes.

Both native raw-wgpu window workflows (panel and keyboard), offscreen
renderer test and Clippy passed. Eight prior native GLBs pass the
localized comparison, with all prior project files exact. The Kotlin
chest-depth preview is byte-identical to the corresponding desktop
packet (24,846 vertices, 138,192 indices).

Three alternating uninstrumented ARM64 release batches (120 samples
per operation) gave median common-scene time 5.349 → 5.350 ms (+0.023%),
neutral 4.086 → 4.039 ms and hands 5.367 → 5.354 ms. Project
fingerprints, vertex/triangle counts and neutral GLB sizes are exact;
the two posed rigged fixture files differ by four bytes in container size. These are CPU geometry measurements, not GPU FPS.
