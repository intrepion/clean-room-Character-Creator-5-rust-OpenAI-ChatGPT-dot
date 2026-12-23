# Localized shoulder socket refinement

Before refinement, the procedural torso-to-arm socket showed a hard
pinch across the upper arm and armpit. A localized four-pass relaxation
uses the existing connected triangle neighborhoods, bounded height and
shoulder-normalized coordinates, and tapered weights. It uses one flat
stencil list, counts and sums rather than separate allocations for every
vertex; no new body topology, UVs or material is required. The hand and
lower torso remain outside the relaxation region.

![Original shoulder socket before and after local relaxation](evidence/shoulder-junction.png)

The initial quantitative shoulder test failed with 62 neighbouring
edges whose vertex-normal cosine was below 0.5. The refined model has 43
(30.6% fewer), with the fifth percentile of normal agreement improving
from 0.673 to 0.895. The test requires at least 25% fewer sharp transitions
than the original fixture and a fifth percentile of at least 0.85. The
connected neutral and extreme-shape topology, fitted garment anchor
checks, four independent tank openings and pose regressions remain intact.
This remains a stylized original character, not human-scan realism.

Body coverage is 496/496 production lines and 50/50 branch outcomes.
All geometry, lint and both isolated native panel/keyboard and offscreen
wgpu checks pass. Both Chromium routes pass 16/16; independently
reconstructed skinned pairs and validators pass with no errors/warnings.
The tank static GLB is 1,324,480 bytes (+600); 22,867 corresponding
vertices match the rigged export within 0.09 micrometres. Browser/native
tank indices and integer attributes match exactly; maximum absolute
position difference is 0.06 micrometres. Both actual Swift/Kotlin host
tank exports and preview match native, with software GLES visible
orbit and exact return frame. Mobile SDK/device checks remain pending.

Three serial release measurements place common scene generation at
4.975 ms versus 4.882 ms (+1.9%); neutral 3.948 vs 3.812 ms (+3.6%).
That approximately 0.1 ms incremental cost is justified here by removing
the hard shoulder pinch, rather than increasing the whole character's
mesh resolution. [Raw CPU measurements](benchmarks.md#shoulder-socket-relaxation).
