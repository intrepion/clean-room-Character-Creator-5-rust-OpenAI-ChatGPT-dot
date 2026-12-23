# Original plantar arches and heel pads

The connected neutral feet previously had a flat sole at 15 mm above
the ground plane and a single fan of long triangles. Each sole now has
a sampled inner ring and a gently raised medial longitudinal arch,
with lower heel and forefoot pads. The neutral vertical surface
intersections measure approximately 33.7 mm at the medial midfoot,
20.0 mm at the lateral midfoot, 12.7 mm under the heel, and 12.2 mm
under the ball of the foot, per side. These are model-space landmarks,
not claims about a medically accurate human foot.

![Original before/after plantar and side views](evidence/foot-arch.png)

The original toe socket positions, distal toe pads and nail plates remain
exact. Every surviving body vertex retains its original UV and material
color. The new ring samples the plantar surface with 56 extra vertices
per foot and 112 additional triangles per foot; both rings use the
existing ankle bones, with no new rig joints, dependencies or project
fields. The new body atlas is still a pilot and will need a dedicated
texture unwrap before authored skin textures.

The test-first neutral triangle-intersection check failed on the
previous flat sole, then passed on the refined shape. Combined extreme
height, mass, hip width and leg length remain closed, connected, finite,
above the floor, with stable UVs/topology; previous toe and nail tests
pass. Coverage: body 595/595 lines, 66/66 reported branch outcomes;
other geometry files meet their existing floors. The diagnostic uses
the final positions/normals/material and indices (identical across the
intermediate UV correction).

The original GLB atlas comparison permits only the two plantar fan
replacements and localized changes below the ankle, preserving all
other triangle order, UVs, colors, nail plates, and rig. Existing fitted
trouser hem numerical differences are bounded below 1 µm in positions,
0.0001 in normals and 0.000001 in weights, with joint IDs unchanged.
Final Swift and Kotlin host tests pass, including software GLES.
All 46 earlier mobile GLBs pass the localized comparison; all 39
prior project and camera artifacts are byte-identical. The posed
and chest examples validate independently with zero errors/warnings.
The chest preview contains 24,958 vertices, 138,864 indices, and
independent skin reconstruction differs by under 0.087 µm in position.
No physical mobile device launch is claimed.

Both final Chromium hosting paths pass all 58 checks. All 50
previous browser GLBs pass the localized comparison and 16 previous
project files are byte-identical. All 50 final browser GLBs and two
neutral diagnostic GLBs independently validate without errors or
warnings. Both hosting paths generate identical V11 exports;
native/Wasm positions agree within 0.12 µm and independently
reconstructed skin positions within 0.087 µm.

The neutral static GLB grows by 6,724 bytes (1,428,660 → 1,435,384),
and rigged by 9,412 bytes (2,035,736 → 2,045,148). Three alternating
uninstrumented release CPU geometry batches on Linux ARM64 measured
neutral scene 4.060 → 4.078 ms (+0.45%), common scene 5.330 → 5.383 ms
(+1.00%), and hands scene 5.379 → 5.367 ms (−0.23%). The fixture
project fingerprints are unchanged. This is geometry CPU time,
not displayed FPS.

The exact final UV-preserving version also passes the actual native
panel and keyboard window workflows, offscreen renderer tests and
Clippy. All eight previous native GLBs pass the localized topology
comparison and all prior project files remain exact. The final
Kotlin chest preview is byte-identical to the raw-wgpu desktop packet,
with 24,958 vertices and 138,864 indices.
